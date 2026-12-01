use std::{iter::Iterator, path::Path};

use glam::{Mat4, Vec3};
use gltf::{
    Primitive,
    camera::Projection,
    image::Format,
    mesh::util::{ReadColors, ReadTexCoords},
};
use wgpu::TextureFormat;

use crate::model::{
    Camera, Environment, Light, Material, MaterialId, MaterialProperties, Mesh, Model, Scene,
    Texture, Transform, Vertex,
};

/// # Errors
/// This function errors if the file fails to import or doesn't follow GLTF spec
pub fn load_gltf(path: impl AsRef<Path>) -> crate::Result<Option<Scene>> {
    let (document, buffers, images) = gltf::import(path)?;

    let mut materials = Vec::with_capacity(document.materials().len() + 1);
    // Insert default fallback material for meshes with no material
    materials.push(Material::default());

    for material in document.materials() {
        let pbr = material.pbr_metallic_roughness();

        let mut properties = MaterialProperties {
            base_color_factor: pbr.base_color_factor(),
            ..Default::default()
        };

        let base_color_texture = pbr.base_color_texture().and_then(|texture| {
            if texture.tex_coord() != 0 {
                log::warn!("Non TEXCOORD0 texture detected!");
                return None;
            }
            Some(build_texture(&texture.texture(), &images, true))
        });

        let normal_texture = material.normal_texture().and_then(|texture| {
            if texture.tex_coord() != 0 {
                log::warn!("Non TEXCOORD0 texture detected!");
                return None;
            }
            properties.normal_scalar = texture.scale();
            Some(build_texture(&texture.texture(), &images, false))
        });

        materials.push(Material {
            label: material.name().map(String::from),
            base_color_texture,
            properties,
            normal_texture,
        });
    }

    Ok(document
        .default_scene()
        .or_else(|| document.scenes().next())
        .map(|scene| {
            let mut models = Vec::new();
            let mut cameras = Vec::new();

            scene.nodes().for_each(|root_node| {
                visit_node(
                    &root_node,
                    &mut models,
                    &mut cameras,
                    &Mat4::IDENTITY,
                    &buffers,
                );
            });

            Scene {
                label: scene.name().map(String::from),
                environment: Environment {
                    camera: cameras.into_iter().next().unwrap_or_default(),
                    sun: Light::SUN,
                },
                models,
                materials,
            }
        }))
}

fn build_texture(texture: &gltf::Texture, images: &[gltf::image::Data], is_srgb: bool) -> Texture {
    let sampler = texture.sampler().into();
    let data = images[texture.source().index()].clone();
    let (pixels, format) = format_gltf_data_to_wgpu(data.pixels, data.format, is_srgb);

    Texture {
        label: texture.name().map(String::from),
        data: pixels,
        size: wgpu::Extent3d {
            width: data.width,
            height: data.height,
            depth_or_array_layers: 1,
        },
        format,
        sampler,
    }
}

fn visit_node(
    node: &gltf::Node,
    models: &mut Vec<Model>,
    cameras: &mut Vec<Camera>,
    parent_transform: &Mat4,
    buffers: &[gltf::buffer::Data],
) {
    let matrix = parent_transform * Mat4::from_cols_array_2d(&node.transform().matrix());

    if let Some(mesh) = node.mesh() {
        let meshes = visit_mesh(&mesh, buffers);

        models.push(Model {
            label: mesh.name().map(String::from),
            meshes,
            transform: Transform::from_matrix(matrix),
        });
    } else if let Some(camera) = node.camera()
        && let Some(x) = visit_camera(&camera, Transform::from_matrix(matrix))
    {
        cameras.push(x);
    }

    node.children().for_each(|child| {
        visit_node(&child, models, cameras, &matrix, buffers);
    });
}

fn visit_camera(camera: &gltf::Camera, transform: Transform) -> Option<Camera> {
    let Projection::Perspective(details) = camera.projection() else {
        log::warn!("Ignoring unsupported orthographic camera in GLTF");
        return None;
    };

    let mut camera = Camera {
        transform,
        vertical_fov: details.yfov(),
        z_near: details.znear(),
        ..Default::default()
    };

    if let Some(aspect_ratio) = details.aspect_ratio() {
        camera.aspect_ratio = aspect_ratio;
    }

    if let Some(zfar) = details.zfar() {
        camera.z_far = zfar;
    }

    Some(camera)
}

