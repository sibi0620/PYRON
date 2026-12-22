//! Live windowed Vulkan triangle presentation using `winit 0.30` and `ash`.

use ash::vk;
use pyron_core::{PyronError, PyronResult};
use raw_window_handle::HasDisplayHandle;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::device::VulkanDevice;
use crate::instance::VulkanInstance;
use crate::pipeline::TrianglePipeline;
use crate::surface::VulkanSurface;
use crate::swapchain::VulkanSwapchain;

const MAX_FRAMES_IN_FLIGHT: usize = 2;

/// Summary returned when the windowed Vulkan triangle session closes cleanly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentationSummary {
    pub frames_presented: u64,
    pub swapchain_recreations: u64,
    pub device_name: String,
    pub validation_enabled: bool,
}

struct Renderer {
    // Field declaration order matters: Rust drops fields top-to-bottom after `cleanup()`.
    // Child objects (`swapchain`, `device`, `surface`) must drop BEFORE `instance`.
    swapchain: VulkanSwapchain,
    device: VulkanDevice,
    surface: VulkanSurface,
    instance: VulkanInstance,
    pipeline: TrianglePipeline,
    framebuffers: Vec<vk::Framebuffer>,
    command_pool: vk::CommandPool,
    command_buffers: Vec<vk::CommandBuffer>,
    image_available: [vk::Semaphore; MAX_FRAMES_IN_FLIGHT],
    render_finished: Vec<vk::Semaphore>,
    in_flight: [vk::Fence; MAX_FRAMES_IN_FLIGHT],
    current_frame: usize,
    frames_presented: u64,
    swapchain_recreations: u64,
    needs_resize: bool,
}

