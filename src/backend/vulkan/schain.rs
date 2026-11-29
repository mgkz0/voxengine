use std::sync::Arc;

use crate::backend::vulkan::VulkanBackend;
use vulkano::image::{Image, ImageUsage};
use vulkano::swapchain::{Swapchain, SwapchainCreateInfo};
use winit::dpi::PhysicalSize;

impl VulkanBackend {
    fn create_swapchain(&mut self, size: PhysicalSize<u32>) -> (Arc<Swapchain>, Vec<Arc<Image>>) {
        let device = self.device.as_ref().expect("No device");
        let surface = self.surface.as_ref().expect("No surface");
        let phys_device = device.physical_device();

        let caps = phys_device
            .surface_capabilities(surface, Default::default())
            .unwrap();
        let composite_alpha = caps.supported_composite_alpha.into_iter().next().unwrap();
        let image_format = phys_device
            .surface_formats(surface, Default::default())
            .unwrap()[0]
            .0;

        Swapchain::new(
            device.clone(),
            surface.clone(),
            SwapchainCreateInfo {
                min_image_count: caps.min_image_count + 1,
                image_format,
                image_extent: size.into(),
                image_usage: ImageUsage::COLOR_ATTACHMENT,
                composite_alpha,
                ..Default::default()
            },
        )
        .unwrap()
    }

    pub fn set_swapchain(&mut self, size: PhysicalSize<u32>) {
        let (swapchain, images) = self.create_swapchain(size);
        self.swapchain = Some(swapchain);
        self.images = images;
    }
}
