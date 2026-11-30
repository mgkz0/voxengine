pub mod app;
pub mod backend;
pub mod objects;

use crate::{
    app::App,
    objects::mesh::{Mesh, V}
};
use glam::Vec3;
use winit::event_loop::EventLoop;

pub fn build_cube() -> Mesh {
    let vertices = vec![
        // Front (+Z)
        V::new(Vec3::new(-0.5, -0.5,  0.5), Vec3::new(1.0, 0.0, 0.0)),
        V::new(Vec3::new( 0.5, -0.5,  0.5), Vec3::new(0.0, 1.0, 0.0)),
        V::new(Vec3::new( 0.5,  0.5,  0.5), Vec3::new(0.0, 0.0, 1.0)),
        V::new(Vec3::new(-0.5,  0.5,  0.5), Vec3::new(1.0, 1.0, 0.0)),

        // Back (-Z)
        V::new(Vec3::new(-0.5, -0.5, -0.5), Vec3::new(1.0, 0.0, 1.0)),
        V::new(Vec3::new( 0.5, -0.5, -0.5), Vec3::new(0.0, 1.0, 1.0)),
        V::new(Vec3::new( 0.5,  0.5, -0.5), Vec3::new(1.0, 1.0, 1.0)),
        V::new(Vec3::new(-0.5,  0.5, -0.5), Vec3::new(0.0, 0.0, 0.0)),
    ];

    let indices = vec![
        // Front (+Z)
        0, 1, 2,
        2, 3, 0,

        // Back (-Z)
        5, 4, 7,
        7, 6, 5,

        // Right (+X)
        1, 5, 6,
        6, 2, 1,

        // Left (-X)
        4, 0, 3,
        3, 7, 4,

        // Top (+Y)
        3, 2, 6,
        6, 7, 3,

        // Bottom (-Y)
        4, 5, 1,
        1, 0, 4,
    ];

    Mesh::new(vertices, Some(indices))
}

pub fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new_vulkan("Engine".to_string(), 1280, 720, &event_loop);
    let cube = build_cube();
    app.objects.push(cube);
    event_loop.run_app(&mut app).unwrap();
}
