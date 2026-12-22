//! Minimal Vulkan render pass, graphics pipeline, and framebuffers for triangle presentation.

use std::ffi::CString;

use ash::vk;
use pyron_core::{PyronError, PyronResult};

use crate::device::VulkanDevice;
use crate::swapchain::VulkanSwapchain;

/// Owns the render pass, pipeline layout, and graphics pipeline for the triangle shader pair.
pub struct TrianglePipeline {
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
}

impl TrianglePipeline {
    pub fn new(
        device: &VulkanDevice,
        swapchain_format: vk::Format,
        vert_spirv: &[u8],
        frag_spirv: &[u8],
    ) -> PyronResult<Self> {
        let dev = device.handle();

        let color_attachment = vk::AttachmentDescription::default()
            .format(swapchain_format)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::PRESENT_SRC_KHR);

        let color_ref = [vk::AttachmentReference::default()
            .attachment(0)
            .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];

        let subpass = [vk::SubpassDescription::default()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .color_attachments(&color_ref)];

        let dependency = [vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)];

        let rp_info = vk::RenderPassCreateInfo::default()
            .attachments(std::slice::from_ref(&color_attachment))
            .subpasses(&subpass)
            .dependencies(&dependency);

        let render_pass = unsafe { dev.create_render_pass(&rp_info, None) }
            .map_err(|e| PyronError::Internal(format!("failed to create render pass: {e}")))?;

        let vert_module = device.create_shader_module(vert_spirv)?;
        let frag_module = match device.create_shader_module(frag_spirv) {
            Ok(m) => m,
            Err(e) => {
                device.destroy_shader_module(vert_module);
                unsafe { dev.destroy_render_pass(render_pass, None) };
                return Err(e);
            }
        };

        let entry = CString::new("main").unwrap();
        let stages = [
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::VERTEX)
                .module(vert_module)
                .name(&entry),
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::FRAGMENT)
                .module(frag_module)
                .name(&entry),
        ];

        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let dynamic_state =
            vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);

        let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
            .polygon_mode(vk::PolygonMode::FILL)
            .line_width(1.0)
            .cull_mode(vk::CullModeFlags::NONE)
            .front_face(vk::FrontFace::CLOCKWISE);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let blend_attachment = [vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)];
        let color_blend =
            vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend_attachment);

        let layout_info = vk::PipelineLayoutCreateInfo::default();
        let layout = unsafe { dev.create_pipeline_layout(&layout_info, None) }
            .map_err(|e| PyronError::Internal(format!("failed to create pipeline layout: {e}")))?;

        let pipe_info = [vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertex_input)
            .input_assembly_state(&input_assembly)
            .viewport_state(&viewport_state)
            .rasterization_state(&rasterizer)
            .multisample_state(&multisample)
            .color_blend_state(&color_blend)
            .dynamic_state(&dynamic_state)
            .layout(layout)
            .render_pass(render_pass)
            .subpass(0)];

        let pipeline =
            unsafe { dev.create_graphics_pipelines(vk::PipelineCache::null(), &pipe_info, None) }
                .map_err(|(_, e)| {
                PyronError::Internal(format!("failed to create graphics pipeline: {e}"))
            })?[0];

        // Shader modules are only needed during pipeline compilation.
        device.destroy_shader_module(vert_module);
        device.destroy_shader_module(frag_module);

        Ok(Self {
            render_pass,
            layout,
            pipeline,
        })
    }

    pub fn render_pass(&self) -> vk::RenderPass {
        self.render_pass
    }

    pub fn pipeline(&self) -> vk::Pipeline {
        self.pipeline
    }

    pub fn layout(&self) -> vk::PipelineLayout {
        self.layout
    }

    pub fn create_framebuffers(
        &self,
        device: &VulkanDevice,
        swapchain: &VulkanSwapchain,
    ) -> PyronResult<Vec<vk::Framebuffer>> {
        let extent = swapchain.extent();
        let mut fbs = Vec::with_capacity(swapchain.image_views().len());
        for &view in swapchain.image_views() {
            let attachments = [view];
            let fb_info = vk::FramebufferCreateInfo::default()
                .render_pass(self.render_pass)
                .attachments(&attachments)
                .width(extent.width)
                .height(extent.height)
                .layers(1);
            let fb = unsafe { device.handle().create_framebuffer(&fb_info, None) }
                .map_err(|e| PyronError::Internal(format!("failed to create framebuffer: {e}")))?;
            fbs.push(fb);
        }
        Ok(fbs)
    }

    pub fn destroy(&self, device: &VulkanDevice) {
        unsafe {
            device.handle().destroy_pipeline(self.pipeline, None);
            device.handle().destroy_pipeline_layout(self.layout, None);
            device.handle().destroy_render_pass(self.render_pass, None);
        }
    }
}
