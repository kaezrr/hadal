mod gpu;
mod hdr;
mod model;

use std::num::NonZeroU32;

use wgpu::wgt::WgpuHasDisplayHandle;
use wgpu::{
    DepthBiasState, DepthStencilState, IndexFormat, PipelineCompilationOptions,
    RenderPassColorAttachment, RenderPassDepthStencilAttachment, RenderPassDescriptor,
    StencilState, TextureViewDescriptor,
};

use crate::Result;
use crate::engine::hdr::HdrTonemapPipeline;
use crate::engine::model::{GpuMaterial, GpuModel, GpuScene, GpuTexture};
use crate::model::{Scene, Vertex};

pub struct Engine {
    gpu: gpu::GpuContext,
    render_pipeline: wgpu::RenderPipeline,
    hdr_tonemap_pipeline: HdrTonemapPipeline,

    depth_buffer: DepthBuffer,
    scene: GpuScene,
}

impl Engine {
    pub fn new<T>(display: T, scene: &Scene, width: NonZeroU32, height: NonZeroU32) -> Result<Self>
    where
        T: WgpuHasDisplayHandle + Into<wgpu::SurfaceTarget<'static>> + Clone,
    {
        let gpu = pollster::block_on(gpu::GpuContext::new(display, width, height))?;

        let model_bindgroup_layout = GpuModel::create_bind_group_layout(&gpu.device);
        let scene_bindgroup_layout = GpuScene::create_bind_group_layout(&gpu.device);
        let material_bindgroup_layout = GpuMaterial::create_bind_group_layout(&gpu.device);

        let render_scene = GpuScene::new(
            scene,
            &gpu.device,
            &gpu.queue,
            &scene_bindgroup_layout,
            &model_bindgroup_layout,
            &material_bindgroup_layout,
            &FallbackTextures::new(&gpu.device, &gpu.queue),
        );

        let render_pipeline_layout =
            gpu.device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("render_pipeline_layout"),
                    bind_group_layouts: &[
                        Some(&scene_bindgroup_layout),
                        Some(&model_bindgroup_layout),
                        Some(&material_bindgroup_layout),
                    ],
                    immediate_size: 0,
                });

        let shader_module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("shader_module"),
                source: wgpu::ShaderSource::Wgsl(
                    include_str!("../../res/shaders-wgsl/forward-renderer.wgsl").into(),
                ),
            });

        let depth_buffer = DepthBuffer::new(
            &gpu.device,
            NonZeroU32::new(gpu.config.width).ok_or(crate::Error::ZeroSizedWindow)?,
            NonZeroU32::new(gpu.config.height).ok_or(crate::Error::ZeroSizedWindow)?,
        );

        let render_pipeline = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("render_pipeline"),
                layout: Some(&render_pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader_module,
                    entry_point: Some("vs_main"),
                    compilation_options: PipelineCompilationOptions::default(),
                    buffers: &[Some(Vertex::LAYOUT)],
                },

                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default()
                },

                depth_stencil: Some(DepthStencilState {
                    format: DepthBuffer::FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: StencilState::default(),
                    bias: DepthBiasState::default(),
                }),

                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader_module,
                    entry_point: Some("fs_main"),
                    compilation_options: PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: HdrTonemapPipeline::FORMAT,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });

        let hdr_tonemap_pipeline = HdrTonemapPipeline::new(&gpu, &hdr::HdrTonemap::default());

        Ok(Self {
            gpu,
            render_pipeline,
            hdr_tonemap_pipeline,

            depth_buffer,
            scene: render_scene,
        })
    }

    pub fn render_frame(&self) {
        let Some((surface_texture, reconfig_surface)) = self.gpu.acquire_surface() else {
            log::warn!("Could not obtain surface texture, skipping frame...");
            return;
        };

        let mut command_encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        let mut render_pass = command_encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("render_pass"),

            color_attachments: &[Some(RenderPassColorAttachment {
                view: self.hdr_tonemap_pipeline.hdr_view(),
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],

            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &self.depth_buffer.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),

            ..Default::default()
        });

        render_pass.set_pipeline(&self.render_pipeline);
        render_pass.set_bind_group(0, &self.scene.bind_group, &[]);

        for model in &self.scene.models {
            render_pass.set_bind_group(1, &model.bind_group, &[]);

            for mesh in &model.meshes {
                let material = &self.scene.materials[mesh.material_id.get()];
                render_pass.set_bind_group(2, &material.bind_group, &[]);

                render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                render_pass.set_index_buffer(mesh.index_buffer.slice(..), IndexFormat::Uint32);

                render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
            }
        }

        drop(render_pass);

        let surface_view = surface_texture.texture.create_view(&TextureViewDescriptor {
            label: Some("surface_view"),
            format: Some(self.gpu.config.format),
            dimension: Some(wgpu::TextureViewDimension::D2),
            usage: Some(self.gpu.config.usage),
            ..Default::default()
        });

        self.hdr_tonemap_pipeline
            .record(&mut command_encoder, &surface_view);

        self.gpu.queue.submit([command_encoder.finish()]);
        self.gpu.queue.present(surface_texture);

        if reconfig_surface {
            self.gpu.configure_surface();
        }
    }

    // WARN: This will break once you start reordering or adding/removing models in the scene
    /// Synchronize internal GPU resources for the given scene, should be called before `Engine::render_frame`
    pub fn synchronize(&self, scene: &Scene) {
        // Update all the models
        for (gpu_model, model) in self.scene.models.iter().zip(scene.models.iter()) {
            gpu_model.update_transform(&self.gpu.queue, &model.transform);
        }

        // Update the camera
        let camera = &scene.environment.camera;
        self.scene.update_camera(&self.gpu.queue, camera);
    }

    pub fn resize_surface(&mut self, width: NonZeroU32, height: NonZeroU32) {
        self.gpu.configure_surface_with_size(width, height);
        self.depth_buffer = DepthBuffer::new(&self.gpu.device, width, height);
        self.hdr_tonemap_pipeline.update_surface(&self.gpu);
    }
}

pub struct DepthBuffer {
    view: wgpu::TextureView,
}

impl DepthBuffer {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth16Unorm;

    pub fn new(device: &wgpu::Device, width: NonZeroU32, height: NonZeroU32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("DepthTexture::texture"),
            size: wgpu::Extent3d {
                width: width.into(),
                height: height.into(),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Self::FORMAT,
            usage: wgpu::TextureUsages::TRANSIENT_ATTACHMENT
                | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self { view }
    }
}

pub struct FallbackTextures {
    pub base_color: GpuTexture,
    pub normal: GpuTexture,
    pub emissive: GpuTexture,
    pub metallic_roughness: GpuTexture,
    pub occlusion: GpuTexture,
}

impl FallbackTextures {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self {
            base_color: GpuTexture::from_pixel(
                device,
                queue,
                [255; 4],
                wgpu::TextureFormat::Rgba8UnormSrgb,
            ),
            normal: GpuTexture::from_pixel(
                device,
                queue,
                [128, 128, 255, 255],
                wgpu::TextureFormat::Rgba8Unorm,
            ),
            emissive: GpuTexture::from_pixel(
                device,
                queue,
                [0, 0, 0, 255],
                wgpu::TextureFormat::Rgba8UnormSrgb,
            ),
            metallic_roughness: GpuTexture::from_pixel(
                device,
                queue,
                [255, 255, 255, 255],
                wgpu::TextureFormat::Rgba8Unorm,
            ),
            occlusion: GpuTexture::from_pixel(
                device,
                queue,
                [255, 255, 255, 255],
                wgpu::TextureFormat::Rgba8Unorm,
            ),
        }
    }
}
