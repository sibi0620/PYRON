//! Textured instanced 2D sprite renderer backed by Vulkan `GpuTexture`.

use std::collections::HashMap;
use std::ffi::CString;

use ash::vk;
use pyron_core::{PyronError, PyronResult};

use crate::buffer::{BufferUsage, GpuBuffer};
use crate::device::VulkanDevice;
use crate::instance::VulkanInstance;
use crate::memory::MemoryTracker;
use crate::text_pipeline::GlyphInstance;
use crate::texture::GpuTexture;

pub const MAX_SPRITES_PER_FRAME: usize = 4096;

struct SpriteEntry {
    texture: GpuTexture,
    desc_set: vk::DescriptorSet,
}

/// Manages loaded 2D GPU textures and renders textured quads with alpha blending and tint.
pub struct SpritePipeline {
    desc_layout: vk::DescriptorSetLayout,
    desc_pool: vk::DescriptorPool,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
    textures: HashMap<u32, SpriteEntry>,
    next_id: u32,
    buffers: Vec<GpuBuffer>,
}

impl SpritePipeline {
    pub fn new(
        device: &VulkanDevice,
        render_pass: vk::RenderPass,
        vert_spirv: &[u8],
        frag_spirv: &[u8],
        frames_in_flight: usize,
        tracker: &MemoryTracker,
    ) -> PyronResult<Self> {
        let dev = device.handle();

        let bindings = [vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT)];
        let dsl_info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
        let desc_layout = unsafe { dev.create_descriptor_set_layout(&dsl_info, None) }
            .map_err(|e| PyronError::Internal(format!("sprite dsl failed: {e}")))?;

