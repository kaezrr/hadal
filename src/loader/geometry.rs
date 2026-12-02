use std::collections::HashMap;

use crate::model::Vertex;

pub enum Geometry {
    Unrolled(Vec<Vertex>),
    Indexed(Vec<Vertex>, Vec<u32>),
}

impl Geometry {
    pub fn into_unrolled(self) -> Vec<Vertex> {
        match self {
            Self::Unrolled(vertices) => vertices,
            Self::Indexed(vertices, indices) => {
                indices.into_iter().map(|i| vertices[i as usize]).collect()
            }
        }
    }

    pub fn into_indexed(self) -> (Vec<Vertex>, Vec<u32>) {
        match self {
            Self::Unrolled(vertices) => deduplicate_vertices(vertices),
            Self::Indexed(vertices, indices) => (vertices, indices),
        }
    }

    pub fn for_each_vertex<F: FnMut(&mut Vertex)>(mut self, mut_fn: F) -> Self {
        match &mut self {
            Self::Unrolled(v) | Self::Indexed(v, _) => v.iter_mut().for_each(mut_fn),
        }
        self
    }

    pub fn with_fallback_tangents(self) -> Self {
        self.for_each_vertex(|vertex| {
            vertex.tangent = crate::mikktspace::generate_fallback_tangent(vertex.normal);
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct VertexKey {
    position: [u32; 3],
    color: [u32; 4],
    texture_uv: [u32; 2],
    normal: [u32; 3],
    tangent: [u32; 4],
}

impl From<Vertex> for VertexKey {
    fn from(value: Vertex) -> Self {
        Self {
            position: convert_f32_array_to_u32(value.position),
            color: convert_f32_array_to_u32(value.color),
            texture_uv: convert_f32_array_to_u32(value.texture_uv),
            normal: convert_f32_array_to_u32(value.normal),
            tangent: convert_f32_array_to_u32(value.tangent),
        }
    }
}

fn convert_f32_array_to_u32<const T: usize>(attr: [f32; T]) -> [u32; T] {
    attr.map(|f| (if f == 0.0 { 0.0 } else { f }).to_bits())
}

fn deduplicate_vertices(vertices: Vec<Vertex>) -> (Vec<Vertex>, Vec<u32>) {
    let mut hashmap: HashMap<VertexKey, u32> = HashMap::with_capacity(vertices.len() / 2);

    let mut dedup_vertices = Vec::with_capacity(vertices.len() / 2);
    let mut indices = Vec::with_capacity(vertices.len());

    for vertex in vertices {
        let index = hashmap.entry(VertexKey::from(vertex)).or_insert_with(|| {
            dedup_vertices.push(vertex);
            dedup_vertices.len() as u32 - 1
        });

        indices.push(*index);
    }

    log::info!(
        "Deduplication reduced vertex count by: {}%",
        (1.0 - (dedup_vertices.len() as f32 / indices.len() as f32)) * 100.
    );

    (dedup_vertices, indices)
}
