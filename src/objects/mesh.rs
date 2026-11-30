use glam::Vec3;
use vulkano::{
    buffer::{BufferContents},
    pipeline::graphics::vertex_input::Vertex,
};

#[derive(BufferContents, Vertex, Clone, Copy)]
#[repr(C)]
pub struct V {
    #[format(R32G32B32_SFLOAT)]
    pos: [f32; 3],
    
    #[format(R32G32B32_SFLOAT)]
    color: [f32; 3]
}

impl V {
    pub fn new(pos: Vec3, color: Vec3) -> Self {
        Self {
            pos: pos.to_array(),
            color: color.to_array()
        }
    }
}

#[derive(Clone)]
pub struct Mesh {
    pub vertices: Vec<V>,
    pub indices: Option<Vec<u32>>,
}

impl Mesh {
    pub fn new(vertices: Vec<V>, indices: Option<Vec<u32>>) -> Self {
        Self { vertices, indices }
    }
}


