//! Native Vulkan 2D batched rectangle renderer powered by `winit 0.30` and `ash 0.38`.

use std::collections::HashSet;
use std::ffi::CString;
use std::time::Instant;

use ash::vk;
use pyron_core::{PyronError, PyronResult};
use raw_window_handle::HasDisplayHandle;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::buffer::{BufferUsage, GpuBuffer};
use crate::device::VulkanDevice;
use crate::instance::VulkanInstance;
use crate::memory::MemoryTracker;
use crate::sprite_pipeline::SpritePipeline;
use crate::surface::VulkanSurface;
use crate::swapchain::VulkanSwapchain;
use crate::text_pipeline::{GlyphInstance, TextPipeline};

const MAX_FRAMES_IN_FLIGHT: usize = 2;
const MAX_RECTS_PER_FRAME: usize = 8192;
const QUAD_VERTEX_COUNT: u32 = 6;

/// Per-instance 2D rectangle matching `shaders/2d/quad.vert` (32 bytes, 4.5x smaller than 6 vertices).
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Rect2D {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: [f32; 4],
}

/// Output produced by the per-frame game callback.
#[derive(Debug, Clone)]
pub struct Frame2DOutput {
    pub clear_color: [f32; 4],
    pub rects: Vec<Rect2D>,
    pub title: Option<String>,
    pub should_quit: bool,
}

/// Summary returned when the native 2D Vulkan window exits.
#[derive(Debug, Clone, PartialEq)]
pub struct App2DSummary {
    pub frames_presented: u64,
    pub device_name: String,
    pub validation_enabled: bool,
    pub render_duration_ms: f64,
    pub fps: f64,
}

struct QuadPipeline {
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
}

impl QuadPipeline {
    fn new(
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
            .map_err(|e| PyronError::Internal(format!("create_render_pass failed: {e}")))?;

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

        let binding_desc = [vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride(std::mem::size_of::<Rect2D>() as u32)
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
        let layout_info =
            vk::PipelineLayoutCreateInfo::default().push_constant_ranges(&push_ranges);
        let layout = unsafe { dev.create_pipeline_layout(&layout_info, None) }
            .map_err(|e| PyronError::Internal(format!("create_pipeline_layout failed: {e}")))?;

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
                PyronError::Internal(format!("create_graphics_pipelines failed: {e}"))
            })?[0];

        device.destroy_shader_module(vert_module);
        device.destroy_shader_module(frag_module);

        Ok(Self {
            render_pass,
            layout,
            pipeline,
        })
    }

    fn create_framebuffers(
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
                .map_err(|e| PyronError::Internal(format!("create_framebuffer failed: {e}")))?;
            fbs.push(fb);
        }
        Ok(fbs)
    }

    fn destroy(&self, device: &VulkanDevice) {
        unsafe {
            device.handle().destroy_pipeline(self.pipeline, None);
            device.handle().destroy_pipeline_layout(self.layout, None);
            device.handle().destroy_render_pass(self.render_pass, None);
        }
    }
}

struct Renderer2D {
    // Declared in strict reverse creation order for safe Drop after `cleanup()`.
    swapchain: VulkanSwapchain,
    device: VulkanDevice,
    surface: VulkanSurface,
    instance: VulkanInstance,
    pipeline: QuadPipeline,
    text_pipeline: Option<TextPipeline>,
    sprite_pipeline: Option<SpritePipeline>,
    framebuffers: Vec<vk::Framebuffer>,
    instance_buffers: Vec<GpuBuffer>,
    mem_tracker: MemoryTracker,
    command_pool: vk::CommandPool,
    command_buffers: Vec<vk::CommandBuffer>,
    image_available: [vk::Semaphore; MAX_FRAMES_IN_FLIGHT],
    render_finished: Vec<vk::Semaphore>,
    in_flight: [vk::Fence; MAX_FRAMES_IN_FLIGHT],
    current_frame: usize,
    frames_presented: u64,
    needs_resize: bool,
}

fn log_info_enabled() -> bool {
    // Matches raylib's LOG_INFO (3); respect PYRON_LOG_LEVEL env override.
    if let Ok(val) = std::env::var("PYRON_LOG_LEVEL") {
        if let Ok(lvl) = val.parse::<i32>() {
            return lvl <= 3;
        }
    }
    true
}

