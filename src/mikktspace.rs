use glam::Vec3;

use crate::model::Vertex;

#[repr(transparent)]
pub struct MikktspaceVertices(pub Vec<Vertex>);

impl MikktspaceVertices {
    fn get(&self, face: usize, vert: usize) -> &Vertex {
        &self.0[face * 3 + vert]
    }

    fn get_mut(&mut self, face: usize, vert: usize) -> &mut Vertex {
        &mut self.0[face * 3 + vert]
    }
}

impl bevy_mikktspace::Geometry for MikktspaceVertices {
    fn num_faces(&self) -> usize {
        self.0.len() / 3 // triangles = #vertices / 3
    }

    fn num_vertices_of_face(&self, _face: usize) -> usize {
        3 // face = triangle
    }

    fn position(&self, face: usize, vert: usize) -> [f32; 3] {
        self.get(face, vert).position
    }

    fn normal(&self, face: usize, vert: usize) -> [f32; 3] {
        self.get(face, vert).normal
    }

    fn tex_coord(&self, face: usize, vert: usize) -> [f32; 2] {
        self.get(face, vert).texture_uv
    }

    fn set_tangent(
        &mut self,
        tangent_space: Option<bevy_mikktspace::TangentSpace>,
        face: usize,
        vert: usize,
    ) {
        let vertex = self.get_mut(face, vert);
        vertex.tangent = tangent_space.map_or_else(
            || generate_fallback_tangent(vertex.normal),
            |x| {
                // Flip the bitangent_w because the bevy_mikktspace crate assumes V points upwards, not
                // downards, which is the exact opposite of GLTF standard
                let mut tangent = x.tangent_encoded();
                tangent[3] = -tangent[3];
                tangent
            },
        );
    }
}

pub fn generate_fallback_tangent(normal: [f32; 3]) -> [f32; 4] {
    Vec3::from_array(normal)
        .any_orthonormal_vector()
        .extend(1.0)
        .to_array()
}
