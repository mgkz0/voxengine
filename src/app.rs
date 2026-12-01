use std::sync::Arc;

use crate::backend::{GraphicsBackend, vulkan::VulkanBackend};
use crate::objects::Object;
use crate::objects::camera::Camera;
use glam::Vec3;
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
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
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
                self.backend.draw(
                    &self.objects,
                    &self.camera,
                    self.window.as_ref().unwrap().inner_size(),
                );
            }
            WindowEvent::Resized(size) => {
                self.backend.resize(size, &self.objects, &self.camera);
            }
            _ => return,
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
            camera: Camera::new(Vec3::new(0.0, 0.0, -1.0)),
        }
    }
}
