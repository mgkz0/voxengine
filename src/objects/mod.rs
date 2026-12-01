use crate::objects::{mesh::Mesh, transform::Transform};

pub mod camera;
pub mod mesh;
pub mod transform;
pub mod ubo;

pub struct Object {
    pub mesh: Mesh,
    pub transform: Transform,
}

impl Object {
    pub fn new(mesh: Mesh, transform: Transform) -> Self {
        Self { mesh, transform }
    }
}
