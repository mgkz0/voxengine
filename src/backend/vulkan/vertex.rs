use crate::backend::vulkan::VulkanBackend;
use vulkano::{
    buffer::{BufferContents, BufferUsage, Subbuffer},
    pipeline::graphics::vertex_input::Vertex,
};

#[derive(BufferContents, Vertex, Clone, Copy)]
#[repr(C)]
pub struct V {
    #[format(R32G32B32_SFLOAT)]
    position: [f32; 3],
}

impl V {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            position: [x, y, z],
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

impl VulkanBackend {
    pub fn get_mesh_buffers(&self, mesh: Mesh) -> (Subbuffer<[V]>, Option<Subbuffer<[u32]>>) {
        let vertex_buffer = self.get_gpu_buffer(mesh.vertices, BufferUsage::VERTEX_BUFFER);
        let index_buffer = match mesh.indices {
            Some(indices) => Some(self.get_gpu_buffer(indices, BufferUsage::INDEX_BUFFER)),
            None => None,
        };

        (vertex_buffer, index_buffer)
    }
}
