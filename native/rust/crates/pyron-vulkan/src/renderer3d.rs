//! Native Vulkan 3D instanced cube/mesh renderer with depth buffer and directional lighting.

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
use crate::surface::VulkanSurface;
use crate::swapchain::VulkanSwapchain;

const MAX_FRAMES_IN_FLIGHT: usize = 2;
const MAX_INSTANCES_PER_FRAME: usize = 4096;
const CUBE_VERTEX_COUNT: u32 = 36;

/// Per-vertex layout for 3D meshes (`shaders/3d/mesh.vert`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Vertex3D {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
}

/// Per-instance 3D transform + RGBA color (80 bytes, matches `shaders/3d/mesh.vert`).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Instance3D {
    /// Column-major 4x4 model matrix.
    pub model: [[f32; 4]; 4],
    pub color: [f32; 4],
}

impl Instance3D {
    /// Builds an instance matrix from translation, scale, and XYZ Euler angles (radians).
    pub fn from_trs(pos: [f32; 3], scale: [f32; 3], rot: [f32; 3], color: [f32; 4]) -> Self {
        let (sx, cx) = rot[0].sin_cos();
        let (sy, cy) = rot[1].sin_cos();
        let (sz, cz) = rot[2].sin_cos();

        // R = Rz * Ry * Rx (column-major)
        let r00 = cy * cz;
        let r01 = cy * sz;
        let r02 = -sy;

        let r10 = sx * sy * cz - cx * sz;
        let r11 = sx * sy * sz + cx * cz;
        let r12 = sx * cy;

        let r20 = cx * sy * cz + sx * sz;
        let r21 = cx * sy * sz - sx * cz;
        let r22 = cx * cy;

        Self {
            model: [
                [r00 * scale[0], r01 * scale[0], r02 * scale[0], 0.0],
                [r10 * scale[1], r11 * scale[1], r12 * scale[1], 0.0],
                [r20 * scale[2], r21 * scale[2], r22 * scale[2], 0.0],
                [pos[0], pos[1], pos[2], 1.0],
            ],
            color,
        }
    }
}

/// Output produced each frame by the 3D application callback.
#[derive(Debug, Clone)]
pub struct Frame3DOutput {
    pub clear_color: [f32; 4],
    pub camera_pos: [f32; 3],
    pub camera_target: [f32; 3],
    pub instances: Vec<Instance3D>,
    pub title: Option<String>,
    pub should_quit: bool,
}

