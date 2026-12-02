use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use crate::backend::{GraphicsBackend, vulkan::VulkanBackend};
use crate::objects::Object;
use crate::objects::camera::{Camera, MovementDir};
use glam::Vec3;
use winit::event::ElementState;
use winit::keyboard::KeyCode::{self, KeyQ};
use winit::keyboard::PhysicalKey;
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

pub struct App {
    pub title: String,
    pub height: u32,
    pub width: u32,
    pub window: Option<Arc<Window>>,
    pub backend: Box<dyn GraphicsBackend>,
    pub objects: Vec<Object>,
    pub camera: Camera,
    pub last_frame: Instant,
    pub pressed_keys: HashSet<KeyCode>,
    pub last_mouse_position: Option<(f32, f32)>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(
            winit::event_loop::ControlFlow::Poll
        );
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title(self.title.as_str())
                        .with_inner_size(LogicalSize::new(self.width, self.height)),
                )
                .unwrap(),
        );
        self.backend
            .init_from_runtime(&window, &self.objects, &self.camera)
            .unwrap();
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now.duration_since(self.last_frame).as_secs_f32();
                self.last_frame = now;
                self.update_camera(dt.min(0.05));
                self.backend.draw(
                    &self.objects,
                    &self.camera,
                    self.window.as_ref().unwrap().inner_size()
                );
            }
            WindowEvent::Resized(size) => {
                self.backend.resize(size, &self.objects, &self.camera);
            },
            WindowEvent::KeyboardInput { event, .. } => {
                  println!("KEY EVENT: {:?}", Instant::now());
                let PhysicalKey::Code(key) = event.physical_key else { return };
                self.keyboard_input(key, event.state);
            },
           WindowEvent::CursorMoved { position, .. } => {
            if let Some((last_x, last_y)) = self.last_mouse_position {
                let dx = position.x as f32 - last_x;
                let dy = position.y as f32 - last_y;
                self.camera.rotate(dx, dy);

                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }

            self.last_mouse_position = Some((position.x as f32, position.y as f32));
            },
            _ => return,
        };
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

impl App {
    pub fn new_vulkan(title: String, height: u32, width: u32, event_loop: &EventLoop<()>) -> Self {
        let backend = VulkanBackend::new(event_loop).unwrap();
        Self {
            title,
            height,
            width,
            window: None,
            backend: Box::new(backend),
            objects: Vec::new(),
            camera: Camera::new(Vec3::new(0.0, 0.0, -1.0), 1.0),
            last_frame: Instant::now(),
            pressed_keys: HashSet::new(),
            last_mouse_position: None,
        }
    }


    pub fn keyboard_input(&mut self, key: KeyCode, state: ElementState) {
        if state == ElementState::Pressed {
            self.pressed_keys.insert(key);
            if key == KeyCode::ControlLeft {
                self.camera.speed *= 3.0;
            }
        } else {
            self.pressed_keys.remove(&key);
            if key == KeyCode::ControlLeft {
                self.camera.speed /= 3.0;
            }
        }; 
    }

    pub fn update_camera(&mut self, dt: f32) {
    if self.pressed_keys.contains(&KeyCode::KeyW) {
        self.camera.cmove(MovementDir::Forward, dt);
    }

    if self.pressed_keys.contains(&KeyCode::KeyA) {
        self.camera.cmove(MovementDir::Left, dt);
    }

    if self.pressed_keys.contains(&KeyCode::KeyD) {
        self.camera.cmove(MovementDir::Right, dt);
    }

    if self.pressed_keys.contains(&KeyCode::KeyS) {
        self.camera.cmove(MovementDir::Backward, dt);
    }

    if self.pressed_keys.contains(&KeyCode::Space) {
        self.camera.cmove(MovementDir::Up, dt);
    }

    if self.pressed_keys.contains(&KeyCode::ShiftLeft) {
        self.camera.cmove(MovementDir::Down, dt);
    }
}
}
