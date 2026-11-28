use crate::backend::vulkan::{VulkanBackend, vertex::V};
use std::sync::Arc;
use vulkano::{
    buffer::{Buffer, BufferContents, BufferCreateInfo, BufferUsage, Subbuffer},
    command_buffer::{
        AutoCommandBufferBuilder, CommandBufferUsage, PrimaryAutoCommandBuffer,
        RenderPassBeginInfo, SubpassBeginInfo, SubpassContents,
        allocator::StandardCommandBufferAllocator,
    },
    memory::allocator::{AllocationCreateInfo, MemoryTypeFilter, StandardMemoryAllocator},
};

impl VulkanBackend {
    pub fn init_allocator(&mut self) {
        let device = self.device.as_ref().expect("No device");
        self.mem_allocator = Some(Arc::new(StandardMemoryAllocator::new_default(
            device.clone(),
        )));
    }

    pub fn get_gpu_buffer<T>(&self, data: Vec<T>, usage: BufferUsage) -> Subbuffer<[T]>
    where
        T: BufferContents,
    {
        let allocator = self.mem_allocator.as_ref().expect("No allocator");
        let create_info = BufferCreateInfo {
            usage,
            ..Default::default()
        };
        let alloc_info = AllocationCreateInfo {
            memory_type_filter: MemoryTypeFilter::PREFER_DEVICE
                | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
            ..Default::default()
        };
        Buffer::from_iter(allocator.clone(), create_info, alloc_info, data).unwrap()
    }

    pub fn init_command_buffer_allocator(&mut self) {
        self.cbuffer_allocator = Some(Arc::new(StandardCommandBufferAllocator::new(
            self.device.as_ref().unwrap().clone(),
            Default::default(),
        )));
    }

    pub fn get_command_buffer_builder(
        &self,
        usage: CommandBufferUsage,
    ) -> AutoCommandBufferBuilder<PrimaryAutoCommandBuffer> {
        AutoCommandBufferBuilder::primary(
            self.cbuffer_allocator.as_ref().unwrap().clone(),
            self.queue.as_ref().unwrap().queue_family_index(),
            usage,
        )
        .unwrap()
    }

    pub fn get_command_buffers(
        &mut self,
        vertex_buffer: Subbuffer<[V]>,
    ) -> Vec<Arc<PrimaryAutoCommandBuffer>> {
        unsafe {
            self.framebuffers
                .iter()
                .map(|framebuffer| {
                    let mut builder =
                        self.get_command_buffer_builder(CommandBufferUsage::MultipleSubmit);
                    builder
                        .begin_render_pass(
                            RenderPassBeginInfo {
                                clear_values: vec![Some([0.0, 0.0, 1.0, 1.0].into())],
                                ..RenderPassBeginInfo::framebuffer(framebuffer.clone())
                            },
                            SubpassBeginInfo {
                                contents: SubpassContents::Inline,
                                ..Default::default()
                            },
                        )
                        .unwrap()
                        .bind_pipeline_graphics(self.graphics_pipeline.as_ref().unwrap().clone())
                        .unwrap()
                        .bind_vertex_buffers(0, vertex_buffer.clone())
                        .unwrap()
                        .draw(vertex_buffer.len() as u32, 1, 0, 0)
                        .unwrap()
                        .end_render_pass(Default::default())
                        .unwrap();

                    builder.build().unwrap()
                })
                .collect()
        }
    }
}
