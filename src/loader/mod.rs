mod builder;
mod geometry;
mod material;

use std::path::Path;

use glam::Mat4;

use crate::loader::builder::SceneBuilder;
use crate::loader::material::build_materials;
use crate::model::{Environment, Light, Scene};

/// # Errors
/// This function errors if the file fails to import, doesn't follow GLTF spec, or has no scenes.
pub fn load_gltf(path: impl AsRef<Path>) -> crate::Result<Scene> {
    let (document, buffers, images) = gltf::import(path)?;

    let scene = document
        .default_scene()
        .or_else(|| document.scenes().next())
        .ok_or(crate::Error::NoScenes)?;

    let mut builder = SceneBuilder::new(&buffers);
    for root in scene.nodes() {
        builder.visit_node(&root, Mat4::IDENTITY);
    }

    if builder.cameras.len() > 1 {
        log::warn!(
            "Found {} cameras, only using the first one.",
            builder.cameras.len()
        );
    }

    Ok(Scene {
        label: scene.name().map(String::from),
        environment: Environment {
            camera: builder.cameras.into_iter().next().unwrap_or_default(),
            sun: Light::SUN,
        },
        models: builder.models,
        materials: build_materials(document.materials(), &images),
    })
}
