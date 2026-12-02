use glam::Mat4;
use gltf::camera::Projection;

use glam::Vec3;

use crate::loader::geometry::Geometry;
use crate::mikktspace::MikktspaceVertices;
use crate::model::MaterialId;
use crate::model::{Camera, Mesh, Model, Transform, Vertex};

pub struct SceneBuilder<'a> {
    pub models: Vec<Model>,
    pub cameras: Vec<Camera>,

    buffers: &'a [gltf::buffer::Data],
}

impl<'a> SceneBuilder<'a> {
    pub const fn new(buffers: &'a [gltf::buffer::Data]) -> Self {
        Self {
            buffers,
            models: Vec::new(),
            cameras: Vec::new(),
        }
    }

    pub fn visit_node(&mut self, node: &gltf::Node, parent: Mat4) {
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());

        if let Some(mesh) = node.mesh() {
            self.models.push(Model {
                label: mesh.name().map(String::from),
                meshes: visit_mesh(&mesh, self.buffers),
                transform: Transform::from_matrix(world),
            });
        }

        if let Some(camera) = node.camera() {
            match build_camera(&camera, Transform::from_matrix(world)) {
                Ok(camera) => self.cameras.push(camera),
                Err(err) => log::warn!("Ignoring camera: {err}"),
            }
        }

        for child in node.children() {
            self.visit_node(&child, world);
        }
    }
}

fn build_camera(camera: &gltf::Camera, transform: Transform) -> crate::Result<Camera> {
    let Projection::Perspective(details) = camera.projection() else {
        return Err(crate::Error::Unimplemented("Orthographic camera"));
    };

    let defaults = Camera::default();

    Ok(Camera {
        transform,
        vertical_fov: details.yfov(),
        aspect_ratio: details.aspect_ratio().unwrap_or(defaults.aspect_ratio),
        z_near: details.znear(),
        z_far: details.zfar().unwrap_or(defaults.aspect_ratio),
    })
}

fn visit_mesh(mesh: &gltf::Mesh, buffers: &[gltf::buffer::Data]) -> Vec<Mesh> {
    mesh.primitives()
        .filter_map(|primitive| {
            if primitive.mode() != gltf::mesh::Mode::Triangles {
                log::warn!(
                    "Ignoring mesh with unsupported mode: {:?}",
                    primitive.mode()
                );
                return None;
            }

            let (vertices, indices) = read_primitive(&primitive, buffers)
                .into_vertices_and_indices(
                    primitive.material().normal_texture().map(|x| x.tex_coord()),
                );

            Some(Mesh {
                label: mesh
                    .name()
                    .map(|x| format!("{x}-primitive-{}", primitive.index())),
                vertices,
                indices,
                material_id: MaterialId::from_gltf(primitive.material().index()),
            })
        })
        .collect()
}

fn read_primitive(primitive: &gltf::Primitive, buffers: &[gltf::buffer::Data]) -> VertexAttributes {
    let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|v| v.as_ref()));

    let positions = reader
        .read_positions()
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();

    let colors = reader
        .read_colors(0)
        .map(gltf::mesh::util::ReadColors::into_rgba_f32)
        .map(Iterator::collect);

    let texture_uvs = reader
        .read_tex_coords(0)
        .map(gltf::mesh::util::ReadTexCoords::into_f32)
        .map(Iterator::collect);

    let indices = {
        let n = positions.len();
        reader.read_indices().map_or_else(
            || (0..n as u32).collect::<Vec<_>>(),
            |x| x.into_u32().collect::<Vec<_>>(),
        )
    };

    VertexAttributes {
        positions,
        colors,
        texture_uvs,
        normals: reader.read_normals().map(Iterator::collect),
        tangents: reader.read_tangents().map(Iterator::collect),
        indices,
    }
}

struct VertexAttributes {
    positions: Vec<[f32; 3]>,
    colors: Option<Vec<[f32; 4]>>,
    texture_uvs: Option<Vec<[f32; 2]>>,
    normals: Option<Vec<[f32; 3]>>,
    tangents: Option<Vec<[f32; 4]>>,
    indices: Vec<u32>,
}

impl VertexAttributes {
    const fn get_tangent_policy(&self, normal_map: Option<u32>) -> VertexTangents {
        if self.tangents.is_some() {
            return VertexTangents::Provided;
        }

        if normal_map.is_some() && self.texture_uvs.is_some() {
            return VertexTangents::Generate;
        }

        VertexTangents::Fallback
    }

    fn into_vertices_and_indices(self, normal_map: Option<u32>) -> (Vec<Vertex>, Vec<u32>) {
        let tangent_policy = self.get_tangent_policy(normal_map);
        let geometry = self.establish_normals();

        match tangent_policy {
            VertexTangents::Provided => geometry.into_indexed(),

            VertexTangents::Generate => {
                let mut vertices = MikktspaceVertices(geometry.into_unrolled());
                let new_geometry = match bevy_mikktspace::generate_tangents(&mut vertices) {
                    Ok(()) => Geometry::Unrolled(vertices.0),
                    Err(err) => {
                        log::warn!("Could not generate tangents with Mikktspace, error: {err}");
                        Geometry::Unrolled(vertices.0).with_fallback_tangents()
                    }
                };

                new_geometry.into_indexed()
            }

            VertexTangents::Fallback => geometry.with_fallback_tangents().into_indexed(),
        }
    }

    fn establish_normals(self) -> Geometry {
        let vertex = |i: usize, normal: [f32; 3]| Vertex {
            position: self.positions[i],
            color: self.colors.as_ref().map_or([1.0; 4], |x| x[i]),
            texture_uv: self.texture_uvs.as_ref().map_or([0.0; 2], |x| x[i]),
            normal,
            tangent: self.tangents.as_ref().map_or([0.0; 4], |x| x[i]),
        };

        if let Some(normals) = self.normals {
            Geometry::Indexed(
                normals
                    .into_iter()
                    .enumerate()
                    .map(|(i, normal)| vertex(i, normal))
                    .collect(),
                self.indices,
            )
        } else {
            Geometry::Unrolled(
                self.indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .flat_map(|&tri| {
                        let [p0, p1, p2] =
                            tri.map(|i| Vec3::from_array(self.positions[i as usize]));
                        let normal = (p1 - p0).cross(p2 - p0).normalize_or(Vec3::Y).to_array();
                        tri.map(|i| vertex(i as usize, normal))
                    })
                    .collect(),
            )
        }
    }
}
enum VertexTangents {
    Provided,
    Generate,
    Fallback,
}
