mod gpu;
mod model;

use crate::{
    Result,
    engine::model::{GpuModel, GpuScene},
    load_gltf,
    model::{Camera, Mesh, Model, Scene, Transform, Vertex},
};
use glam::Vec3;
use std::num::NonZeroU32;
use wgpu::{
    IndexFormat, PipelineCompilationOptions, RenderPassColorAttachment, RenderPassDescriptor,
    TextureViewDescriptor, wgt::WgpuHasDisplayHandle,
};

pub struct Engine {
    gpu: gpu::GpuContext,
    render_pipeline: wgpu::RenderPipeline,

    model_bindgroup_layout: wgpu::BindGroupLayout,
    scene_bindgroup_layout: wgpu::BindGroupLayout,

    render_scene: GpuScene,
    scene: Scene,
}

impl Engine {
    pub fn new<T>(display: T, width: NonZeroU32, height: NonZeroU32) -> Result<Self>
    where
        T: WgpuHasDisplayHandle + Into<wgpu::SurfaceTarget<'static>> + Clone,
    {
        let gpu = pollster::block_on(gpu::GpuContext::new(display, width, height))?;

        let model_bindgroup_layout = GpuModel::create_bind_group_layout(&gpu.device);
        let scene_bindgroup_layout = GpuScene::create_bind_group_layout(&gpu.device);

        let scene = build_cube_scene();

        let render_scene = GpuScene::new(
            &scene,
            &gpu.device,
            &scene_bindgroup_layout,
            &model_bindgroup_layout,
        );

        let render_pipeline_layout =
            gpu.device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("render_pipeline_layout"),
                    bind_group_layouts: &[
                        Some(&scene_bindgroup_layout),
                        Some(&model_bindgroup_layout),
                    ],
                    immediate_size: 0,
                });

        let shader_module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("shader_module"),
                source: wgpu::ShaderSource::Wgsl(
                    include_str!("../../res/shaders/box.slang.wgsl").into(),
                ),
            });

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
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader_module,
                    entry_point: Some("fs_main"),
                    compilation_options: PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: gpu.config.format,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });

        Ok(Self {
            gpu,
            render_pipeline,
            model_bindgroup_layout,
            scene_bindgroup_layout,
            render_scene,
            scene,
        })
    }

    pub fn render_frame(&mut self) {
        let Some((surface_texture, reconfig_surface)) = self.gpu.acquire_surface() else {
            log::warn!("Could not obtain surface texture, skipping frame...");
            return;
        };

        let surface_view = surface_texture.texture.create_view(&TextureViewDescriptor {
            label: Some("surface_view"),
            format: Some(self.gpu.config.format),
            dimension: Some(wgpu::TextureViewDimension::D2),
            usage: Some(self.gpu.config.usage),
            ..Default::default()
        });

        let mut command_encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        let mut render_pass = command_encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("render_pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &surface_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });

        render_pass.set_pipeline(&self.render_pipeline);
        render_pass.set_bind_group(0, &self.render_scene.bind_group, &[]);

        for model in &self.render_scene.models {
            render_pass.set_bind_group(1, &model.bind_group, &[]);

            for mesh in &model.meshes {
                render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                render_pass.set_index_buffer(mesh.index_buffer.slice(..), IndexFormat::Uint32);
                render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
            }
        }

        drop(render_pass);

        let transform = &mut self.scene.models[0].transform;

        transform.rotation *=
            glam::Quat::from_axis_angle(Vec3::new(1.0, 1.0, 0.0), 0.1f32.to_radians()).normalize();

        self.render_scene.models[0].update_transform(&self.gpu.queue, transform);

        self.gpu.queue.submit([command_encoder.finish()]);
        self.gpu.queue.present(surface_texture);

        if reconfig_surface {
            self.gpu.configure_surface();
        }
    }

    pub fn resize_surface(&mut self, width: NonZeroU32, height: NonZeroU32) {
        self.gpu.configure_surface_with_size(width, height);
    }
}

use glam::Quat;

pub fn build_cube_scene() -> Scene {
    let h = 0.5;

    // (4 corners CCW seen from outside, face color)
    let faces: [([[f32; 3]; 4], [f32; 3]); 6] = [
        (
            [[h, -h, h], [h, -h, -h], [h, h, -h], [h, h, h]],
            [1.0, 0.0, 0.0],
        ), // +X red
        (
            [[-h, -h, -h], [-h, -h, h], [-h, h, h], [-h, h, -h]],
            [0.0, 1.0, 1.0],
        ), // -X cyan
        (
            [[-h, h, h], [h, h, h], [h, h, -h], [-h, h, -h]],
            [0.0, 1.0, 0.0],
        ), // +Y green
        (
            [[-h, -h, -h], [h, -h, -h], [h, -h, h], [-h, -h, h]],
            [1.0, 0.0, 1.0],
        ), // -Y magenta
        (
            [[-h, -h, h], [h, -h, h], [h, h, h], [-h, h, h]],
            [0.0, 0.0, 1.0],
        ), // +Z blue
        (
            [[h, -h, -h], [-h, -h, -h], [-h, h, -h], [h, h, -h]],
            [1.0, 1.0, 0.0],
        ), // -Z yellow
    ];

    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);

    for (corners, color) in faces {
        let base = vertices.len() as u32;
        for p in corners {
            vertices.push(Vertex {
                position: Vec3::from_array(p),
                color: Vec3::from_array(color),
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    Scene {
        label: Some("Cube Scene".to_string()),

        models: vec![Model {
            label: Some("Cube".to_string()),
            meshes: vec![Mesh {
                label: Some("Cube".to_string()),
                vertices,
                indices,
            }],
            transform: Transform::IDENTITY,
        }],

        camera: Camera {
            transform: Transform {
                position: Vec3::new(0.0, 0.0, 5.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
            aspect_ratio: 960. / 640.,
            z_far: 1.,
            z_near: 100.,
            vertical_fov: 75.,
        },
    }
}
