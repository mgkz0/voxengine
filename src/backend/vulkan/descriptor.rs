use std::sync::Arc;

use vulkano::{
    descriptor_set::layout::{
        DescriptorSetLayout, DescriptorSetLayoutBinding, DescriptorSetLayoutCreateInfo,
        DescriptorType,
    },
    pipeline::{PipelineLayout, layout::PipelineLayoutCreateInfo},
    shader::ShaderStages,
};

use crate::backend::vulkan::VulkanBackend;

impl VulkanBackend {
    pub fn create_descriptor_set_layout(&self) -> Arc<DescriptorSetLayout> {
        let mut binding =
            DescriptorSetLayoutBinding::descriptor_type(DescriptorType::UniformBuffer);
        binding.stages = ShaderStages::VERTEX;

        let mut create_info = DescriptorSetLayoutCreateInfo::default();
        create_info.bindings.insert(0, binding);

        DescriptorSetLayout::new(self.device.as_ref().unwrap().clone(), create_info).unwrap()
    }

    pub fn create_pipeline_layout(
        &self,
        ds_layouts: Vec<Arc<DescriptorSetLayout>>,
    ) -> Arc<PipelineLayout> {
        let create_info = PipelineLayoutCreateInfo {
            set_layouts: ds_layouts,
            ..Default::default()
        };
        PipelineLayout::new(self.device.as_ref().unwrap().clone(), create_info).unwrap()
    }
}
