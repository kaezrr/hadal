use core::mem::size_of;

use glam::{Mat3, Mat4, Vec3, Vec4};
use wgpu::util::DeviceExt;
use wgpu::{TexelCopyTextureInfo, TextureSampleType, TextureViewDescriptor};

use crate::engine::FallbackTextures;
use crate::model::{
    Camera, Environment, Light, Material, MaterialId, MaterialProperties, Mesh, Model, Scene,
    Texture, Transform,
};

#[derive(Debug)]
pub struct GpuScene {
    pub models: Vec<GpuModel>,
    pub environment: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
    pub materials: Vec<GpuMaterial>,
}

impl GpuScene {
    const ENVIRONMENT_BINDING: u32 = 0;

    pub fn new(
        scene: &Scene,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        model_layout: &wgpu::BindGroupLayout,
        material_layout: &wgpu::BindGroupLayout,
        fallback_textures: &FallbackTextures,
    ) -> Self {
        let models = scene
            .models
            .iter()
            .map(|model| GpuModel::new(model, device, model_layout))
            .collect();

        let environment = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: scene.label.as_deref(),
            contents: bytemuck::bytes_of(&GpuEnvironment::new(&scene.environment)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: scene.label.as_deref(),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: Self::ENVIRONMENT_BINDING,
                resource: environment.as_entire_binding(),
            }],
        });

        let materials = scene
            .materials
            .iter()
            .map(|material| {
                GpuMaterial::new(device, queue, material, fallback_textures, material_layout)
            })
            .collect();

        Self {
            models,
            environment,
            bind_group,
            materials,
        }
    }

    pub fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("GpuScene::bind_group_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: Self::ENVIRONMENT_BINDING,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(size_of::<GpuEnvironment>() as u64),
                },
                count: None,
            }],
        })
    }

    pub fn update_camera(&self, queue: &wgpu::Queue, camera: &Camera) {
        queue.write_buffer(
            &self.environment,
            0,
            bytemuck::bytes_of(&GpuCamera::new(camera)),
        );
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::NoUninit)]
pub struct GpuEnvironment {
    camera: GpuCamera,
    sun: GpuLight,
}

impl GpuEnvironment {
    pub fn new(environment: &Environment) -> Self {
        Self {
            camera: GpuCamera::new(&environment.camera),
            sun: GpuLight::new(&environment.sun),
        }
    }
}

#[derive(Debug)]
pub struct GpuModel {
    pub meshes: Vec<GpuMesh>,
    pub uniform_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

impl GpuModel {
    const UNIFORM_BINDING: u32 = 0;

    pub fn new(model: &Model, device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> Self {
        let meshes = model
            .meshes
            .iter()
            .map(|mesh| GpuMesh::new(mesh, device))
            .collect();

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: model.label.as_deref(),
            contents: bytemuck::bytes_of(&ModelUniform::new(&model.transform)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: model.label.as_deref(),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: Self::UNIFORM_BINDING,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        Self {
            meshes,
            uniform_buffer,
            bind_group,
        }
    }

    pub fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("GpuModel::bind_group_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: Self::UNIFORM_BINDING,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(size_of::<ModelUniform>() as u64),
                },
                count: None,
            }],
        })
    }

    pub fn update_transform(&self, queue: &wgpu::Queue, transform: &Transform) {
        queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::bytes_of(&ModelUniform::new(transform)),
        );
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::NoUninit)]
struct ModelUniform {
    transform: Mat4,
    normal: Mat4,
}

impl ModelUniform {
    fn new(model_transform: &Transform) -> Self {
        let transform = model_transform.matrix();
        let normal = Mat4::from_mat3(Mat3::from_mat4(transform).inverse().transpose());

        Self { transform, normal }
    }
}

#[derive(Debug)]
pub struct GpuMesh {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
    pub material_id: MaterialId,
}

impl GpuMesh {
    fn new(mesh: &Mesh, device: &wgpu::Device) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: mesh.label.as_deref(),
            contents: bytemuck::cast_slice(&mesh.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: mesh.label.as_deref(),
            contents: bytemuck::cast_slice(&mesh.indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            vertex_buffer,
            index_buffer,
            index_count: mesh.indices.len() as u32,
            material_id: mesh.material_id,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::NoUninit)]
pub struct GpuLight {
    color: Vec4,
    world_position: Vec4,
    world_direction: Vec4,
}

impl GpuLight {
    pub fn new(light: &Light) -> Self {
        let world_direction = (light.transform.rotation * Vec3::NEG_Z).to_homogeneous();

        Self {
            color: light.color.extend(light.intensity),
            world_position: light.transform.position.to_homogeneous(),
            world_direction,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::NoUninit)]
struct GpuCamera {
    world_position: Vec4,
    view_projection: Mat4,
}

impl GpuCamera {
    pub fn new(camera: &Camera) -> Self {
        Self {
            world_position: camera.transform.position.to_homogeneous(),
            view_projection: camera.view_proj_matrix(),
        }
    }
}

#[derive(Debug)]
#[expect(unused, reason = "material properties don't dynamically change yet")]
pub struct GpuMaterial {
    pub properties_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

impl GpuMaterial {
    const PROPERTIES_BINDING: u32 = 0;

