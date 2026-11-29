use std::path::Path;

use glam::{Mat4, Vec3, Vec4};
use gltf::{Primitive, camera::Projection, mesh::util::ReadColors};

use crate::model::{Camera, Mesh, Model, Scene, Transform, Vertex};

pub fn load_gltf(path: impl AsRef<Path>) -> crate::Result<Vec<Scene>> {
    let (document, buffers, _images) = gltf::import(path)?;

    Ok(document
        .scenes()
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
                camera: cameras.into_iter().next().unwrap_or_default(),
                models,
            }
        })
        .collect())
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
            assert_eq!(primitive.mode(), gltf::mesh::Mode::Triangles); // Only can draw triangles for now

            let props = read_primitive(&primitive, buffers);

            debug_assert_eq!(props.colors.len(), props.positions.len());

            let vertices: Vec<Vertex> = props
                .positions
                .into_iter()
                .zip(props.colors)
                .map(|(position, color)| Vertex { position, color })
                .collect();

            Mesh {
                label: mesh
                    .name()
                    .map(|x| format!("{x}-primitive-{}", primitive.index())),
                vertices,
                indices: props.indices,
            }
        })
        .collect()
}

fn read_primitive(
    primitive: &Primitive,
    buffers: &[gltf::buffer::Data],
) -> PrimitiveVertexProperties {
    let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|v| &**v));

    let positions = reader
        .read_positions()
        .into_iter()
        .flatten()
        .map(Vec3::from_array)
        .collect::<Vec<_>>();

    let indices = reader.read_indices().map_or_else(
        || (0..positions.len() as u32).collect(),
        |x| x.into_u32().collect(),
    );

    let color = Vec4::from_array(
        primitive
            .material()
            .pbr_metallic_roughness()
            .base_color_factor(),
    )
    .truncate();

    let colors = reader
        .read_colors(0)
        .map(ReadColors::into_rgb_f32)
        .map_or_else(
            || vec![color; positions.len()],
            |x| x.map(Vec3::from_array).collect(),
        );

    PrimitiveVertexProperties {
        positions,
        indices,
        colors,
    }
}

struct PrimitiveVertexProperties {
    positions: Vec<Vec3>,
    indices: Vec<u32>,
    colors: Vec<Vec3>,
}
