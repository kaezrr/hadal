use glam::Mat4;
use gltf::camera::Projection;

use glam::Vec3;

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

            let (vertices, indices) =
                read_primitive(&primitive, buffers).into_vertices_and_indices();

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

fn read_primitive(
    primitive: &gltf::Primitive,
    buffers: &[gltf::buffer::Data],
) -> PrimitiveVertexProperties {
    let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|v| v.as_ref()));

    let positions = reader
        .read_positions()
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();

    let n = positions.len();

    let colors = reader
        .read_colors(0)
        .map(gltf::mesh::util::ReadColors::into_rgba_f32)
        .map_or_else(|| vec![[1.0; 4]; n], Iterator::collect);

    let texture_uvs = reader
        .read_tex_coords(0)
        .map(gltf::mesh::util::ReadTexCoords::into_f32)
        .map_or_else(|| vec![[0.0; 2]; n], Iterator::collect);

    let indices = reader.read_indices().map_or_else(
        || (0..n as u32).collect::<Vec<_>>(),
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

impl PrimitiveVertexProperties {
    fn into_vertices_and_indices(self) -> (Vec<Vertex>, Vec<u32>) {
        let tangents = self.tangents.unwrap(); // WIP

        let vertex = |i: usize, normal: [f32; 3]| Vertex {
            position: self.positions[i],
            color: self.colors[i],
            texture_uv: self.texture_uvs[i],
            normal,
            tangent: tangents[i],
        };

        if let Some(normals) = self.normals {
            let vertices = normals
                .into_iter()
                .enumerate()
                .map(|(i, normal)| vertex(i, normal))
                .collect();

            (vertices, self.indices)
        } else {
            let vertices: Vec<Vertex> = self
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|&tri| {
                    let [p0, p1, p2] = tri.map(|i| Vec3::from_array(self.positions[i as usize]));
                    let normal = (p1 - p0).cross(p2 - p0).normalize_or(Vec3::Y).to_array();
                    tri.map(|i| vertex(i as usize, normal))
                })
                .collect();

            let count = vertices.len() as u32;
            (vertices, (0..count).collect())
        }
    }
}
