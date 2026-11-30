use crate::backend::vulkan::VulkanBackend;
use crate::objects::mesh::Mesh;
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
    pub fn create_allocator(&mut self) -> Arc<StandardMemoryAllocator> {
        let device = self.device.as_ref().expect("No device");
        Arc::new(StandardMemoryAllocator::new_default(device.clone()))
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

    pub fn create_command_buffer_allocator(&mut self) -> Arc<StandardCommandBufferAllocator> {
        Arc::new(StandardCommandBufferAllocator::new(
            self.device.as_ref().unwrap().clone(),
            Default::default(),
        ))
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

    pub fn get_command_buffers(&mut self, meshes: &[Mesh]) -> Vec<Arc<PrimaryAutoCommandBuffer>> {
        let mut command_buffers: Vec<Arc<PrimaryAutoCommandBuffer>> = Vec::new();

        unsafe {
            for fb in self.renderer.as_ref().unwrap().framebuffers.iter() {
                let mut builder =
                    self.get_command_buffer_builder(CommandBufferUsage::MultipleSubmit);

                builder
                    .begin_render_pass(
                        RenderPassBeginInfo {
                            clear_values: vec![Some([0.0, 0.0, 1.0, 1.0].into()), Some(1.0.into())],
                            ..RenderPassBeginInfo::framebuffer(fb.clone())
                        },
                        SubpassBeginInfo {
                            contents: SubpassContents::Inline,
                            ..Default::default()
                        },
                    )
                    .unwrap()
                    .bind_pipeline_graphics(self.renderer.as_ref().unwrap().pipeline.clone())
                    .unwrap();

                for mesh in meshes {
                    let (vertices, indices) = self.get_mesh_buffers(mesh.clone());

                    builder.bind_vertex_buffers(0, vertices.clone()).unwrap();
                    if let Some(indices) = indices {
                        builder.bind_index_buffer(indices.clone()).unwrap();
                        builder
                            .draw_indexed(indices.len() as u32, 1, 0, 0, 0)
                            .unwrap();
                    } else {
                        builder.draw(vertices.len() as u32, 1, 0, 0).unwrap();
                    };
                }

                builder.end_render_pass(Default::default()).unwrap();
                command_buffers.push(builder.build().unwrap());
            }
        }
        command_buffers
    }
}