/// Summary returned when the native 3D Vulkan window exits.
#[derive(Debug, Clone, PartialEq)]
pub struct App3DSummary {
    pub frames_presented: u64,
    pub device_name: String,
    pub validation_enabled: bool,
    pub render_duration_ms: f64,
    pub fps: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct PushConstants3D {
    view_proj: [[f32; 4]; 4],
    light_dir: [f32; 4],
}

fn log_info_enabled() -> bool {
    if let Ok(val) = std::env::var("PYRON_LOG_LEVEL") {
        if let Ok(lvl) = val.parse::<i32>() {
            return lvl <= 3;
        }
    }
    true
}

fn unit_cube_vertices() -> [Vertex3D; 36] {
    const H: f32 = 0.5;
    let v = |pos: [f32; 3], normal: [f32; 3]| Vertex3D { pos, normal };
    [
        // +Z (front)
        v([-H, -H, H], [0.0, 0.0, 1.0]),
        v([H, -H, H], [0.0, 0.0, 1.0]),
        v([H, H, H], [0.0, 0.0, 1.0]),
        v([-H, -H, H], [0.0, 0.0, 1.0]),
        v([H, H, H], [0.0, 0.0, 1.0]),
        v([-H, H, H], [0.0, 0.0, 1.0]),
        // -Z (back)
        v([H, -H, -H], [0.0, 0.0, -1.0]),
        v([-H, -H, -H], [0.0, 0.0, -1.0]),
        v([-H, H, -H], [0.0, 0.0, -1.0]),
        v([H, -H, -H], [0.0, 0.0, -1.0]),
        v([-H, H, -H], [0.0, 0.0, -1.0]),
        v([H, H, -H], [0.0, 0.0, -1.0]),
        // +X (right)
        v([H, -H, H], [1.0, 0.0, 0.0]),
        v([H, -H, -H], [1.0, 0.0, 0.0]),
        v([H, H, -H], [1.0, 0.0, 0.0]),
        v([H, -H, H], [1.0, 0.0, 0.0]),
        v([H, H, -H], [1.0, 0.0, 0.0]),
        v([H, H, H], [1.0, 0.0, 0.0]),
        // -X (left)
        v([-H, -H, -H], [-1.0, 0.0, 0.0]),
        v([-H, -H, H], [-1.0, 0.0, 0.0]),
        v([-H, H, H], [-1.0, 0.0, 0.0]),
        v([-H, -H, -H], [-1.0, 0.0, 0.0]),
        v([-H, H, H], [-1.0, 0.0, 0.0]),
        v([-H, H, -H], [-1.0, 0.0, 0.0]),
        // +Y (top)
        v([-H, H, H], [0.0, 1.0, 0.0]),
        v([H, H, H], [0.0, 1.0, 0.0]),
        v([H, H, -H], [0.0, 1.0, 0.0]),
        v([-H, H, H], [0.0, 1.0, 0.0]),
        v([H, H, -H], [0.0, 1.0, 0.0]),
        v([-H, H, -H], [0.0, 1.0, 0.0]),
        // -Y (bottom)
        v([-H, -H, -H], [0.0, -1.0, 0.0]),
        v([H, -H, -H], [0.0, -1.0, 0.0]),
        v([H, -H, H], [0.0, -1.0, 0.0]),
        v([-H, -H, -H], [0.0, -1.0, 0.0]),
        v([H, -H, H], [0.0, -1.0, 0.0]),
        v([-H, -H, H], [0.0, -1.0, 0.0]),
    ]
}

fn vec3_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn vec3_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn vec3_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn vec3_norm(a: [f32; 3]) -> [f32; 3] {
    let len = vec3_dot(a, a).sqrt().max(1e-6);
    [a[0] / len, a[1] / len, a[2] / len]
}

fn mat4_mul(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0f32; 4]; 4];
    for c in 0..4 {
        for r in 0..4 {
            out[c][r] =
                a[0][r] * b[c][0] + a[1][r] * b[c][1] + a[2][r] * b[c][2] + a[3][r] * b[c][3];
        }
    }
    out
}

fn look_at_rh(eye: [f32; 3], target: [f32; 3], up: [f32; 3]) -> [[f32; 4]; 4] {
    let f = vec3_norm(vec3_sub(target, eye));
    let s = vec3_norm(vec3_cross(f, up));
    let u = vec3_cross(s, f);
    [
        [s[0], u[0], -f[0], 0.0],
        [s[1], u[1], -f[1], 0.0],
        [s[2], u[2], -f[2], 0.0],
        [-vec3_dot(s, eye), -vec3_dot(u, eye), vec3_dot(f, eye), 1.0],
    ]
}

fn perspective_vk(fov_y_rad: f32, aspect: f32, z_near: f32, z_far: f32) -> [[f32; 4]; 4] {
    let f = 1.0 / (fov_y_rad * 0.5).tan();
    [
        [f / aspect.max(1e-4), 0.0, 0.0, 0.0],
        [0.0, -f, 0.0, 0.0], // Vulkan Y-flip
        [0.0, 0.0, z_far / (z_near - z_far), -1.0],
        [0.0, 0.0, (z_near * z_far) / (z_near - z_far), 0.0],
    ]
}

struct DepthImage {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    format: vk::Format,
}