        let pool_sizes = [vk::DescriptorPoolSize {
            ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
            descriptor_count: 128,
        }];
        let pool_info = vk::DescriptorPoolCreateInfo::default()
            .pool_sizes(&pool_sizes)
            .max_sets(128)
            .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET);
        let desc_pool = unsafe { dev.create_descriptor_pool(&pool_info, None) }
            .map_err(|e| PyronError::Internal(format!("sprite desc pool failed: {e}")))?;

        let vert_module = device.create_shader_module(vert_spirv)?;
        let frag_module = match device.create_shader_module(frag_spirv) {
            Ok(m) => m,
            Err(e) => {
                device.destroy_shader_module(vert_module);
                unsafe {
                    dev.destroy_descriptor_pool(desc_pool, None);
                    dev.destroy_descriptor_set_layout(desc_layout, None);
                }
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

        let binding_desc = [vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride(std::mem::size_of::<GlyphInstance>() as u32)
            .input_rate(vk::VertexInputRate::INSTANCE)];
        let attr_desc = [
            vk::VertexInputAttributeDescription::default()
                .binding(0)
                .location(0)
                .format(vk::Format::R32G32B32A32_SFLOAT)
                .offset(0),
            vk::VertexInputAttributeDescription::default()
                .binding(0)
                .location(1)
                .format(vk::Format::R32G32B32A32_SFLOAT)
                .offset(16),
            vk::VertexInputAttributeDescription::default()
                .binding(0)
                .location(2)
                .format(vk::Format::R32G32B32A32_SFLOAT)
                .offset(32),
        ];
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(&binding_desc)
            .vertex_attribute_descriptions(&attr_desc);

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
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ZERO)
            .alpha_blend_op(vk::BlendOp::ADD)
            .color_write_mask(vk::ColorComponentFlags::RGBA)];
        let color_blend =
            vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend_attachment);

        let push_ranges = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX)
            .offset(0)
            .size(std::mem::size_of::<[f32; 2]>() as u32)];
        let set_layouts = [desc_layout];
        let layout_info = vk::PipelineLayoutCreateInfo::default()
            .set_layouts(&set_layouts)
            .push_constant_ranges(&push_ranges);
        let layout = unsafe { dev.create_pipeline_layout(&layout_info, None) }
            .map_err(|e| PyronError::Internal(format!("sprite layout failed: {e}")))?;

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
                .map_err(|(_, e)| PyronError::Internal(format!("sprite pipeline failed: {e}")))?[0];

        device.destroy_shader_module(vert_module);
        device.destroy_shader_module(frag_module);

        let buf_bytes = (MAX_SPRITES_PER_FRAME * std::mem::size_of::<GlyphInstance>()) as u64;
        let mut buffers = Vec::with_capacity(frames_in_flight);
        for _ in 0..frames_in_flight {
            buffers.push(GpuBuffer::new_host_visible_mapped(
                device,
                buf_bytes,
                BufferUsage::Vertex,
                tracker,
            )?);
        }

        Ok(Self {
            desc_layout,
            desc_pool,
            layout,
            pipeline,
            textures: HashMap::new(),
            next_id: 1,
            buffers,
        })
    }

    /// Uploads an RGBA8 image and returns its texture handle ID.
    pub fn load_rgba8(
        &mut self,
        instance: &VulkanInstance,
        device: &VulkanDevice,
        width: u32,
        height: u32,
        rgba8: &[u8],
        tracker: &MemoryTracker,
    ) -> PyronResult<u32> {
        let dev = device.handle();
        let texture = GpuTexture::from_rgba8(instance, device, width, height, rgba8, tracker)?;
        let set_layouts = [self.desc_layout];
        let alloc_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.desc_pool)
            .set_layouts(&set_layouts);
        let desc_set = unsafe { dev.allocate_descriptor_sets(&alloc_info) }
            .map_err(|e| PyronError::Internal(format!("sprite desc alloc failed: {e}")))?[0];
        let img_info = [vk::DescriptorImageInfo::default()
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
            .image_view(texture.view())
            .sampler(texture.sampler())];
        let write = [vk::WriteDescriptorSet::default()
            .dst_set(desc_set)
            .dst_binding(0)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(&img_info)];
        unsafe { dev.update_descriptor_sets(&write, &[]) };

        let id = self.next_id;
        self.next_id += 1;
        self.textures.insert(id, SpriteEntry { texture, desc_set });
        Ok(id)
    }

    /// Uploads sprite instances and records draw commands grouped per sprite.
    pub fn upload_and_draw(
        &self,
        device: &VulkanDevice,
        cmd: vk::CommandBuffer,
        extent: vk::Extent2D,
        frame: usize,
        draws: &[(u32, GlyphInstance)],
    ) -> PyronResult<()> {
        let count = draws.len().min(MAX_SPRITES_PER_FRAME);
        if count == 0 {
            return Ok(());
        }
        let instances: Vec<GlyphInstance> = draws[..count].iter().map(|(_, g)| *g).collect();
        let bytes = unsafe {
            std::slice::from_raw_parts(
                instances.as_ptr().cast::<u8>(),
                count * std::mem::size_of::<GlyphInstance>(),
            )
        };
        self.buffers[frame].upload_bytes(device, bytes)?;

        let dev = device.handle();
        let screen_size = [extent.width as f32, extent.height as f32];
        let push_bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(
                screen_size.as_ptr().cast::<u8>(),
                std::mem::size_of_val(&screen_size),
            )
        };

        unsafe {
            dev.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, self.pipeline);
            dev.cmd_set_viewport(
                cmd,
                0,
                &[vk::Viewport {
                    x: 0.0,
                    y: 0.0,
                    width: extent.width as f32,
                    height: extent.height as f32,
                    min_depth: 0.0,
                    max_depth: 1.0,
                }],
            );
            dev.cmd_set_scissor(
                cmd,
                0,
                &[vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent,
                }],
            );
            dev.cmd_push_constants(
                cmd,
                self.layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                push_bytes,
            );
            dev.cmd_bind_vertex_buffers(cmd, 0, &[self.buffers[frame].handle()], &[0]);

            for (idx, (tex_id, _)) in draws[..count].iter().enumerate() {
                if let Some(entry) = self.textures.get(tex_id) {
                    dev.cmd_bind_descriptor_sets(
                        cmd,
                        vk::PipelineBindPoint::GRAPHICS,
                        self.layout,
                        0,
                        &[entry.desc_set],
                        &[],
                    );
                    dev.cmd_draw(cmd, 6, 1, 0, idx as u32);
                }
            }
        }
        Ok(())
    }

    pub fn destroy(&mut self, device: &VulkanDevice, tracker: &MemoryTracker) {
        let dev = device.handle();
        for (_, entry) in self.textures.drain() {
            entry.texture.destroy(device, tracker);
        }
        for buf in self.buffers.drain(..) {
            buf.destroy(device, tracker);
        }
        unsafe {
            dev.destroy_pipeline(self.pipeline, None);
            dev.destroy_pipeline_layout(self.layout, None);
            dev.destroy_descriptor_pool(self.desc_pool, None);
            dev.destroy_descriptor_set_layout(self.desc_layout, None);
        }
    }
}
