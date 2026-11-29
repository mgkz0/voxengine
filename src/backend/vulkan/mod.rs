pub mod allocator;
pub mod device;
pub mod framebuffer;
pub mod instance;
pub mod pipeline;
pub mod schain;
pub mod shaders;
pub mod surface;
pub mod vertex;

use crate::backend::vulkan::vertex::Mesh;
use crate::backend::{GraphicsBackend, GraphicsError};
use std::sync::Arc;
use vulkano::command_buffer::PrimaryAutoCommandBuffer;
use vulkano::command_buffer::allocator::StandardCommandBufferAllocator;
use vulkano::memory::allocator::StandardMemoryAllocator;
use vulkano::pipeline::GraphicsPipeline;
use vulkano::pipeline::graphics::viewport::Viewport;
use vulkano::swapchain::{SwapchainCreateInfo, SwapchainPresentInfo};
use vulkano::sync::GpuFuture;
use vulkano::sync::future::FenceSignalFuture;
use vulkano::{Validated, VulkanError, swapchain, sync};
use vulkano::{
    device::{Device, Queue},
    image::Image,
    instance::Instance,
    render_pass::{Framebuffer, RenderPass},
    swapchain::{Surface, Swapchain},
};
use winit::dpi::PhysicalSize;
use winit::event_loop::EventLoop;
use winit::window::Window;

type FrameFence = FenceSignalFuture<Box<dyn GpuFuture>>;

pub struct VulkanBackend {
    // TODO try to rewrite it (maybe add something like builder) - to use without Optional fields
    instance: Arc<Instance>,
    device: Option<Arc<Device>>,
    surface: Option<Arc<Surface>>,
    queue: Option<Arc<Queue>>,
    swapchain: Option<Arc<Swapchain>>,
    images: Vec<Arc<Image>>,
    render_pass: Option<Arc<RenderPass>>,
    framebuffers: Vec<Arc<Framebuffer>>,
    mem_allocator: Option<Arc<StandardMemoryAllocator>>,
    cbuffer_allocator: Option<Arc<StandardCommandBufferAllocator>>,
    pipeline: Option<Arc<GraphicsPipeline>>,
    viewport: Viewport,
    command_buffers: Vec<Arc<PrimaryAutoCommandBuffer>>,
    fences: Vec<Option<Arc<FrameFence>>>,
    prev_fence_idx: usize,
}

impl GraphicsBackend for VulkanBackend {
    fn init_from_runtime(&mut self, window: &Arc<Window>) -> Result<(), GraphicsError> {
        //TODO add error handling for potential panics
        self.init_surface(window)?;
        self.init_device_with_queue()?;
        self.set_swapchain(window);
        self.init_render_pass();
        self.init_framebuffers();
        self.init_allocator();
        self.init_command_buffer_allocator();
        self.pipeline = Some(self.get_pipeline());
        self.fences = vec![None; self.images.len()];
        self.prev_fence_idx = 0;
        Ok(())
    }

    fn resize(&mut self, size: PhysicalSize<u32>, meshes: &[Mesh]) {
        self.viewport.extent = size.into();
        self.pipeline = Some(self.get_pipeline());
        self.command_buffers = self.get_command_buffers(meshes)
    }

    fn draw(&mut self, meshes: &[Mesh], window: &Arc<Window>) {
        if self.command_buffers.is_empty() {
            self.command_buffers = self.get_command_buffers(meshes);
        }
        let (image_idx, suboptimal, acquire_future) =
            match swapchain::acquire_next_image(self.swapchain.as_ref().unwrap().clone(), None)
                .map_err(Validated::unwrap)
            {
                Ok(r) => r,
                Err(VulkanError::OutOfDate) => {
                    self.set_swapchain(window);
                    return;
                }
                Err(e) => panic!("failed to acquire next image: {e}"),
            };
        if suboptimal {
            self.set_swapchain(window);
        }

        if let Some(image_fence) = &self.fences[image_idx as usize] {
            image_fence.wait(None).unwrap();
        }

        let previous_future = match self.fences[self.prev_fence_idx].clone() {
            // Create a NowFuture
            None => {
                let mut now = sync::now(self.device.as_ref().unwrap().clone());
                now.cleanup_finished();

                now.boxed()
            }
            // Use the existing FenceSignalFuture
            Some(fence) => fence.boxed(),
        };

        let queue = self.queue.as_ref().unwrap();
        let future = previous_future
            .join(acquire_future)
            .then_execute(
                queue.clone(),
                self.command_buffers[image_idx as usize].clone(),
            )
            .unwrap()
            .then_swapchain_present(
                queue.clone(),
                SwapchainPresentInfo::swapchain_image_index(
                    self.swapchain.as_ref().unwrap().clone(),
                    image_idx,
                ),
            )
            .boxed()
            .then_signal_fence_and_flush();

        self.fences[image_idx as usize] = match future.map_err(Validated::unwrap) {
            Ok(value) => Some(Arc::new(value)),
            Err(VulkanError::OutOfDate) => {
                self.set_swapchain(window);
                return;
            }
            Err(e) => {
                println!("failed to flush future: {e}");
                None
            }
        };
    }
}

impl VulkanBackend {
    pub fn new(event_loop: &EventLoop<()>, height: f32, width: f32) -> Result<Self, GraphicsError> {
        let instance = Self::init_instance(event_loop)?;
        let viewport = Viewport {
            offset: [0.0, 0.0],
            extent: [width, height],
            depth_range: 0.0..=1.0,
        };
        Ok(Self {
            instance: instance,
            device: None,
            surface: None,
            queue: None,
            swapchain: None,
            images: Vec::new(),
            render_pass: None,
            framebuffers: Vec::new(),
            mem_allocator: None,
            cbuffer_allocator: None,
            pipeline: None,
            viewport,
            command_buffers: Vec::new(),
            fences: Vec::new(),
            prev_fence_idx: 0,
        })
    }
}
