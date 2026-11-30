use core::mem::size_of;

use glam::{Mat4, Vec3, Vec4};
use wgpu::{TexelCopyTextureInfo, TextureSampleType, TextureViewDescriptor, util::DeviceExt};

use crate::model::{
    Camera, Light, Material, MaterialId, MaterialProperties, Mesh, Model, Scene, Texture, Transform,
};

#[derive(Debug)]
pub struct GpuScene {
    pub models: Vec<GpuModel>,
    pub camera_buffer: wgpu::Buffer,
    pub sun_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
    pub materials: Vec<GpuMaterial>,
}

impl GpuScene {
    const CAMERA_BINDING: u32 = 0;
    const SUN_BINDING: u32 = 1;

    pub fn new(
        scene: &Scene,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        model_layout: &wgpu::BindGroupLayout,
        material_layout: &wgpu::BindGroupLayout,
        fallback_texture: &GpuTexture,
    ) -> Self {
        let models = scene
            .models
            .iter()
            .map(|model| GpuModel::new(model, device, model_layout))
            .collect();

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: scene.label.as_deref(),
            contents: bytemuck::bytes_of(&GpuCamera::new(&scene.camera)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let sun_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: scene.label.as_deref(),
            contents: bytemuck::bytes_of(&GpuLight::new(&scene.sun)),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: scene.label.as_deref(),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: Self::CAMERA_BINDING,
                    resource: camera_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: Self::SUN_BINDING,
                    resource: sun_buffer.as_entire_binding(),
                },
            ],
        });

        let materials = scene
            .materials
            .iter()
            .map(|material| {
                GpuMaterial::new(device, queue, material, fallback_texture, material_layout)
            })
            .collect();

        Self {
            models,
            camera_buffer,
            sun_buffer,
            bind_group,
            materials,
        }
    }

    pub fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("GpuScene::bind_group_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: Self::CAMERA_BINDING,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(size_of::<GpuCamera>() as u64),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::SUN_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(size_of::<GpuLight>() as u64),
                    },
                    count: None,
                },
            ],
        })
    }

    pub fn update_camera(&self, queue: &wgpu::Queue, camera: &Camera) {
        queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&GpuCamera::new(camera)),
        );
    }
}

#[derive(Debug)]
pub struct GpuModel {
    pub meshes: Vec<GpuMesh>,
    pub transform_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

impl GpuModel {
    const TRANSFORM_BINDING: u32 = 0;

    pub fn new(model: &Model, device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> Self {
        let meshes = model
            .meshes
            .iter()
            .map(|mesh| GpuMesh::new(mesh, device))
            .collect();

        let transform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: model.label.as_deref(),
            contents: bytemuck::bytes_of(&model.transform.matrix()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: model.label.as_deref(),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: Self::TRANSFORM_BINDING,
                resource: transform_buffer.as_entire_binding(),
            }],
        });

        Self {
            meshes,
            transform_buffer,
            bind_group,
        }
    }

    pub fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("GpuModel::bind_group_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: Self::TRANSFORM_BINDING,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(size_of::<Mat4>() as u64),
                },
                count: None,
            }],
        })
    }

    pub fn update_transform(&self, queue: &wgpu::Queue, transform: &Transform) {
        queue.write_buffer(
            &self.transform_buffer,
            0,
            bytemuck::bytes_of(&transform.matrix()),
        );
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
struct GpuLight {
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
pub struct GpuMaterial {
    pub properties_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

impl GpuMaterial {
    const PROPERTIES_BINDING: u32 = 0;
    const BASE_COLOR_TEXTURE_BINDING: u32 = 1;
    const BASE_COLOR_SAMPLER_BINDING: u32 = 2;

    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        material: &Material,
        fallback_texture: &GpuTexture,
        layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let properties_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: material.label.as_deref(),
            contents: bytemuck::bytes_of(&material.properties),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        let owned_base_color_texture = material
            .base_color_texture
            .as_ref()
            .map(|x| GpuTexture::new(device, queue, x));

        let base_color_texture = owned_base_color_texture
            .as_ref()
            .unwrap_or(fallback_texture);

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
            ],
        })
    }
}

#[derive(Debug)]
pub struct GpuTexture {
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
}

impl GpuTexture {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, texture: &Texture) -> Self {
        let gpu_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: texture.label.as_deref(),
            size: texture.size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: texture.format,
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
            &texture.data,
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
        is_srgb: bool,
    ) -> Self {
        let size = wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        };

        let format = if is_srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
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
