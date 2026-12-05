use gltf::image::{Data, Format};
use wgpu::TextureFormat;

use crate::model::{Material, MaterialProperties, Texture};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ColorSpace {
    Srgb,
    Linear,
}

pub fn build_materials(materials: gltf::iter::Materials, images: &[Data]) -> Vec<Material> {
    std::iter::once(Material::default())
        .chain(materials.map(|material| build_material(&material, images)))
        .collect()
}

fn build_material(material: &gltf::Material, images: &[Data]) -> Material {
    let pbr = material.pbr_metallic_roughness();

    let properties = MaterialProperties {
        base_color_factor: pbr.base_color_factor(),
        normal_scalar: material.normal_texture().map_or(1.0, |x| x.scale()),
        emissive_factor: material.emissive_factor(),
        metallic_factor: pbr.metallic_factor(),
        roughness_factor: pbr.roughness_factor(),
        ..Default::default()
    };

    let base_color_texture = pbr.base_color_texture().and_then(|texture| {
        if texture.tex_coord() != 0 {
            log::warn!("Non TEXCOORD0 texture detected!");
            return None;
        }
        Some(build_texture(&texture.texture(), images, ColorSpace::Srgb))
    });

    let normal_texture = material.normal_texture().and_then(|texture| {
        if texture.tex_coord() != 0 {
            log::warn!("Non TEXCOORD0 texture detected!");
            return None;
        }
        Some(build_texture(
            &texture.texture(),
            images,
            ColorSpace::Linear,
        ))
    });

    let emissive_texture = material.emissive_texture().and_then(|texture| {
        if texture.tex_coord() != 0 {
            log::warn!("Non TEXCOORD0 texture detected!");
            return None;
        }
        Some(build_texture(&texture.texture(), images, ColorSpace::Srgb))
    });

    let metallic_roughness_texture = pbr.metallic_roughness_texture().and_then(|texture| {
        if texture.tex_coord() != 0 {
            log::warn!("Non TEXCOORD0 texture detected!");
            return None;
        }
        Some(build_texture(
            &texture.texture(),
            images,
            ColorSpace::Linear,
        ))
    });

    let occlusion_texture = material.occlusion_texture().and_then(|texture| {
        if texture.tex_coord() != 0 {
            log::warn!("Non TEXCOORD0 texture detected!");
            return None;
        }
        Some(build_texture(
            &texture.texture(),
            images,
            ColorSpace::Linear,
        ))
    });

    Material {
        label: material.name().map(String::from),
        base_color_texture,
        properties,
        normal_texture,
        emissive_texture,
        metallic_roughness_texture,
        occlusion_texture,
    }
}

fn build_texture(texture: &gltf::Texture, images: &[Data], image_type: ColorSpace) -> Texture {
    let image = &images[texture.source().index()];
    let (data, format) = convert_image(&image.pixels, image.format, image_type);

    Texture {
        label: texture.name().map(String::from),
        data: Some(data),
        size: wgpu::Extent3d {
            width: image.width,
            height: image.height,
            depth_or_array_layers: 1,
        },
        format,
        sampler: texture.sampler().into(),
    }
}

/// Converts glTF image data to wgpu-compatible pixels (padding RGB to RGBA) and the matching format.
fn convert_image(data: &[u8], format: Format, color_space: ColorSpace) -> (Vec<u8>, TextureFormat) {
    let rgba8 = match color_space {
        ColorSpace::Srgb => TextureFormat::Rgba8UnormSrgb,
        ColorSpace::Linear => TextureFormat::Rgba8Unorm,
    };

    match (format, color_space) {
        // No R8 sRGB format exists: replicate gray into RGB with opaque alpha.
        (Format::R8, ColorSpace::Srgb) => (
            data.iter().flat_map(|&v| [v, v, v, 0xFF]).collect(),
            TextureFormat::Rgba8UnormSrgb,
        ),

        (Format::R8, ColorSpace::Linear) => (data.to_vec(), TextureFormat::R8Unorm),

        // No sRGB variant exists for Rg8 either, so color space is ignored here.
        (Format::R8G8, _) => (data.to_vec(), TextureFormat::Rg8Unorm),

        (Format::R8G8B8, _) => (pad_rgb_to_rgba::<3>(data, &[0xFF]), rgba8),

        (Format::R8G8B8A8, _) => (data.to_vec(), rgba8),

        (Format::R16, _) => (data.to_vec(), TextureFormat::R16Unorm),

        (Format::R16G16, _) => (data.to_vec(), TextureFormat::Rg16Unorm),

        (Format::R16G16B16, _) => (
            pad_rgb_to_rgba::<6>(data, &[0xFF; 2]),
            TextureFormat::Rgba16Unorm,
        ),

        (Format::R16G16B16A16, _) => (data.to_vec(), TextureFormat::Rgba16Unorm),

        (Format::R32G32B32FLOAT, _) => (
            pad_rgb_to_rgba::<12>(data, &1.0f32.to_ne_bytes()),
            TextureFormat::Rgba32Float,
        ),

        (Format::R32G32B32A32FLOAT, _) => (data.to_vec(), TextureFormat::Rgba32Float),
    }
}

fn pad_rgb_to_rgba<const RGB_BYTES: usize>(data: &[u8], alpha: &[u8]) -> Vec<u8> {
    let (pixels, remainder) = data.as_chunks::<RGB_BYTES>();

    debug_assert!(
        remainder.is_empty(),
        "Pixel data is not divisible by RGB chunk length"
    );

    let mut out = Vec::with_capacity(pixels.len() * (RGB_BYTES + alpha.len()));
    for bytes in pixels {
        out.extend_from_slice(bytes);
        out.extend_from_slice(alpha);
    }
    out
}
