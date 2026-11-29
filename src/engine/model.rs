use glam::{Mat4, Vec3, Vec4};
use wgpu::util::DeviceExt;

use crate::model::{Camera, Light, Mesh, Model, Scene, Transform};

#[derive(Debug)]
pub struct GpuScene {
    pub models: Vec<GpuModel>,
    pub camera_buffer: wgpu::Buffer,
    pub sun_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

impl GpuScene {
    const CAMERA_BINDING: u32 = 0;
    const SUN_BINDING: u32 = 1;

    pub fn new(
        scene: &Scene,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        model_layout: &wgpu::BindGroupLayout,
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

        Self {
            models,
            camera_buffer,
            sun_buffer,
            bind_group,
        }
    }

    pub fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("GpuModel::bind_group_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: Self::CAMERA_BINDING,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            core::mem::size_of::<GpuCamera>() as u64
                        ),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: Self::SUN_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            core::mem::size_of::<GpuLight>() as u64
                        ),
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
                    min_binding_size: wgpu::BufferSize::new(core::mem::size_of::<Mat4>() as u64),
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
