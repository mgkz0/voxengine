pub mod app;
pub mod backend;

use crate::{app::App, backend::vulkan::{VulkanBackend, vertex::{Mesh, V}}};
use vulkano::pipeline::graphics::viewport::Viewport;
use winit::event_loop::EventLoop;

pub fn build_cube() -> Mesh {
        let vertices = vec![
            // Front face (+Z)
            V::new(-0.5, -0.5, 0.5),
            V::new(0.5, -0.5, 0.5),
            V::new(0.5, 0.5, 0.5),
            V::new(-0.5, -0.5, 0.5),
            V::new(0.5, 0.5, 0.5),
            V::new(-0.5, 0.5, 0.5),
            // Back face (-Z)
            V::new(0.5, -0.5, -0.5),
            V::new(-0.5, -0.5, -0.5),
            V::new(-0.5, 0.5, -0.5),
            V::new(0.5, -0.5, -0.5),
            V::new(-0.5, 0.5, -0.5),
            V::new(0.5, 0.5, -0.5),
            // Right face (+X)
            V::new(0.5, -0.5, 0.5),
            V::new(0.5, -0.5, -0.5),
            V::new(0.5, 0.5, -0.5),
            V::new(0.5, -0.5, 0.5),
            V::new(0.5, 0.5, -0.5),
            V::new(0.5, 0.5, 0.5),
            // Left face (-X)
            V::new(-0.5, -0.5, -0.5),
            V::new(-0.5, -0.5, 0.5),
            V::new(-0.5, 0.5, 0.5),
            V::new(-0.5, -0.5, -0.5),
            V::new(-0.5, 0.5, 0.5),
            V::new(-0.5, 0.5, -0.5),
            // Top face (+Y)
            V::new(-0.5, 0.5, 0.5),
            V::new(0.5, 0.5, 0.5),
            V::new(0.5, 0.5, -0.5),
            V::new(-0.5, 0.5, 0.5),
            V::new(0.5, 0.5, -0.5),
            V::new(-0.5, 0.5, -0.5),
            // Bottom face (-Y)
            V::new(-0.5, -0.5, -0.5),
            V::new(0.5, -0.5, -0.5),
            V::new(0.5, -0.5, 0.5),
            V::new(-0.5, -0.5, -0.5),
            V::new(0.5, -0.5, 0.5),
            V::new(-0.5, -0.5, 0.5),
        ];
    Mesh::new(vertices, None)
}


pub fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new_vulkan("Engine".to_string(), 1280, 720, &event_loop);
    let cube = build_cube();
    app.objects.push(cube);
    event_loop.run_app(&mut app).unwrap();
}