impl Renderer {
    fn new(
        window: &Window,
        title: &str,
        request_validation: bool,
        vert_spirv: &[u8],
        frag_spirv: &[u8],
    ) -> PyronResult<Self> {
        let display_handle = window
            .display_handle()
            .map_err(|e| PyronError::Internal(format!("display handle failed: {e}")))?;
        let required_exts = ash_window::enumerate_required_extensions(display_handle.as_raw())
            .map_err(|e| PyronError::Internal(format!("surface extensions failed: {e}")))?;

        let instance = VulkanInstance::with_extensions(title, request_validation, required_exts)?;
        let surface = VulkanSurface::new(&instance, window)?;
        let device = VulkanDevice::pick_best_for_surface(&instance, &surface)?;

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
        let pipeline = TrianglePipeline::new(&device, swapchain.format(), vert_spirv, frag_spirv)?;
        let framebuffers = pipeline.create_framebuffers(&device, &swapchain)?;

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

        // One render-finished semaphore per swapchain image avoids reuse hazards on present.
        let mut render_finished = Vec::with_capacity(swapchain.image_count());
        for _ in 0..swapchain.image_count() {
            let sem = unsafe { device.handle().create_semaphore(&sem_info, None) }
                .map_err(|e| PyronError::Internal(format!("create_semaphore failed: {e}")))?;
            render_finished.push(sem);
        }

        Ok(Self {
            swapchain,
            device,
            surface,
            instance,
            pipeline,
            framebuffers,
            command_pool,
            command_buffers,
            image_available,
            render_finished,
            in_flight,
            current_frame: 0,
            frames_presented: 0,
            swapchain_recreations: 0,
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
        let old = std::mem::replace(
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
        let mut old_mut = old;
        old_mut.destroy(&self.device);

        // Ensure per-image render-finished semaphores match swapchain image count.
        let sem_info = vk::SemaphoreCreateInfo::default();
        while self.render_finished.len() < self.swapchain.image_count() {
            let sem = unsafe { self.device.handle().create_semaphore(&sem_info, None) }
                .map_err(|e| PyronError::Internal(format!("create_semaphore failed: {e}")))?;
            self.render_finished.push(sem);
        }

        self.framebuffers = self
            .pipeline
            .create_framebuffers(&self.device, &self.swapchain)?;
        self.swapchain_recreations += 1;
        self.needs_resize = false;
        Ok(true)
    }

    fn draw_frame(&mut self, window: &Window) -> PyronResult<()> {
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

        let cmd = self.command_buffers[frame];
        self.record_triangle(cmd, image_index as usize)?;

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

        let present_res = unsafe {
            self.swapchain
                .loader()
                .queue_present(self.device.present_queue(), &present_info)
        };

        match present_res {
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

    fn record_triangle(&self, cmd: vk::CommandBuffer, image_index: usize) -> PyronResult<()> {
        let dev = self.device.handle();
        let extent = self.swapchain.extent();

        unsafe {
            dev.reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())
                .map_err(|e| PyronError::Internal(format!("reset_command_buffer failed: {e}")))?;
            dev.begin_command_buffer(cmd, &vk::CommandBufferBeginInfo::default())
                .map_err(|e| PyronError::Internal(format!("begin_command_buffer failed: {e}")))?;

            let clear = [vk::ClearValue {
                color: vk::ClearColorValue {
                    float32: [0.06, 0.07, 0.11, 1.0],
                },
            }];
            let rp_begin = vk::RenderPassBeginInfo::default()
                .render_pass(self.pipeline.render_pass())
                .framebuffer(self.framebuffers[image_index])
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent,
                })
                .clear_values(&clear);

            dev.cmd_begin_render_pass(cmd, &rp_begin, vk::SubpassContents::INLINE);
            dev.cmd_bind_pipeline(
                cmd,
                vk::PipelineBindPoint::GRAPHICS,
                self.pipeline.pipeline(),
            );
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
            dev.cmd_draw(cmd, 3, 1, 0, 0);
            dev.cmd_end_render_pass(cmd);
            dev.end_command_buffer(cmd)
                .map_err(|e| PyronError::Internal(format!("end_command_buffer failed: {e}")))?;
        }
        Ok(())
    }

    fn cleanup(&mut self) {
        let dev = self.device.handle();
        unsafe {
            let _ = dev.device_wait_idle();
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

struct TriangleApp {
    title: String,
    width: u32,
    height: u32,
    max_frames: Option<u64>,
    request_validation: bool,
    vert_spirv: Vec<u8>,
    frag_spirv: Vec<u8>,
    window: Option<Window>,
    renderer: Option<Renderer>,
    result: Option<PyronResult<PresentationSummary>>,
}

impl ApplicationHandler for TriangleApp {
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

        match Renderer::new(
            &window,
            &self.title,
            self.request_validation,
            &self.vert_spirv,
            &self.frag_spirv,
        ) {
            Ok(renderer) => {
                self.window = Some(window);
                self.renderer = Some(renderer);
            }
            Err(err) => {
                self.result = Some(Err(err));
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(_) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.needs_resize = true;
                }
            }
            WindowEvent::RedrawRequested => {
                if let (Some(window), Some(renderer)) = (&self.window, &mut self.renderer) {
                    if let Err(err) = renderer.draw_frame(window) {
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
            let summary = PresentationSummary {
                frames_presented: renderer.frames_presented,
                swapchain_recreations: renderer.swapchain_recreations,
                device_name: renderer.device.info().device_name.clone(),
                validation_enabled: renderer.device.info().validation_enabled,
            };
            renderer.cleanup();
            if self.result.is_none() {
                self.result = Some(Ok(summary));
            }
        }
        self.renderer = None;
        self.window = None;
    }
}

/// Opens a real OS window (`winit`), creates a Vulkan surface/swapchain, and renders a triangle.
pub fn run_triangle_window(
    title: &str,
    width: u32,
    height: u32,
    vert_spirv: &[u8],
    frag_spirv: &[u8],
    request_validation: bool,
    max_frames: Option<u64>,
) -> PyronResult<PresentationSummary> {
    let event_loop = EventLoop::new()
        .map_err(|e| PyronError::Internal(format!("failed to create event loop: {e}")))?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = TriangleApp {
        title: title.to_string(),
        width,
        height,
        max_frames,
        request_validation,
        vert_spirv: vert_spirv.to_vec(),
        frag_spirv: frag_spirv.to_vec(),
        window: None,
        renderer: None,
        result: None,
    };

    event_loop
        .run_app(&mut app)
        .map_err(|e| PyronError::Internal(format!("event loop error: {e}")))?;

    app.result.unwrap_or_else(|| {
        Err(PyronError::Internal(
            "window exited without producing a presentation summary".into(),
        ))
    })
}