impl Renderer2D {
    fn new(
        window: &Window,
        title: &str,
        request_validation: bool,
        vert_spirv: &[u8],
        frag_spirv: &[u8],
    ) -> PyronResult<Self> {
        let log_on = log_info_enabled();
        let display_handle = window
            .display_handle()
            .map_err(|e| PyronError::Internal(format!("display handle failed: {e}")))?;
        let required_exts = ash_window::enumerate_required_extensions(display_handle.as_raw())
            .map_err(|e| PyronError::Internal(format!("surface extensions failed: {e}")))?;

        let instance = VulkanInstance::with_extensions(title, request_validation, required_exts)?;
        let surface = VulkanSurface::new(&instance, window)?;
        let device = VulkanDevice::pick_best_for_surface(&instance, &surface)?;
        if log_on {
            let info = device.info();
            println!(
                "INFO: GPU: {} ({}.{}.{}) | validation={}",
                info.device_name,
                info.api_version.0,
                info.api_version.1,
                info.api_version.2,
                info.validation_enabled
            );
        }

        let size = window.inner_size();
        let swapchain = VulkanSwapchain::new(
            &instance,
            &device,
            &surface,
            size.width.max(1),
            size.height.max(1),
            true,
            None,
        )?;
        if log_on {
            let ext = swapchain.extent();
            println!(
                "INFO: SWAPCHAIN: {}x{} ({:?}, {:?}, {} images)",
                ext.width,
                ext.height,
                swapchain.format(),
                swapchain.present_mode(),
                swapchain.image_count()
            );
        }
        let pipeline = QuadPipeline::new(&device, swapchain.format(), vert_spirv, frag_spirv)?;
        let framebuffers = pipeline.create_framebuffers(&device, &swapchain)?;
        if log_on {
            println!("INFO: PIPELINE: Instanced 2D quad pipeline ready (32 bytes/rect)");
        }

        let mem_tracker = MemoryTracker::new();
        let ib_bytes = (MAX_RECTS_PER_FRAME * std::mem::size_of::<Rect2D>()) as u64;
        let mut instance_buffers = Vec::with_capacity(MAX_FRAMES_IN_FLIGHT);
        for _ in 0..MAX_FRAMES_IN_FLIGHT {
            instance_buffers.push(GpuBuffer::new_host_visible_mapped(
                &device,
                ib_bytes,
                BufferUsage::Vertex,
                &mem_tracker,
            )?);
        }
        if log_on {
            println!(
                "INFO: MEMORY: Allocated {}x {} KB persistently mapped instance buffers",
                MAX_FRAMES_IN_FLIGHT,
                ib_bytes / 1024
            );
        }

        let pool_info = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER)
            .queue_family_index(device.info().graphics_queue_family);
        let command_pool = unsafe { device.handle().create_command_pool(&pool_info, None) }
            .map_err(|e| PyronError::Internal(format!("create_command_pool failed: {e}")))?;

        let alloc_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(command_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(MAX_FRAMES_IN_FLIGHT as u32);
        let command_buffers = unsafe { device.handle().allocate_command_buffers(&alloc_info) }
            .map_err(|e| PyronError::Internal(format!("allocate_command_buffers failed: {e}")))?;

        let sem_info = vk::SemaphoreCreateInfo::default();
        let fence_info = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        let image_available = [
            unsafe { device.handle().create_semaphore(&sem_info, None) }
                .map_err(|e| PyronError::Internal(format!("create_semaphore failed: {e}")))?,
            unsafe { device.handle().create_semaphore(&sem_info, None) }
                .map_err(|e| PyronError::Internal(format!("create_semaphore failed: {e}")))?,
        ];
        let in_flight = [
            unsafe { device.handle().create_fence(&fence_info, None) }
                .map_err(|e| PyronError::Internal(format!("create_fence failed: {e}")))?,
            unsafe { device.handle().create_fence(&fence_info, None) }
                .map_err(|e| PyronError::Internal(format!("create_fence failed: {e}")))?,
        ];

        let mut render_finished = Vec::with_capacity(swapchain.image_count());
        for _ in 0..swapchain.image_count() {
            render_finished.push(
                unsafe { device.handle().create_semaphore(&sem_info, None) }
                    .map_err(|e| PyronError::Internal(format!("create_semaphore failed: {e}")))?,
            );
        }

        Ok(Self {
            swapchain,
            device,
            surface,
            instance,
            pipeline,
            text_pipeline: None,
            sprite_pipeline: None,
            framebuffers,
            instance_buffers,
            mem_tracker,
            command_pool,
            command_buffers,
            image_available,
            render_finished,
            in_flight,
            current_frame: 0,
            frames_presented: 0,
            needs_resize: false,
        })
    }

    fn recreate_swapchain(&mut self, window: &Window) -> PyronResult<bool> {
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(false);
        }
        unsafe {
            let _ = self.device.handle().device_wait_idle();
            for fb in self.framebuffers.drain(..) {
                self.device.handle().destroy_framebuffer(fb, None);
            }
        }
        let mut old = std::mem::replace(
            &mut self.swapchain,
            VulkanSwapchain::new(
                &self.instance,
                &self.device,
                &self.surface,
                size.width,
                size.height,
                true,
                None,
            )?,
        );
        old.destroy(&self.device);