    const BASE_COLOR_TEXTURE_BINDING: u32 = 1;
    const BASE_COLOR_SAMPLER_BINDING: u32 = 2;

    const NORMAL_TEXTURE_BINDING: u32 = 3;
    const NORMAL_SAMPLER_BINDING: u32 = 4;

    const EMISSIVE_TEXTURE_BINDING: u32 = 5;
    const EMISSIVE_SAMPLER_BINDING: u32 = 6;

    const METALLIC_ROUGHNESS_TEXTURE_BINDING: u32 = 7;
    const METALLIC_ROUGHNESS_SAMPLER_BINDING: u32 = 8;

    const OCCLUSION_TEXTURE_BINDING: u32 = 9;
    const OCCLUSION_SAMPLER_BINDING: u32 = 10;

    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        material: &Material,
        fallback_textures: &FallbackTextures,
        layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let properties_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: material.label.as_deref(),
            contents: bytemuck::bytes_of(&material.properties),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;

        let base_color_texture = material.base_color_texture.as_ref().map_or_else(
            || fallback_textures.base_color.clone(),
            |x| GpuTexture::new(device, queue, x, usage),
        );

        let normal_texture = material.normal_texture.as_ref().map_or_else(
            || fallback_textures.normal.clone(),
            |x| GpuTexture::new(device, queue, x, usage),
        );

        let emissive_texture = material.emissive_texture.as_ref().map_or_else(
            || fallback_textures.emissive.clone(),
            |x| GpuTexture::new(device, queue, x, usage),
        );

        let metallic_roughness_texture = material.metallic_roughness_texture.as_ref().map_or_else(
            || fallback_textures.metallic_roughness.clone(),
            |x| GpuTexture::new(device, queue, x, usage),
        );

        let occlusion_texture = material.occlusion_texture.as_ref().map_or_else(
            || fallback_textures.occlusion.clone(),
            |x| GpuTexture::new(device, queue, x, usage),
        );

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: material.label.as_deref(),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: Self::PROPERTIES_BINDING,
                    resource: properties_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: Self::BASE_COLOR_TEXTURE_BINDING,
                    resource: wgpu::BindingResource::TextureView(&base_color_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: Self::BASE_COLOR_SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(&base_color_texture.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: Self::NORMAL_TEXTURE_BINDING,
                    resource: wgpu::BindingResource::TextureView(&normal_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: Self::NORMAL_SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(&normal_texture.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: Self::EMISSIVE_TEXTURE_BINDING,
                    resource: wgpu::BindingResource::TextureView(&emissive_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: Self::EMISSIVE_SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(&emissive_texture.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: Self::METALLIC_ROUGHNESS_TEXTURE_BINDING,
                    resource: wgpu::BindingResource::TextureView(&metallic_roughness_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: Self::METALLIC_ROUGHNESS_SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(&metallic_roughness_texture.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: Self::OCCLUSION_TEXTURE_BINDING,
                    resource: wgpu::BindingResource::TextureView(&occlusion_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: Self::OCCLUSION_SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(&occlusion_texture.sampler),
                },
            ],
        });

        Self {
            properties_buffer,
            bind_group,
        }
    }

    pub fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("GpuMaterial::bind_group_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: Self::PROPERTIES_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            size_of::<MaterialProperties>() as u64
                        ),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::BASE_COLOR_TEXTURE_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::BASE_COLOR_SAMPLER_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::NORMAL_TEXTURE_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::NORMAL_SAMPLER_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::EMISSIVE_TEXTURE_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::EMISSIVE_SAMPLER_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::METALLIC_ROUGHNESS_TEXTURE_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::METALLIC_ROUGHNESS_SAMPLER_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::OCCLUSION_TEXTURE_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::OCCLUSION_SAMPLER_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        })
    }
}

#[derive(Debug, Clone)]
pub struct GpuTexture {
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
}

impl GpuTexture {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture: &Texture,
        usage: wgpu::TextureUsages,
    ) -> Self {
        let gpu_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: texture.label.as_deref(),
            size: texture.size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: texture.format,
            usage,
            view_formats: &[],
        });

        if let Some(data) = texture.data.as_ref() {
            queue.write_texture(
                TexelCopyTextureInfo {
                    texture: &gpu_texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: texture
                        .format
                        .block_copy_size(None)
                        .map(|x| x * texture.size.width),
                    rows_per_image: Some(texture.size.height),
                },
                texture.size,
            );
        }

        let view = gpu_texture.create_view(&TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: texture.sampler.address_mode_u,
            address_mode_v: texture.sampler.address_mode_v,
            mag_filter: texture.sampler.mag_filter,
            min_filter: texture.sampler.min_filter,
            mipmap_filter: texture.sampler.mipmap_filter,
            ..Default::default()
        });

        Self { view, sampler }
    }

    pub fn from_pixel(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        rgba: [u8; 4],
        format: wgpu::TextureFormat,
    ) -> Self {
        let size = wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        };

        let gpu_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("GpuTexture::from_pixel"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &gpu_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            size,
        );

        let view = gpu_texture.create_view(&TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());

        Self { view, sampler }
    }
}