impl DepthImage {
    fn new(
        instance: &VulkanInstance,
        device: &VulkanDevice,
        extent: vk::Extent2D,
    ) -> PyronResult<Self> {
        let format = vk::Format::D32_SFLOAT;
        let dev = device.handle();

        let img_info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .extent(vk::Extent3D {
                width: extent.width,
                height: extent.height,
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .format(format)
            .tiling(vk::ImageTiling::OPTIMAL)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT)
            .samples(vk::SampleCountFlags::TYPE_1)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);

        let image = unsafe { dev.create_image(&img_info, None) }
            .map_err(|e| PyronError::Internal(format!("create_image (depth) failed: {e}")))?;

        let reqs = unsafe { dev.get_image_memory_requirements(image) };
        let mem_props = unsafe {
            instance
                .handle()
                .get_physical_device_memory_properties(device.physical_device())
        };
        let mut mem_type_idx = None;
        for i in 0..mem_props.memory_type_count {
            let suitable = (reqs.memory_type_bits & (1 << i)) != 0;
            let flags = mem_props.memory_types[i as usize].property_flags;
            if suitable && flags.contains(vk::MemoryPropertyFlags::DEVICE_LOCAL) {
                mem_type_idx = Some(i);
                break;
            }
        }
        let mem_type_idx = mem_type_idx.ok_or_else(|| {
            PyronError::Internal("no DEVICE_LOCAL memory type for depth image".into())
        })?;

        let alloc_info = vk::MemoryAllocateInfo::default()
            .allocation_size(reqs.size)
            .memory_type_index(mem_type_idx);
        let memory = unsafe { dev.allocate_memory(&alloc_info, None) }
            .map_err(|e| PyronError::Internal(format!("allocate_memory (depth) failed: {e}")))?;
        unsafe { dev.bind_image_memory(image, memory, 0) }
            .map_err(|e| PyronError::Internal(format!("bind_image_memory (depth) failed: {e}")))?;

        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::DEPTH,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            });
        let view = unsafe { dev.create_image_view(&view_info, None) }
            .map_err(|e| PyronError::Internal(format!("create_image_view (depth) failed: {e}")))?;

        Ok(Self {
            image,
            memory,
            view,
            format,
        })
    }

    fn destroy(&self, device: &VulkanDevice) {
        let dev = device.handle();
        unsafe {
            dev.destroy_image_view(self.view, None);
            dev.destroy_image(self.image, None);
            dev.free_memory(self.memory, None);
        }
    }
}

struct MeshPipeline3D {
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
}