        let sem_info = vk::SemaphoreCreateInfo::default();
        while self.render_finished.len() < self.swapchain.image_count() {
            self.render_finished.push(
                unsafe { self.device.handle().create_semaphore(&sem_info, None) }
                    .map_err(|e| PyronError::Internal(format!("create_semaphore failed: {e}")))?,
            );
        }

        self.framebuffers = self
            .pipeline
            .create_framebuffers(&self.device, &self.swapchain)?;
        self.needs_resize = false;
        Ok(true)
    }

    fn load_sprite_rgba8(&mut self, width: u32, height: u32, rgba8: &[u8]) -> PyronResult<u32> {
        if self.sprite_pipeline.is_none() {
            let sp = SpritePipeline::new(
                &self.device,
                self.pipeline.render_pass,
                crate::TEXT_VERT_SPV,
                crate::SPRITE_FRAG_SPV,
                MAX_FRAMES_IN_FLIGHT,
                &self.mem_tracker,
            )?;
            self.sprite_pipeline = Some(sp);
        }
        let sp = self
            .sprite_pipeline
            .as_mut()
            .ok_or_else(|| PyronError::Internal("sprite pipeline unavailable".into()))?;
        sp.load_rgba8(
            &self.instance,
            &self.device,
            width,
            height,
            rgba8,
            &self.mem_tracker,
        )
    }

    fn draw_rects(
        &mut self,
        window: &Window,
        clear: [f32; 4],
        rects: &[Rect2D],
    ) -> PyronResult<()> {
        self.draw_all(window, clear, rects, &[], &[])
    }

    fn init_or_update_font_atlas(
        &mut self,
        text_vert_spirv: &[u8],
        text_frag_spirv: &[u8],
        width: u32,
        height: u32,
        rgba8: &[u8],
    ) -> PyronResult<()> {
        if self.text_pipeline.is_none() {
            let tp = TextPipeline::new(
                &self.device,
                self.pipeline.render_pass,
                text_vert_spirv,
                text_frag_spirv,
                MAX_FRAMES_IN_FLIGHT,
                &self.mem_tracker,
            )?;
            self.text_pipeline = Some(tp);
        }
        if let Some(tp) = &mut self.text_pipeline {
            tp.update_atlas(
                &self.instance,
                &self.device,
                width,
                height,
                rgba8,
                &self.mem_tracker,
            )?;
        }
        Ok(())
    }

    fn draw_all(
        &mut self,
        window: &Window,
        clear: [f32; 4],
        rects: &[Rect2D],
        sprites: &[(u32, GlyphInstance)],
        glyphs: &[GlyphInstance],
    ) -> PyronResult<()> {
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        if self.needs_resize && !self.recreate_swapchain(window)? {
            return Ok(());
        }

        let frame = self.current_frame;
        let fence = self.in_flight[frame];
        let dev = self.device.handle();

        unsafe {
            dev.wait_for_fences(&[fence], true, u64::MAX)
                .map_err(|e| PyronError::Internal(format!("wait_for_fences failed: {e}")))?;
        }

        let acquire = unsafe {
            self.swapchain.loader().acquire_next_image(
                self.swapchain.handle(),
                u64::MAX,
                self.image_available[frame],
                vk::Fence::null(),
            )
        };

        let image_index = match acquire {
            Ok((idx, _)) => idx,
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                let _ = self.recreate_swapchain(window)?;
                return Ok(());
            }
            Err(e) => {
                return Err(PyronError::Internal(format!(
                    "acquire_next_image failed: {e}"
                )));
            }
        };

        unsafe {
            dev.reset_fences(&[fence])
                .map_err(|e| PyronError::Internal(format!("reset_fences failed: {e}")))?;
        }

        // Zero-tessellation instanced upload: copy `Rect2D` (32 bytes each) directly to GPU memory.
        let rect_count = rects.len().min(MAX_RECTS_PER_FRAME);
        if rect_count > 0 {
            self.instance_buffers[frame]
                .upload_bytes(&self.device, bytemuck::cast_slice(&rects[..rect_count]))?;
        }

        let glyph_count = match &self.text_pipeline {
            Some(tp) if tp.has_atlas() && !glyphs.is_empty() => {
                tp.upload_glyphs(&self.device, frame, glyphs)?
            }
            _ => 0,
        };

        let cmd = self.command_buffers[frame];
        let extent = self.swapchain.extent();
        let scale = window.scale_factor().max(1.0) as f32;
        let logical_size = [extent.width as f32 / scale, extent.height as f32 / scale];
        let push_bytes = bytemuck::bytes_of(&logical_size);

        unsafe {
            dev.reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())
                .map_err(|e| PyronError::Internal(format!("reset_command_buffer failed: {e}")))?;
            dev.begin_command_buffer(cmd, &vk::CommandBufferBeginInfo::default())
                .map_err(|e| PyronError::Internal(format!("begin_command_buffer failed: {e}")))?;

            let clear_vals = [vk::ClearValue {
                color: vk::ClearColorValue { float32: clear },
            }];
            let rp_begin = vk::RenderPassBeginInfo::default()
                .render_pass(self.pipeline.render_pass)
                .framebuffer(self.framebuffers[image_index as usize])
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent,
                })
                .clear_values(&clear_vals);

            dev.cmd_begin_render_pass(cmd, &rp_begin, vk::SubpassContents::INLINE);
            if rect_count > 0 {
                dev.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, self.pipeline.pipeline);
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
                    self.pipeline.layout,
                    vk::ShaderStageFlags::VERTEX,
                    0,
                    push_bytes,
                );
                dev.cmd_bind_vertex_buffers(cmd, 0, &[self.instance_buffers[frame].handle()], &[0]);
                dev.cmd_draw(cmd, QUAD_VERTEX_COUNT, rect_count as u32, 0, 0);
            }
            if !sprites.is_empty() {
                if let Some(sp) = &self.sprite_pipeline {
                    sp.upload_and_draw(&self.device, cmd, extent, logical_size, frame, sprites)?;
                }
            }
            if glyph_count > 0 {
                if let Some(tp) = &self.text_pipeline {
                    tp.record_draw(&self.device, cmd, extent, logical_size, frame, glyph_count);
                }
            }
            dev.cmd_end_render_pass(cmd);
            dev.end_command_buffer(cmd)
                .map_err(|e| PyronError::Internal(format!("end_command_buffer failed: {e}")))?;
        }

        let wait_semaphores = [self.image_available[frame]];
        let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let signal_semaphores = [self.render_finished[image_index as usize]];
        let cmd_bufs = [cmd];
        let submit_info = [vk::SubmitInfo::default()
            .wait_semaphores(&wait_semaphores)
            .wait_dst_stage_mask(&wait_stages)
            .command_buffers(&cmd_bufs)
            .signal_semaphores(&signal_semaphores)];

        unsafe {
            dev.queue_submit(self.device.graphics_queue(), &submit_info, fence)
                .map_err(|e| PyronError::Internal(format!("queue_submit failed: {e}")))?;
        }

        let swapchains = [self.swapchain.handle()];
        let image_indices = [image_index];
        let present_info = vk::PresentInfoKHR::default()
            .wait_semaphores(&signal_semaphores)
            .swapchains(&swapchains)
            .image_indices(&image_indices);

        match unsafe {
            self.swapchain
                .loader()
                .queue_present(self.device.present_queue(), &present_info)
        } {
            Ok(false) => {}
            Ok(true) | Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.needs_resize = true;
            }
            Err(e) => {
                return Err(PyronError::Internal(format!("queue_present failed: {e}")));
            }
        }

        self.current_frame = (self.current_frame + 1) % MAX_FRAMES_IN_FLIGHT;
        self.frames_presented += 1;
        Ok(())
    }

    fn cleanup(&mut self) {
        let dev = self.device.handle();
        unsafe {
            let _ = dev.device_wait_idle();
            if let Some(mut sp) = self.sprite_pipeline.take() {
                sp.destroy(&self.device, &self.mem_tracker);
            }
            if let Some(mut tp) = self.text_pipeline.take() {
                tp.destroy(&self.device, &self.mem_tracker);
            }
            for ib in self.instance_buffers.drain(..) {
                ib.destroy(&self.device, &self.mem_tracker);
            }
            for sem in self.render_finished.drain(..) {
                dev.destroy_semaphore(sem, None);
            }
            for &sem in &self.image_available {
                dev.destroy_semaphore(sem, None);
            }
            for &fence in &self.in_flight {
                dev.destroy_fence(fence, None);
            }
            dev.destroy_command_pool(self.command_pool, None);
            for fb in self.framebuffers.drain(..) {
                dev.destroy_framebuffer(fb, None);
            }
        }
        self.pipeline.destroy(&self.device);
        self.swapchain.destroy(&self.device);
    }
}

