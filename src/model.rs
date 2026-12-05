use glam::{Mat4, Quat, Vec3};
use gltf::texture::WrappingMode;

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::NoUninit)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
    pub texture_uv: [f32; 2],
    pub normal: [f32; 3],
    pub tangent: [f32; 4],
}

impl Vertex {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: core::mem::size_of::<Self>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3,
            1 => Float32x4,
            2 => Float32x2,
            3 => Float32x3,
            4 => Float32x4
        ],
    };
}

#[repr(C)]
#[derive(Debug, Clone)]
pub struct Light {
    pub color: Vec3,
    pub intensity: f32,
    pub transform: Transform,
}

impl Light {
    pub const SUN: Self = Self {
        color: Vec3::new(1.0, 0.96, 0.90),
        intensity: 1.1,
        transform: Transform {
            position: Vec3::ZERO,
            rotation: Quat::from_xyzw(-0.3647052, -0.2778159, -0.1150751, 0.8804762),
            scale: Vec3::ONE,
        },
    };
}

#[derive(Debug, Clone)]
pub struct Scene {
    pub label: Option<String>,
    pub models: Vec<Model>,
    pub environment: Environment,
    pub materials: Vec<Material>,
}

#[derive(Debug, Clone)]
pub struct Environment {
    pub camera: Camera,
    pub sun: Light,
}

#[derive(Debug, Clone)]
pub struct Camera {
    pub transform: Transform,
    pub aspect_ratio: f32,
    pub z_far: f32,
    pub z_near: f32,
    pub vertical_fov: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            transform: Transform {
                position: Vec3::new(0.0, 0.0, 3.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
            aspect_ratio: 960. / 640.,
            z_far: 100.,
            z_near: 0.1,
            vertical_fov: f32::to_radians(60.),
        }
    }
}

impl Camera {
    pub fn view_matrix(&self) -> Mat4 {
        glam::camera::rh::view::look_to_mat4(
            self.transform.position,
            self.transform.rotation * Vec3::NEG_Z, // Forward
            self.transform.rotation * Vec3::Y,     // Up
        )
    }

    pub fn proj_matrix(&self) -> Mat4 {
        glam::camera::rh::proj::directx::perspective(
            self.vertical_fov,
            self.aspect_ratio,
            self.z_near,
            self.z_far,
        )
    }

    pub fn view_proj_matrix(&self) -> Mat4 {
        self.proj_matrix() * self.view_matrix()
    }
}

#[derive(Debug, Clone)]
pub struct Model {
    pub label: Option<String>,
    pub meshes: Vec<Mesh>,
    pub transform: Transform,
}

#[derive(Debug, Clone)]
pub struct Mesh {
    pub label: Option<String>,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub material_id: MaterialId,
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct MaterialId(u32);

impl MaterialId {
    pub const DEFAULT: Self = Self(0);

    pub const fn from(id: usize) -> Self {
        Self(id as u32)
    }

    pub fn from_gltf(id: Option<usize>) -> Self {
        id.map_or(Self::DEFAULT, |i| Self::from(i + 1))
    }

    pub const fn get(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Transform {
    pub const IDENTITY: Self = Self {
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };

    pub fn matrix(&self) -> Mat4 {
        glam::Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }

    pub fn from_matrix(mat: Mat4) -> Self {
        let (scale, rotation, position) = mat.to_scale_rotation_translation();

        Self {
            position,
            rotation,
            scale,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Material {
    pub label: Option<String>,
    pub properties: MaterialProperties,
    pub base_color_texture: Option<Texture>,
    pub normal_texture: Option<Texture>,
    pub emissive_texture: Option<Texture>,
    pub metallic_roughness_texture: Option<Texture>,
    pub occlusion_texture: Option<Texture>,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::NoUninit)]
pub struct MaterialProperties {
    pub base_color_factor: [f32; 4],
    pub emissive_factor: [f32; 3],
    pub normal_scalar: f32,
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub occlusion_strength: f32,
    pub _pad0: f32,
}

impl Default for MaterialProperties {
    fn default() -> Self {
        Self {
            base_color_factor: [1.0; 4],
            normal_scalar: 1.0,
            emissive_factor: [0.0; 3],
            metallic_factor: 1.0,
            roughness_factor: 1.0,
            occlusion_strength: 1.0,
            _pad0: f32::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Texture {
    pub label: Option<String>,
    pub data: Option<Vec<u8>>,
    pub size: wgpu::Extent3d,
    pub format: wgpu::TextureFormat,
    pub sampler: Sampler,
}

#[derive(Debug, Default, Clone)]
pub struct Sampler {
    pub mag_filter: wgpu::FilterMode,
    pub min_filter: wgpu::FilterMode,
    pub mipmap_filter: wgpu::MipmapFilterMode,
    pub address_mode_u: wgpu::AddressMode,
    pub address_mode_v: wgpu::AddressMode,
}

impl<'a> From<gltf::texture::Sampler<'a>> for Sampler {
    fn from(value: gltf::texture::Sampler<'a>) -> Self {
        let mag_filter = value
            .mag_filter()
            .map_or(wgpu::FilterMode::Linear, |x| match x {
                gltf::texture::MagFilter::Nearest => wgpu::FilterMode::Nearest,
                gltf::texture::MagFilter::Linear => wgpu::FilterMode::Linear,
            });

        let min_filter = value
            .min_filter()
            .map_or(wgpu::FilterMode::Linear, |x| match x {
                gltf::texture::MinFilter::Nearest
                | gltf::texture::MinFilter::NearestMipmapNearest
                | gltf::texture::MinFilter::NearestMipmapLinear => wgpu::FilterMode::Nearest,
                gltf::texture::MinFilter::Linear
                | gltf::texture::MinFilter::LinearMipmapNearest
                | gltf::texture::MinFilter::LinearMipmapLinear => wgpu::FilterMode::Linear,
            });

        let mipmap_filter = value
            .min_filter()
            .and_then(|x| match x {
                gltf::texture::MinFilter::NearestMipmapNearest
                | gltf::texture::MinFilter::LinearMipmapNearest => {
                    Some(wgpu::MipmapFilterMode::Nearest)
                }
                gltf::texture::MinFilter::NearestMipmapLinear
                | gltf::texture::MinFilter::LinearMipmapLinear => {
                    Some(wgpu::MipmapFilterMode::Linear)
                }
                _ => None,
            })
            .unwrap_or(wgpu::MipmapFilterMode::Nearest);

        let address_mode_u = match value.wrap_s() {
            WrappingMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
            WrappingMode::MirroredRepeat => wgpu::AddressMode::MirrorRepeat,
            WrappingMode::Repeat => wgpu::AddressMode::Repeat,
        };

        let address_mode_v = match value.wrap_t() {
            WrappingMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
            WrappingMode::MirroredRepeat => wgpu::AddressMode::MirrorRepeat,
            WrappingMode::Repeat => wgpu::AddressMode::Repeat,
        };

        Self {
            mag_filter,
            min_filter,
            mipmap_filter,
            address_mode_u,
            address_mode_v,
        }
    }
}