impl MeshPipeline3D {
    fn new(
        device: &VulkanDevice,
        color_format: vk::Format,
        depth_format: vk::Format,
        vert_spirv: &[u8],
        frag_spirv: &[u8],
    ) -> PyronResult<Self> {
        let dev = device.handle();

        let attachments = [
            vk::AttachmentDescription::default()
                .format(color_format)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
                .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .final_layout(vk::ImageLayout::PRESENT_SRC_KHR),
            vk::AttachmentDescription::default()
                .format(depth_format)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::DONT_CARE)
                .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
                .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL),
        ];

        let color_ref = [vk::AttachmentReference::default()
            .attachment(0)
            .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
        let depth_ref = vk::AttachmentReference::default()
            .attachment(1)
            .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

        let subpass = [vk::SubpassDescription::default()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .color_attachments(&color_ref)
            .depth_stencil_attachment(&depth_ref)];

        let dependency = [vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                    | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
            )
            .dst_stage_mask(
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                    | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
            )
            .dst_access_mask(
                vk::AccessFlags::COLOR_ATTACHMENT_WRITE
                    | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
            )];

        let rp_info = vk::RenderPassCreateInfo::default()
            .attachments(&attachments)
            .subpasses(&subpass)
            .dependencies(&dependency);
        let render_pass = unsafe { dev.create_render_pass(&rp_info, None) }
            .map_err(|e| PyronError::Internal(format!("create_render_pass (3d) failed: {e}")))?;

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

        let binding_desc = [
            vk::VertexInputBindingDescription::default()
                .binding(0)
                .stride(std::mem::size_of::<Vertex3D>() as u32)
                .input_rate(vk::VertexInputRate::VERTEX),
            vk::VertexInputBindingDescription::default()
                .binding(1)
                .stride(std::mem::size_of::<Instance3D>() as u32)
                .input_rate(vk::VertexInputRate::INSTANCE),
        ];

        let attr_desc = [
            vk::VertexInputAttributeDescription::default()
                .binding(0)
                .location(0)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(0),
            vk::VertexInputAttributeDescription::default()
                .binding(0)
                .location(1)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(12),
            vk::VertexInputAttributeDescription::default()
                .binding(1)
                .location(2)
                .format(vk::Format::R32G32B32A32_SFLOAT)
                .offset(0),
            vk::VertexInputAttributeDescription::default()
                .binding(1)
                .location(3)
                .format(vk::Format::R32G32B32A32_SFLOAT)
                .offset(16),
            vk::VertexInputAttributeDescription::default()
                .binding(1)
                .location(4)
                .format(vk::Format::R32G32B32A32_SFLOAT)
                .offset(32),
            vk::VertexInputAttributeDescription::default()
                .binding(1)
                .location(5)
                .format(vk::Format::R32G32B32A32_SFLOAT)
                .offset(48),
            vk::VertexInputAttributeDescription::default()
                .binding(1)
                .location(6)
                .format(vk::Format::R32G32B32A32_SFLOAT)
                .offset(64),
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
            .cull_mode(vk::CullModeFlags::BACK)
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
            .depth_test_enable(true)
            .depth_write_enable(true)
            .depth_compare_op(vk::CompareOp::LESS);

        let blend_attachment = [vk::PipelineColorBlendAttachmentState::default()
            .blend_enable(false)
            .color_write_mask(vk::ColorComponentFlags::RGBA)];
        let color_blend =
            vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend_attachment);

        let push_ranges = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)
            .offset(0)
            .size(std::mem::size_of::<PushConstants3D>() as u32)];
        let layout_info =
            vk::PipelineLayoutCreateInfo::default().push_constant_ranges(&push_ranges);
        let layout = unsafe { dev.create_pipeline_layout(&layout_info, None) }.map_err(|e| {
            PyronError::Internal(format!("create_pipeline_layout (3d) failed: {e}"))
        })?;

        let pipe_info = [vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertex_input)
            .input_assembly_state(&input_assembly)
            .viewport_state(&viewport_state)
            .rasterization_state(&rasterizer)
            .multisample_state(&multisample)
            .depth_stencil_state(&depth_stencil)
            .color_blend_state(&color_blend)
            .dynamic_state(&dynamic_state)
            .layout(layout)
            .render_pass(render_pass)
            .subpass(0)];

        let pipeline =
            unsafe { dev.create_graphics_pipelines(vk::PipelineCache::null(), &pipe_info, None) }
                .map_err(|(_, e)| {
                PyronError::Internal(format!("create_graphics_pipelines (3d) failed: {e}"))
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
        depth: &DepthImage,
    ) -> PyronResult<Vec<vk::Framebuffer>> {
        let extent = swapchain.extent();
        let mut fbs = Vec::with_capacity(swapchain.image_views().len());
        for &view in swapchain.image_views() {
            let attachments = [view, depth.view];
            let fb_info = vk::FramebufferCreateInfo::default()
                .render_pass(self.render_pass)
                .attachments(&attachments)
                .width(extent.width)
                .height(extent.height)
                .layers(1);
            let fb =
                unsafe { device.handle().create_framebuffer(&fb_info, None) }.map_err(|e| {
                    PyronError::Internal(format!("create_framebuffer (3d) failed: {e}"))
                })?;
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

struct Renderer3D {
    swapchain: VulkanSwapchain,
    device: VulkanDevice,
    surface: VulkanSurface,
    instance: VulkanInstance,
    depth: DepthImage,
    pipeline: MeshPipeline3D,
    framebuffers: Vec<vk::Framebuffer>,
    mesh_vb: Option<GpuBuffer>,
    mesh_ib: Option<GpuBuffer>,
    mesh_index_count: u32,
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

impl Renderer3D {
    fn new(
        window: &Window,
        title: &str,
        request_validation: bool,
        vert_spirv: &[u8],
        frag_spirv: &[u8],
        mesh_verts: &[Vertex3D],
        mesh_indices: &[u32],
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
        let depth = DepthImage::new(&instance, &device, swapchain.extent())?;
        if log_on {
            let ext = swapchain.extent();
            println!(
                "INFO: SWAPCHAIN: {}x{} ({:?}, {:?}, depth={:?})",
                ext.width,
                ext.height,
                swapchain.format(),
                swapchain.present_mode(),
                depth.format
            );
        }

        let pipeline = MeshPipeline3D::new(
            &device,
            swapchain.format(),
            depth.format,
            vert_spirv,
            frag_spirv,
        )?;
        let framebuffers = pipeline.create_framebuffers(&device, &swapchain, &depth)?;
        if log_on {
            println!("INFO: PIPELINE: Instanced 3D lit pipeline ready (80 bytes/instance)");
        }

        let mem_tracker = MemoryTracker::new();
        let vb_bytes = unsafe {
            std::slice::from_raw_parts(
                mesh_verts.as_ptr().cast::<u8>(),
                std::mem::size_of_val(mesh_verts),
            )
        };
        let mesh_vb = GpuBuffer::new_host_visible(
            &device,
            vb_bytes.len().max(4) as u64,
            BufferUsage::Vertex,
            &mem_tracker,
        )?;
        if !vb_bytes.is_empty() {
            mesh_vb.upload_bytes(&device, vb_bytes)?;
        }

        let idx_bytes = unsafe {
            std::slice::from_raw_parts(
                mesh_indices.as_ptr().cast::<u8>(),
                std::mem::size_of_val(mesh_indices),
            )
        };
        let mesh_ib = GpuBuffer::new_host_visible(
            &device,
            idx_bytes.len().max(4) as u64,
            BufferUsage::Index,
            &mem_tracker,
        )?;
        if !idx_bytes.is_empty() {
            mesh_ib.upload_bytes(&device, idx_bytes)?;
        }
        let mesh_index_count = mesh_indices.len() as u32;
        if log_on {
            println!(
                "INFO: MESH: Uploaded {} vertices, {} indices ({} tris)",
                mesh_verts.len(),
                mesh_indices.len(),
                mesh_indices.len() / 3
            );
        }

        let ib_bytes = (MAX_INSTANCES_PER_FRAME * std::mem::size_of::<Instance3D>()) as u64;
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
                "INFO: MEMORY: Allocated {}x {} KB mapped 3D instance buffers",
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
            depth,
            pipeline,
            framebuffers,
            mesh_vb: Some(mesh_vb),
            mesh_ib: Some(mesh_ib),
            mesh_index_count,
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
        self.depth.destroy(&self.device);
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
        self.depth = DepthImage::new(&self.instance, &self.device, self.swapchain.extent())?;

        let sem_info = vk::SemaphoreCreateInfo::default();
        while self.render_finished.len() < self.swapchain.image_count() {
            self.render_finished.push(
                unsafe { self.device.handle().create_semaphore(&sem_info, None) }
                    .map_err(|e| PyronError::Internal(format!("create_semaphore failed: {e}")))?,
            );
        }

        self.framebuffers =
            self.pipeline
                .create_framebuffers(&self.device, &self.swapchain, &self.depth)?;
        self.needs_resize = false;
        Ok(true)
    }

    fn draw_frame(&mut self, window: &Window, out: &Frame3DOutput) -> PyronResult<()> {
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

        let inst_count = out.instances.len().min(MAX_INSTANCES_PER_FRAME);
        if inst_count > 0 {
            let ib_bytes = unsafe {
                std::slice::from_raw_parts(
                    out.instances.as_ptr().cast::<u8>(),
                    inst_count * std::mem::size_of::<Instance3D>(),
                )
            };
            self.instance_buffers[frame].upload_bytes(&self.device, ib_bytes)?;
        }

        let extent = self.swapchain.extent();
        let aspect = extent.width as f32 / extent.height.max(1) as f32;
        let view = look_at_rh(out.camera_pos, out.camera_target, [0.0, 1.0, 0.0]);
        let proj = perspective_vk(60.0_f32.to_radians(), aspect, 0.1, 200.0);
        let light = vec3_norm([0.45, 0.85, 0.35]);
        let pc = PushConstants3D {
            view_proj: mat4_mul(proj, view),
            light_dir: [light[0], light[1], light[2], 0.35],
        };
        let pc_bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(
                (&pc as *const PushConstants3D).cast::<u8>(),
                std::mem::size_of::<PushConstants3D>(),
            )
        };

        let cmd = self.command_buffers[frame];
        unsafe {
            dev.reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())
                .map_err(|e| PyronError::Internal(format!("reset_command_buffer failed: {e}")))?;
            dev.begin_command_buffer(cmd, &vk::CommandBufferBeginInfo::default())
                .map_err(|e| PyronError::Internal(format!("begin_command_buffer failed: {e}")))?;

            let clear_vals = [
                vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: out.clear_color,
                    },
                },
                vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                },
            ];
            let rp_begin = vk::RenderPassBeginInfo::default()
                .render_pass(self.pipeline.render_pass)
                .framebuffer(self.framebuffers[image_index as usize])
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent,
                })
                .clear_values(&clear_vals);

            dev.cmd_begin_render_pass(cmd, &rp_begin, vk::SubpassContents::INLINE);
            if inst_count > 0 {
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
                    vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
                    0,
                    pc_bytes,
                );
                if let (Some(mesh_vb), Some(mesh_ib)) = (&self.mesh_vb, &self.mesh_ib) {
                    dev.cmd_bind_vertex_buffers(
                        cmd,
                        0,
                        &[mesh_vb.handle(), self.instance_buffers[frame].handle()],
                        &[0, 0],
                    );
                    dev.cmd_bind_index_buffer(cmd, mesh_ib.handle(), 0, vk::IndexType::UINT32);
                    dev.cmd_draw_indexed(cmd, self.mesh_index_count, inst_count as u32, 0, 0, 0);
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
            if let Some(mesh_vb) = self.mesh_vb.take() {
                mesh_vb.destroy(&self.device, &self.mem_tracker);
            }
            if let Some(mesh_ib) = self.mesh_ib.take() {
                mesh_ib.destroy(&self.device, &self.mem_tracker);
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
        self.depth.destroy(&self.device);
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
        KeyCode::KeyQ => Some("q"),
        KeyCode::KeyE => Some("e"),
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

struct App3DRunner<F>
where
    F: FnMut(f32, u32, u32, &HashSet<&'static str>) -> PyronResult<Frame3DOutput>,
{
    title: String,
    width: u32,
    height: u32,
    max_frames: Option<u64>,
    request_validation: bool,
    vert_spirv: Vec<u8>,
    frag_spirv: Vec<u8>,
    mesh_verts: Vec<Vertex3D>,
    mesh_indices: Vec<u32>,
    callback: F,
    keys_down: HashSet<&'static str>,
    last_frame: Instant,
    render_start: Option<Instant>,
    window: Option<Window>,
    renderer: Option<Renderer3D>,
    result: Option<PyronResult<App3DSummary>>,
}

impl<F> ApplicationHandler for App3DRunner<F>
where
    F: FnMut(f32, u32, u32, &HashSet<&'static str>) -> PyronResult<Frame3DOutput>,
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

        match Renderer3D::new(
            &window,
            &self.title,
            self.request_validation,
            &self.vert_spirv,
            &self.frag_spirv,
            &self.mesh_verts,
            &self.mesh_indices,
        ) {
            Ok(renderer) => {
                if log_info_enabled() {
                    println!(
                        "INFO: WINDOW: [{}] 3D initialized successfully ({}x{})",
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

                    if let Some(new_title) = &output.title {
                        window.set_title(new_title);
                    }
                    if output.should_quit {
                        event_loop.exit();
                        return;
                    }
                    if let Err(err) = renderer.draw_frame(window, &output) {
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
            let summary = App3DSummary {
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

/// Runs a native `winit` + Vulkan 3D instanced cube application loop with depth buffer and lighting.
#[allow(clippy::too_many_arguments)]
pub fn run_vulkan_3d_app<F>(
    title: &str,
    width: u32,
    height: u32,
    vert_spirv: &[u8],
    frag_spirv: &[u8],
    request_validation: bool,
    max_frames: Option<u64>,
    callback: F,
) -> PyronResult<App3DSummary>
where
    F: FnMut(f32, u32, u32, &HashSet<&'static str>) -> PyronResult<Frame3DOutput>,
{
    let cube = unit_cube_vertices();
    let indices: Vec<u32> = (0..CUBE_VERTEX_COUNT).collect();
    run_vulkan_mesh_app(
        title,
        width,
        height,
        vert_spirv,
        frag_spirv,
        &cube,
        &indices,
        request_validation,
        max_frames,
        callback,
    )
}

/// Runs a native `winit` + Vulkan 3D window rendering any indexed triangle mesh (`.glb`/`.gltf`/`.obj`).
#[allow(clippy::too_many_arguments)]
pub fn run_vulkan_mesh_app<F>(
    title: &str,
    width: u32,
    height: u32,
    vert_spirv: &[u8],
    frag_spirv: &[u8],
    mesh_verts: &[Vertex3D],
    mesh_indices: &[u32],
    request_validation: bool,
    max_frames: Option<u64>,
    callback: F,
) -> PyronResult<App3DSummary>
where
    F: FnMut(f32, u32, u32, &HashSet<&'static str>) -> PyronResult<Frame3DOutput>,
{
    let event_loop = EventLoop::new()
        .map_err(|e| PyronError::Internal(format!("failed to create event loop: {e}")))?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut runner = App3DRunner {
        title: title.to_string(),
        width,
        height,
        max_frames,
        request_validation,
        vert_spirv: vert_spirv.to_vec(),
        frag_spirv: frag_spirv.to_vec(),
        mesh_verts: mesh_verts.to_vec(),
        mesh_indices: mesh_indices.to_vec(),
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
            "3D Vulkan window exited without producing a summary".into(),
        ))
    })
}
