use std::sync::Arc;

use vulkano::{descriptor_set::layout::{DescriptorSetLayout, DescriptorSetLayoutBinding, DescriptorSetLayoutCreateInfo, DescriptorType}, shader::ShaderStages};

use crate::backend::vulkan::VulkanBackend;

impl VulkanBackend {
    pub fn create_descriptor_set_layout(&self) -> Arc<DescriptorSetLayout> {
        let mut binding = DescriptorSetLayoutBinding::descriptor_type(DescriptorType::UniformBuffer);
        binding.stages = ShaderStages::VERTEX;

        let mut create_info = DescriptorSetLayoutCreateInfo::default();
        create_info.bindings.insert(0, binding);

        DescriptorSetLayout::new(self.device.as_ref().unwrap().clone(), create_info).unwrap()
    }
}