fn visit_mesh(mesh: &gltf::Mesh, buffers: &[gltf::buffer::Data]) -> Vec<Mesh> {
    mesh.primitives()
        .map(|primitive| {
            debug_assert_eq!(primitive.mode(), gltf::mesh::Mode::Triangles); // Only can draw triangles for now

            let PrimitiveVertexProperties {
                positions,
                colors,
                texture_uvs,
                normals,
                tangents,
                mut indices,
            } = read_primitive(&primitive, buffers);

            debug_assert_eq!(colors.len(), positions.len());

            let mut vertices = Vec::new();
            let tangents = tangents.unwrap();

            if let Some(normals) = normals {
                for (i, &normal) in normals.iter().enumerate().take(positions.len()) {
                    vertices.push(Vertex {
                        position: positions[i],
                        color: colors[i],
                        normal,
                        texture_uv: texture_uvs[i],
                        tangent: tangents[i],
                    });
                }
            } else {
                for tri in indices.as_chunks::<3>().0 {
                    let p0 = Vec3::from_array(positions[tri[0] as usize]);
                    let p1 = Vec3::from_array(positions[tri[1] as usize]);
                    let p2 = Vec3::from_array(positions[tri[2] as usize]);

                    let normal = (p1 - p0).cross(p2 - p0).normalize_or(Vec3::Y).to_array();

                    for i in tri.map(|i| i as usize) {
                        vertices.push(Vertex {
                            position: positions[i],
                            color: colors[i],
                            normal,
                            texture_uv: texture_uvs[i],
                            tangent: tangents[i],
                        });
                    }
                }

                indices = (0..vertices.len() as u32).collect();
            }

            let label = mesh
                .name()
                .map(|x| format!("{x}-primitive-{}", primitive.index()));

            let material_id = primitive
                .material()
                .index()
                .map_or(MaterialId::DEFAULT, |i| MaterialId::from(i + 1));

            Mesh {
                label,
                vertices,
                indices,
                material_id,
            }
        })
        .collect()
}

fn read_primitive(
    primitive: &Primitive,
    buffers: &[gltf::buffer::Data],
) -> PrimitiveVertexProperties {
    let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|v| v.as_ref()));

    let positions = reader
        .read_positions()
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();

    let colors = reader
        .read_colors(0)
        .map(ReadColors::into_rgba_f32)
        .map_or_else(|| vec![[1.0; 4]; positions.len()], Iterator::collect);

    let texture_uvs = reader
        .read_tex_coords(0)
        .map(ReadTexCoords::into_f32)
        .map_or_else(|| vec![[0.0; 2]; positions.len()], Iterator::collect);

    let indices = reader.read_indices().map_or_else(
        || (0..positions.len() as u32).collect::<Vec<_>>(),
        |x| x.into_u32().collect::<Vec<_>>(),
    );

    PrimitiveVertexProperties {
        positions,
        colors,
        texture_uvs,
        normals: reader.read_normals().map(Iterator::collect),
        tangents: reader.read_tangents().map(Iterator::collect),
        indices,
    }
}

struct PrimitiveVertexProperties {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    texture_uvs: Vec<[f32; 2]>,
    normals: Option<Vec<[f32; 3]>>,
    tangents: Option<Vec<[f32; 4]>>,
    indices: Vec<u32>,
}

/// Convert GLTF image data to appropriate wgpu texture data with padding along with the equivalent wgpu format
fn format_gltf_data_to_wgpu(
    data: Vec<u8>,
    format: Format,
    is_srgb: bool,
) -> (Vec<u8>, TextureFormat) {
    let mut wgpu_texture_format = match format {
        Format::R8 => TextureFormat::R8Unorm,
        Format::R8G8 => TextureFormat::Rg8Unorm,
        Format::R8G8B8 | Format::R8G8B8A8 => TextureFormat::Rgba8Unorm,
        Format::R16 => TextureFormat::R16Unorm,
        Format::R16G16 => TextureFormat::Rg16Unorm,
        Format::R16G16B16 | Format::R16G16B16A16 => TextureFormat::Rgba16Unorm,
        Format::R32G32B32FLOAT | Format::R32G32B32A32FLOAT => TextureFormat::Rgba32Float,
    };

    if is_srgb {
        wgpu_texture_format = wgpu_texture_format.add_srgb_suffix();
    }

    let pixels = match format {
        // This is a special case where the texture is a single channel grayscale image and the red
        // channel needs to be repeated in green and blue as well with opaque padding
        Format::R8 if is_srgb => {
            wgpu_texture_format = TextureFormat::Rgba8UnormSrgb;
            let mut pixels = Vec::with_capacity(data.len() * 4);
            for bytes in data {
                pixels.extend_from_slice(&[bytes; 3]);
                pixels.push(0xFF);
            }
            pixels
        }

        Format::R8G8B8 => {
            let mut pixels = Vec::with_capacity((data.len() / 3) * 4);
            for bytes in data.as_chunks::<3>().0 {
                pixels.extend_from_slice(bytes);
                pixels.push(0xFF);
            }
            pixels
        }

        Format::R16G16B16 => {
            let mut pixels = Vec::with_capacity((data.len() / 3) * 4);
            for bytes in data.as_chunks::<6>().0 {
                pixels.extend_from_slice(bytes);
                pixels.extend_from_slice(&[0xFF; 2]);
            }
            pixels
        }

        Format::R32G32B32FLOAT => {
            let mut pixels = Vec::with_capacity((data.len() / 3) * 4);
            for bytes in data.as_chunks::<12>().0 {
                pixels.extend_from_slice(bytes);
                pixels.extend_from_slice(&1.0f32.to_ne_bytes());
            }
            pixels
        }

        _ => data,
    };

    (pixels, wgpu_texture_format)
}
