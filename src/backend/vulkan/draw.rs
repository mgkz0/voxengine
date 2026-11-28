use crate::backend::vulkan::{VulkanBackend, vertex::Mesh};

impl VulkanBackend {
    pub fn draw(&mut self, mesh: Mesh) {
        let mut window_resized = false;
        let mut recreate_swapchain = false;
    }
}
