mod engine;
mod loader;
mod mikktspace;
mod model;

use std::num::NonZeroU32;
use std::sync::Arc;

use glam::Quat;
use loader::load_gltf;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::engine::Engine;
use crate::model::{Camera, Scene};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Failed to create surface: {0}")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),

    #[error("Failed to request adapter: {0}")]
    RequestAdapter(#[from] wgpu::RequestAdapterError),

    #[error("Failed to request device: {0}")]
    RequestDevice(#[from] wgpu::RequestDeviceError),

    #[error("Error loading GLTF file: {0}")]
    GltfLoader(#[from] gltf::Error),

    #[error("IO Error: {0}")]
    FileIo(#[from] std::io::Error),

    #[error("Dimension Error: Window size cannot be zero")]
    ZeroSizedWindow,

    #[error("Unimplemented feature: {0}")]
    Unimplemented(&'static str),

    #[error("No scenes to render")]
    NoScenes,
}

type Result<T> = core::result::Result<T, Error>;

struct State {
    window: Arc<Window>,
    engine: Engine,
    camera: CameraController,
    scene: Scene,
    last_frame: std::time::Instant,
}

#[derive(Default)]
pub struct Application {
    state: Option<State>,
    cursor_grabbed: bool,
}

impl ApplicationHandler for Application {
    #[expect(
        clippy::expect_used,
        reason = "can't gracefully handle errors here, just crash"
    )]
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let width = unsafe { NonZeroU32::new_unchecked(960) };
        let height = unsafe { NonZeroU32::new_unchecked(640) };

        let window = {
            let window_attr = Window::default_attributes()
                .with_title("Hadal")
                .with_inner_size(LogicalSize::new(width.get(), height.get()));

            Arc::new(
                event_loop
                    .create_window(window_attr)
                    .expect("failed to initialize window"),
            )
        };

        log::info!("Window successfully created");

        let model_path = std::env::args()
            .collect::<Vec<_>>()
            .get(1)
            .cloned()
            .expect("Model path must exist");

        let scene = load_gltf(model_path)
            .expect("File must exist, follow GLTF spec and have atleast 1 scene");

        let engine = Engine::new(window.clone(), &scene, width, height)
            .expect("failed to initialize engine");

        let camera = CameraController::new(&scene.environment.camera);

        log::info!("Engine successfully initialized");

        self.state = Some(State {
            window,
            engine,
            camera,
            scene,
            last_frame: std::time::Instant::now(),
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(ref mut state) = self.state else {
            log::warn!("window event before window initialized");
            return;
        };

        match event {
            WindowEvent::RedrawRequested => {
                let delta = state.last_frame.elapsed();
                state.last_frame = std::time::Instant::now();

                state.update(delta);
                state.engine.synchronize(&state.scene);
                state.engine.render_frame();

                state.window.request_redraw();
            }

            WindowEvent::KeyboardInput { event, .. } => {
                if state.handle_key_should_quit(&event) {
                    event_loop.exit();
                    log::info!("Exiting application... goodbye!");
                }
            }

            WindowEvent::Resized(new_size) => {
                let Some(width) = NonZeroU32::new(new_size.width) else {
                    log::warn!("Cannot set window to zero width!");
                    return;
                };

                let Some(height) = NonZeroU32::new(new_size.height) else {
                    log::warn!("Cannot set window to zero width!");
                    return;
                };

                state.resize_surface(width, height);
            }

            WindowEvent::MouseInput {
                state: button_state,
                button,
                ..
            } if button_state.is_pressed() => {
                if button == MouseButton::Right {
                    self.cursor_grabbed = !self.cursor_grabbed;

                    let _ = state.window.set_cursor_grab(if self.cursor_grabbed {
                        winit::window::CursorGrabMode::Locked
                    } else {
                        winit::window::CursorGrabMode::None
                    });

                    state.window.set_cursor_visible(!self.cursor_grabbed);
                }
            }

            x => log::debug!("ignoring event: {x:?}"),
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if !self.cursor_grabbed {
            return;
        }

        let Some(ref mut state) = self.state else {
            log::warn!("device event before window initialized");
            return;
        };

        if let DeviceEvent::MouseMotion { delta } = event {
            state.handle_mouse_event(delta.0 as f32, delta.1 as f32);
        }
    }
}

impl State {
    /// Handles keyboard input and returns whether application should quit
    fn handle_key_should_quit(&mut self, event: &winit::event::KeyEvent) -> bool {
        let KeyEvent {
            physical_key: PhysicalKey::Code(key),
            state,
            ..
        } = event
        else {
            log::warn!("Ignoring unidentified key");
            return false;
        };

        let pressed = state.is_pressed();
        self.camera.process_key(*key, pressed);
        *key == KeyCode::Escape && pressed
    }

    fn handle_mouse_event(&mut self, dx: f32, dy: f32) {
        self.camera.process_mouse(dx, dy);
    }

    fn resize_surface(&mut self, width: NonZeroU32, height: NonZeroU32) {
        let camera = &mut self.scene.environment.camera;
        camera.aspect_ratio = width.get() as f32 / height.get() as f32;
        self.engine.resize_surface(width, height);
    }

    fn update(&mut self, dt: std::time::Duration) {
        let delta = dt.as_secs_f32();
        let model = &mut self.scene.models[0].transform;

        model.rotation *= Quat::from_rotation_z(f32::to_radians(20.) * delta).normalize();
        self.camera.update(&mut self.scene.environment.camera, dt);
    }
}

struct CameraController {
    sensitivity: f32,
    speed: f32,
    directions: Directions,

    yaw: f32,
    pitch: f32,
}

impl CameraController {
    const MAX_PITCH_ANGLE: f32 = f32::to_radians(89.);

    pub fn new(camera: &Camera) -> Self {
        let (yaw, pitch, _roll) = camera.transform.rotation.to_euler(glam::EulerRot::YXZ);

        Self {
            sensitivity: 0.005,
            speed: 3.0,
            directions: Directions::empty(),
            yaw,
            pitch,
        }
    }

    pub fn process_key(&mut self, key: KeyCode, pressed: bool) {
        match key {
            KeyCode::KeyW => self.directions.set(Directions::FORWARD, pressed),
            KeyCode::KeyA => self.directions.set(Directions::LEFT, pressed),
            KeyCode::KeyS => self.directions.set(Directions::BACKWARD, pressed),
            KeyCode::KeyD => self.directions.set(Directions::RIGHT, pressed),
            KeyCode::Space => self.directions.set(Directions::UP, pressed),
            KeyCode::ControlLeft => self.directions.set(Directions::DOWN, pressed),
            _ => (),
        }
    }

    pub fn process_mouse(&mut self, dx: f32, dy: f32) {
        self.yaw = dx.mul_add(-self.sensitivity, self.yaw);
        let pitch = dy.mul_add(-self.sensitivity, self.pitch);

        self.pitch = pitch.clamp(-Self::MAX_PITCH_ANGLE, Self::MAX_PITCH_ANGLE);
    }

    pub fn update(&self, camera: &mut Camera, dt: std::time::Duration) {
        let dt = dt.as_secs_f32();

        let rotation = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch);
        let mut direction_vector = rotation * self.directions.as_vec3();

        // Updating these separately so that going up or down is independent of the looking direction
        direction_vector.y += i32::from(self.directions.contains(Directions::UP)) as f32;
        direction_vector.y -= i32::from(self.directions.contains(Directions::DOWN)) as f32;

        camera.transform.position += self.speed * direction_vector * dt;
        camera.transform.rotation = rotation;
    }
}

bitflags::bitflags! {
    pub struct Directions : u8 {
        const FORWARD = 1 << 0;
        const BACKWARD = 1 << 1;
        const LEFT = 1 << 2;
        const RIGHT = 1 << 3;
        const UP = 1 << 4;
        const DOWN = 1 << 5;
    }

}

impl Directions {
    #[must_use]
    pub fn as_vec3(&self) -> glam::Vec3 {
        let mut vec = glam::Vec3::ZERO;

        vec.z -= i32::from(self.contains(Self::FORWARD)) as f32;
        vec.z += i32::from(self.contains(Self::BACKWARD)) as f32;

        vec.x += i32::from(self.contains(Self::RIGHT)) as f32;
        vec.x -= i32::from(self.contains(Self::LEFT)) as f32;

        vec.normalize_or_zero()
    }
}
