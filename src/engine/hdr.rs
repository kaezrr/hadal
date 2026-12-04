use wgpu::TextureUsages;
use wgpu::util::DeviceExt;

use crate::engine::gpu::GpuContext;
use crate::engine::model::GpuTexture;
use crate::model::{self, Texture};

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::NoUninit)]
pub struct HdrTonemap {
    pub exposure: f32,
    _pad0: [f32; 3],
}

impl Default for HdrTonemap {
    fn default() -> Self {
        Self {
            exposure: 1.0,
            _pad0: Default::default(),
        }
    }
}

pub struct HdrTonemapPipeline {
    pipeline: wgpu::RenderPipeline,
    buffer: wgpu::Buffer,
    hdr_texture: GpuTexture,
    bind_group: wgpu::BindGroup,
    bind_group_layout: wgpu::BindGroupLayout,
}

impl HdrTonemapPipeline {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

    const BUFFER_BINDING: u32 = 0;
    const TEXTURE_BINDING: u32 = 1;
    const SAMPLER_BINDING: u32 = 2;

    pub fn new(gpu: &GpuContext, tonemap: &HdrTonemap) -> Self {
        let buffer = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("HdrTonemapPipeline::buffer"),
                contents: bytemuck::bytes_of(tonemap),
                usage: wgpu::BufferUsages::UNIFORM,
            });

        let bind_group_layout =
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("HdrTonemapPipeline::bindgroup_layout"),
                    entries: &[
                        wgpu::BindGroupLayoutEntry {
                            binding: Self::BUFFER_BINDING,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: wgpu::BufferSize::new(
                                    size_of::<HdrTonemap>() as u64
                                ),
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: Self::TEXTURE_BINDING,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Texture {
                                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                                view_dimension: wgpu::TextureViewDimension::D2,
                                multisampled: false,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: Self::SAMPLER_BINDING,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                            count: None,
                        },
                    ],
                });

        let hdr_texture = GpuTexture::new(
            &gpu.device,
            &gpu.queue,
            &Texture {
                label: Some("HdrTonemap::surface_texture".to_string()),
                data: None,
                size: wgpu::Extent3d {
                    width: gpu.config.width,
                    height: gpu.config.height,
                    depth_or_array_layers: 1,
                },
                format: Self::FORMAT,
                sampler: model::Sampler::default(),
            },
            TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
        );

        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("HdrTonemapPipeline::bind_group"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: Self::BUFFER_BINDING,
                    resource: buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: Self::TEXTURE_BINDING,
                    resource: wgpu::BindingResource::TextureView(&hdr_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: Self::SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(&hdr_texture.sampler),
                },
            ],
        });

        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("HdrTonemapPipeline::layout"),
                bind_group_layouts: &[Some(&bind_group_layout)],
                immediate_size: 0,
            });

        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("hdr-tonemap.wgsl"),
                source: wgpu::ShaderSource::Wgsl(
                    include_str!("../../res/shaders-wgsl/hdr-tonemap.wgsl").into(),
                ),
            });

        let pipeline = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("HdrTonemapPipeline::pipeline"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face: wgpu::FrontFace::Ccw,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: gpu.config.format,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });

        Self {
            pipeline,
            buffer,
            hdr_texture,
            bind_group,
            bind_group_layout,
        }
    }

    pub fn update_surface(&mut self, gpu: &GpuContext) {
        self.hdr_texture = GpuTexture::new(
            &gpu.device,
            &gpu.queue,
            &Texture {
                label: Some("HdrTonemap::surface_texture".to_string()),
                data: None,
                size: wgpu::Extent3d {
                    width: gpu.config.width,
                    height: gpu.config.height,
                    depth_or_array_layers: 1,
                },
                format: wgpu::TextureFormat::Rgba16Float,
                sampler: model::Sampler::default(),
            },
            TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
        );

        self.bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("HdrTonemapPipeline::bind_group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: Self::BUFFER_BINDING,
                    resource: self.buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: Self::TEXTURE_BINDING,
                    resource: wgpu::BindingResource::TextureView(&self.hdr_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: Self::SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(&self.hdr_texture.sampler),
                },
            ],
        });
    }

    pub const fn hdr_view(&self) -> &wgpu::TextureView {
        &self.hdr_texture.view
    }

    pub fn record(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("HdrTonemapPipeline::render_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::DontCare(unsafe { wgpu::LoadOpDontCare::enabled() }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, &self.bind_group, &[]);
        render_pass.draw(0..3, 0..1);
    }
}