fn map_keycode(code: KeyCode) -> Option<&'static str> {
    match code {
        KeyCode::KeyW => Some("w"),
        KeyCode::KeyA => Some("a"),
        KeyCode::KeyS => Some("s"),
        KeyCode::KeyD => Some("d"),
        KeyCode::KeyR => Some("r"),
        KeyCode::ArrowUp => Some("up"),
        KeyCode::ArrowDown => Some("down"),
        KeyCode::ArrowLeft => Some("left"),
        KeyCode::ArrowRight => Some("right"),
        KeyCode::Space => Some("space"),
        KeyCode::Enter => Some("enter"),
        KeyCode::Escape => Some("escape"),
        _ => None,
    }
}

struct App2DRunner<F>
where
    F: FnMut(f32, u32, u32, &HashSet<&'static str>) -> PyronResult<Frame2DOutput>,
{
    title: String,
    width: u32,
    height: u32,
    max_frames: Option<u64>,
    request_validation: bool,
    vert_spirv: Vec<u8>,
    frag_spirv: Vec<u8>,
    callback: F,
    keys_down: HashSet<&'static str>,
    last_frame: Instant,
    render_start: Option<Instant>,
    window: Option<Window>,
    renderer: Option<Renderer2D>,
    result: Option<PyronResult<App2DSummary>>,
}

impl<F> ApplicationHandler for App2DRunner<F>
where
    F: FnMut(f32, u32, u32, &HashSet<&'static str>) -> PyronResult<Frame2DOutput>,
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(LogicalSize::new(self.width, self.height));

        let window = match event_loop.create_window(attrs) {
            Ok(w) => w,
            Err(e) => {
                self.result = Some(Err(PyronError::Internal(format!(
                    "failed to create winit window: {e}"
                ))));
                event_loop.exit();
                return;
            }
        };

        match Renderer2D::new(
            &window,
            &self.title,
            self.request_validation,
            &self.vert_spirv,
            &self.frag_spirv,
        ) {
            Ok(renderer) => {
                if log_info_enabled() {
                    println!(
                        "INFO: WINDOW: [{}] initialized successfully ({}x{})",
                        self.title, self.width, self.height
                    );
                }
                self.window = Some(window);
                self.renderer = Some(renderer);
                self.last_frame = Instant::now();
            }
            Err(err) => {
                self.result = Some(Err(err));
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.needs_resize = true;
                }
            }
            WindowEvent::KeyboardInput { event: key_ev, .. } => {
                if let PhysicalKey::Code(code) = key_ev.physical_key {
                    if let Some(name) = map_keycode(code) {
                        match key_ev.state {
                            ElementState::Pressed => {
                                self.keys_down.insert(name);
                            }
                            ElementState::Released => {
                                self.keys_down.remove(name);
                            }
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                if self.render_start.is_none() {
                    self.render_start = Some(now);
                }
                let dt = now
                    .duration_since(self.last_frame)
                    .as_secs_f32()
                    .clamp(0.0, 0.1);
                self.last_frame = now;

                if let (Some(window), Some(renderer)) = (&self.window, &mut self.renderer) {
                    let size = window.inner_size();
                    let output = match (self.callback)(dt, size.width, size.height, &self.keys_down)
                    {
                        Ok(out) => out,
                        Err(err) => {
                            self.result = Some(Err(err));
                            event_loop.exit();
                            return;
                        }
                    };

                    if let Some(new_title) = output.title {
                        window.set_title(&new_title);
                    }
                    if output.should_quit {
                        event_loop.exit();
                        return;
                    }
                    if let Err(err) = renderer.draw_rects(window, output.clear_color, &output.rects)
                    {
                        self.result = Some(Err(err));
                        event_loop.exit();
                        return;
                    }
                    if let Some(limit) = self.max_frames {
                        if renderer.frames_presented >= limit {
                            event_loop.exit();
                            return;
                        }
                    }
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(renderer) = &mut self.renderer {
            let render_duration_ms = self
                .render_start
                .map(|t| t.elapsed().as_secs_f64() * 1000.0)
                .unwrap_or(0.0);
            let fps = if render_duration_ms > 0.0 {
                (renderer.frames_presented as f64) / (render_duration_ms / 1000.0)
            } else {
                0.0
            };
            let summary = App2DSummary {
                frames_presented: renderer.frames_presented,
                device_name: renderer.device.info().device_name.clone(),
                validation_enabled: renderer.device.info().validation_enabled,
                render_duration_ms,
                fps,
            };
            renderer.cleanup();
            if log_info_enabled() {
                println!(
                    "INFO: WINDOW: Closed cleanly ({} frames, {:.2} ms, {:.1} FPS)",
                    summary.frames_presented, summary.render_duration_ms, summary.fps
                );
            }
            if self.result.is_none() {
                self.result = Some(Ok(summary));
            }
        }
        self.renderer = None;
        self.window = None;
    }
}

/// Runs a native `winit` + Vulkan 2D rectangle application loop.
#[allow(clippy::too_many_arguments)]
pub fn run_vulkan_2d_app<F>(
    title: &str,
    width: u32,
    height: u32,
    vert_spirv: &[u8],
    frag_spirv: &[u8],
    request_validation: bool,
    max_frames: Option<u64>,
    callback: F,
) -> PyronResult<App2DSummary>
where
    F: FnMut(f32, u32, u32, &HashSet<&'static str>) -> PyronResult<Frame2DOutput>,
{
    let event_loop = EventLoop::new()
        .map_err(|e| PyronError::Internal(format!("failed to create event loop: {e}")))?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut runner = App2DRunner {
        title: title.to_string(),
        width,
        height,
        max_frames,
        request_validation,
        vert_spirv: vert_spirv.to_vec(),
        frag_spirv: frag_spirv.to_vec(),
        callback,
        keys_down: HashSet::new(),
        last_frame: Instant::now(),
        render_start: None,
        window: None,
        renderer: None,
        result: None,
    };

    event_loop
        .run_app(&mut runner)
        .map_err(|e| PyronError::Internal(format!("event loop error: {e}")))?;

    runner.result.unwrap_or_else(|| {
        Err(PyronError::Internal(
            "2D Vulkan window exited without producing a summary".into(),
        ))
    })
}

/// Pull-based native `winit` + Vulkan 2D window enabling beginner-friendly
/// `init_window` / `window_should_close` / `begin_frame` / `end_frame` loops
/// with zero performance compromise.
pub struct InteractiveWindow2D {
    event_loop: EventLoop<()>,
    state: EasyWindowState,
}

struct EasyWindowState {
    title: String,
    width: u32,
    height: u32,
    request_validation: bool,
    vert_spirv: Vec<u8>,
    frag_spirv: Vec<u8>,
    window: Option<Window>,
    renderer: Option<Renderer2D>,
    init_err: Option<PyronError>,
    should_close: bool,
    clear_color: [f32; 4],
    pending_rects: Vec<Rect2D>,
    pending_sprites: Vec<(u32, GlyphInstance)>,
    pending_glyphs: Vec<GlyphInstance>,
    keys_down: HashSet<&'static str>,
    keys_pressed: HashSet<&'static str>,
    mouse_x: f32,
    mouse_y: f32,
    mouse_down: HashSet<&'static str>,
    mouse_pressed: HashSet<&'static str>,
    target_fps: u32,
    frame_start: Instant,
    last_frame: Instant,
    render_start: Instant,
    dt: f32,
    fps: f32,
}

impl ApplicationHandler for EasyWindowState {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(LogicalSize::new(self.width, self.height));
        let window = match event_loop.create_window(attrs) {
            Ok(w) => w,
            Err(e) => {
                self.init_err = Some(PyronError::Internal(format!(
                    "failed to create winit window: {e}"
                )));
                self.should_close = true;
                return;
            }
        };
        match Renderer2D::new(
            &window,
            &self.title,
            self.request_validation,
            &self.vert_spirv,
            &self.frag_spirv,
        ) {
            Ok(renderer) => {
                if log_info_enabled() {
                    println!(
                        "INFO: WINDOW: [{}] initialized successfully ({}x{})",
                        self.title, self.width, self.height
                    );
                }
                self.window = Some(window);
                self.renderer = Some(renderer);
                let now = Instant::now();
                self.last_frame = now;
                self.frame_start = now;
                self.render_start = now;
            }
            Err(err) => {
                self.init_err = Some(err);
                self.should_close = true;
            }
        }
    }

    fn window_event(&mut self, _event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.should_close = true,
            WindowEvent::Resized(_) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.needs_resize = true;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = self
                    .window
                    .as_ref()
                    .map(|w| w.scale_factor().max(1.0))
                    .unwrap_or(1.0);
                self.mouse_x = (position.x / scale) as f32;
                self.mouse_y = (position.y / scale) as f32;
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let name = match button {
                    winit::event::MouseButton::Left => Some("left"),
                    winit::event::MouseButton::Right => Some("right"),
                    winit::event::MouseButton::Middle => Some("middle"),
                    _ => None,
                };
                if let Some(btn) = name {
                    match state {
                        ElementState::Pressed => {
                            if self.mouse_down.insert(btn) {
                                self.mouse_pressed.insert(btn);
                            }
                        }
                        ElementState::Released => {
                            self.mouse_down.remove(btn);
                        }
                    }
                }
            }
            WindowEvent::KeyboardInput { event: key_ev, .. } => {
                if let PhysicalKey::Code(code) = key_ev.physical_key {
                    if let Some(name) = map_keycode(code) {
                        match key_ev.state {
                            ElementState::Pressed => {
                                if self.keys_down.insert(name) {
                                    self.keys_pressed.insert(name);
                                }
                            }
                            ElementState::Released => {
                                self.keys_down.remove(name);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

impl InteractiveWindow2D {
    /// Opens a native Vulkan 2D window immediately using `pump_app_events`.
    pub fn new(
        width: u32,
        height: u32,
        title: &str,
        vert_spirv: &[u8],
        frag_spirv: &[u8],
        request_validation: bool,
    ) -> PyronResult<Self> {
        use std::time::Duration;
        use winit::platform::pump_events::EventLoopExtPumpEvents;

        let mut event_loop = EventLoop::new()
            .map_err(|e| PyronError::Internal(format!("failed to create event loop: {e}")))?;
        event_loop.set_control_flow(ControlFlow::Poll);

        let now = Instant::now();
        let mut state = EasyWindowState {
            title: title.to_string(),
            width,
            height,
            request_validation,
            vert_spirv: vert_spirv.to_vec(),
            frag_spirv: frag_spirv.to_vec(),
            window: None,
            renderer: None,
            init_err: None,
            should_close: false,
            clear_color: [0.0, 0.0, 0.0, 1.0],
            pending_rects: Vec::with_capacity(MAX_RECTS_PER_FRAME),
            pending_sprites: Vec::with_capacity(256),
            pending_glyphs: Vec::with_capacity(1024),
            keys_down: HashSet::new(),
            keys_pressed: HashSet::new(),
            mouse_x: 0.0,
            mouse_y: 0.0,
            mouse_down: HashSet::new(),
            mouse_pressed: HashSet::new(),
            target_fps: 0,
            frame_start: now,
            last_frame: now,
            render_start: now,
            dt: 0.0,
            fps: 0.0,
        };

        // Pump once to trigger `resumed()` and create the OS window + Vulkan context.
        let _ = event_loop.pump_app_events(Some(Duration::ZERO), &mut state);
        if let Some(err) = state.init_err.take() {
            return Err(err);
        }
        Ok(Self { event_loop, state })
    }

    pub fn set_target_fps(&mut self, fps: u32) {
        self.state.target_fps = fps;
    }

    pub fn window_should_close(&mut self) -> bool {
        use std::time::Duration;
        use winit::platform::pump_events::EventLoopExtPumpEvents;

        let _ = self
            .event_loop
            .pump_app_events(Some(Duration::ZERO), &mut self.state);
        self.state.should_close
    }

    pub fn begin_frame(&mut self) {
        let now = Instant::now();
        self.state.dt = now
            .duration_since(self.state.last_frame)
            .as_secs_f32()
            .clamp(0.0, 0.1);
        self.state.last_frame = now;
        self.state.frame_start = now;
        self.state.pending_rects.clear();
        self.state.pending_sprites.clear();
        self.state.pending_glyphs.clear();
    }

    pub fn clear_screen(&mut self, color: [f32; 4]) {
        self.state.clear_color = color;
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        if self.state.pending_rects.len() < MAX_RECTS_PER_FRAME {
            self.state.pending_rects.push(Rect2D { x, y, w, h, color });
        }
    }

    /// Renders `text` natively using the built-in 5x7 bitmap font (zero external assets).
    pub fn write_text(&mut self, text: &str, x: f32, y: f32, scale: f32, color: [f32; 4]) {
        let s = scale.max(1.0);
        let step = 6.0 * s;
        let mut cursor_x = x;
        for ch in text.chars() {
            if let Some(rows) = crate::builtin_font::glyph_5x7(ch) {
                for (row_idx, &bits) in rows.iter().enumerate() {
                    for col_idx in 0..5u8 {
                        if (bits & (1 << (4 - col_idx))) != 0 {
                            self.fill_rect(
                                cursor_x + (col_idx as f32) * s,
                                y + (row_idx as f32) * s,
                                s,
                                s,
                                color,
                            );
                        }
                    }
                }
            }
            cursor_x += step;
        }
    }

    /// Uploads a UTF-8 font atlas RGBA8 texture to the Vulkan GPU.
    pub fn update_font_atlas(
        &mut self,
        text_vert_spirv: &[u8],
        text_frag_spirv: &[u8],
        width: u32,
        height: u32,
        rgba8: &[u8],
    ) -> PyronResult<()> {
        if let Some(renderer) = &mut self.state.renderer {
            renderer.init_or_update_font_atlas(
                text_vert_spirv,
                text_frag_spirv,
                width,
                height,
                rgba8,
            )?;
        }
        Ok(())
    }

    /// Queues one textured UTF-8 glyph instance for the current frame.
    #[allow(clippy::too_many_arguments)]
    pub fn push_glyph(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        u0: f32,
        v0: f32,
        u1: f32,
        v1: f32,
        color: [f32; 4],
    ) {
        self.state.pending_glyphs.push(GlyphInstance {
            rect: [x, y, w, h],
            uv: [u0, v0, u1, v1],
            color,
        });
    }

    /// Uploads an RGBA8 sprite texture and returns its handle ID.
    pub fn load_texture_rgba8(
        &mut self,
        width: u32,
        height: u32,
        rgba8: &[u8],
    ) -> PyronResult<u32> {
        let renderer = self
            .state
            .renderer
            .as_mut()
            .ok_or_else(|| PyronError::Internal("window not initialized".into()))?;
        renderer.load_sprite_rgba8(width, height, rgba8)
    }

    /// Queues a textured 2D sprite draw call.
    pub fn draw_sprite(&mut self, tex_id: u32, x: f32, y: f32, w: f32, h: f32, tint: [f32; 4]) {
        self.state.pending_sprites.push((
            tex_id,
            GlyphInstance {
                rect: [x, y, w, h],
                uv: [0.0, 0.0, 1.0, 1.0],
                color: tint,
            },
        ));
    }

    /// Draws a rectangle outline using 4 instanced quads.
    pub fn draw_rect_outline(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        let t = thickness.max(1.0);
        self.fill_rect(x, y, w, t, color);
        self.fill_rect(x, y + h - t, w, t, color);
        self.fill_rect(x, y, t, h, color);
        self.fill_rect(x + w - t, y, t, h, color);
    }

    /// Draws a filled circle approximated by horizontal scanline strips in the instanced quad batch.
    pub fn fill_circle(&mut self, cx: f32, cy: f32, radius: f32, color: [f32; 4]) {
        let r = radius.max(1.0);
        let steps = (r.ceil() as i32).min(128);
        for dy in -steps..=steps {
            let yf = dy as f32;
            let span = (r * r - yf * yf).max(0.0).sqrt();
            if span > 0.0 {
                self.fill_rect(cx - span, cy + yf, span * 2.0, 1.0, color);
            }
        }
    }

    /// Draws a line between `(x0, y0)` and `(x1, y1)` using stamped instanced quads.
    pub fn draw_line(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let dist = (dx * dx + dy * dy).sqrt();
        let t = thickness.max(1.0);
        let step_size = (t * 0.5).max(1.0);
        let steps = (dist / step_size).ceil().clamp(1.0, 1024.0) as i32;
        let half = t * 0.5;
        for i in 0..=steps {
            let f = (i as f32) / (steps as f32);
            self.fill_rect(x0 + dx * f - half, y0 + dy * f - half, t, t, color);
        }
    }

    pub fn end_frame(&mut self) -> PyronResult<()> {
        if let (Some(window), Some(renderer)) = (&self.state.window, &mut self.state.renderer) {
            renderer.draw_all(
                window,
                self.state.clear_color,
                &self.state.pending_rects,
                &self.state.pending_sprites,
                &self.state.pending_glyphs,
            )?;
        }
        self.state.keys_pressed.clear();
        self.state.mouse_pressed.clear();

        if self.state.target_fps > 0 {
            let target_ms = 1000.0 / (self.state.target_fps as f64);
            let elapsed_ms = self.state.frame_start.elapsed().as_secs_f64() * 1000.0;
            if elapsed_ms < target_ms {
                let remain = target_ms - elapsed_ms;
                if remain > 1.5 {
                    std::thread::sleep(std::time::Duration::from_secs_f64((remain - 1.0) / 1000.0));
                }
                while self.state.frame_start.elapsed().as_secs_f64() * 1000.0 < target_ms {
                    std::hint::spin_loop();
                }
            }
        }

        let frame_secs = self.state.frame_start.elapsed().as_secs_f32();
        if frame_secs > 0.0 {
            let inst_fps = 1.0 / frame_secs;
            self.state.fps = if self.state.fps <= 0.0 {
                inst_fps
            } else {
                self.state.fps * 0.9 + inst_fps * 0.1
            };
        }
        Ok(())
    }

    pub fn get_fps(&self) -> f32 {
        self.state.fps
    }

    pub fn get_frame_time(&self) -> f32 {
        self.state.dt
    }

    pub fn get_screen_width(&self) -> u32 {
        self.state
            .window
            .as_ref()
            .map(|w| (w.inner_size().width as f64 / w.scale_factor().max(1.0)).round() as u32)
            .unwrap_or(self.state.width)
    }

    pub fn get_screen_height(&self) -> u32 {
        self.state
            .window
            .as_ref()
            .map(|w| (w.inner_size().height as f64 / w.scale_factor().max(1.0)).round() as u32)
            .unwrap_or(self.state.height)
    }

    pub fn key_down(&self, key: &str) -> bool {
        self.state.keys_down.contains(key)
    }

    pub fn key_pressed(&self, key: &str) -> bool {
        self.state.keys_pressed.contains(key)
    }

    pub fn mouse_pos(&self) -> (f32, f32) {
        (self.state.mouse_x, self.state.mouse_y)
    }

    pub fn mouse_down(&self, button: &str) -> bool {
        self.state.mouse_down.contains(button)
    }

    pub fn mouse_pressed(&self, button: &str) -> bool {
        self.state.mouse_pressed.contains(button)
    }

    pub fn close(&mut self) {
        if let Some(renderer) = &mut self.state.renderer {
            let render_ms = self.state.render_start.elapsed().as_secs_f64() * 1000.0;
            let fps = if render_ms > 0.0 {
                (renderer.frames_presented as f64) / (render_ms / 1000.0)
            } else {
                0.0
            };
            let frames = renderer.frames_presented;
            renderer.cleanup();
            if log_info_enabled() {
                println!(
                    "INFO: WINDOW: Closed cleanly ({frames} frames, {render_ms:.2} ms, {fps:.1} FPS)"
                );
            }
        }
        self.state.renderer = None;
        self.state.window = None;
    }
}

impl Drop for InteractiveWindow2D {
    fn drop(&mut self) {
        self.close();
    }
}
