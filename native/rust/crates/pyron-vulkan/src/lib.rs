//! PYRON Vulkan 1.3+ backend foundation powered by `ash`.

pub mod buffer;
pub mod builtin_font;
pub mod device;
pub mod instance;
pub mod memory;
pub mod pipeline;
pub mod presentation;
pub mod renderer2d;
pub mod renderer3d;
pub mod shader;
pub mod sprite_pipeline;
pub mod surface;
pub mod swapchain;
pub mod text_pipeline;
pub mod texture;

pub use buffer::{BufferUsage, DeferredDeletionQueue, GpuBuffer};
pub use device::{VulkanDevice, VulkanDeviceInfo};
pub use instance::{VulkanInstance, VALIDATION_LAYER_NAME};
pub use memory::{find_memory_type, MemoryTracker};
pub use pipeline::TrianglePipeline;
pub use presentation::{run_triangle_window, PresentationSummary};
pub use renderer2d::{run_vulkan_2d_app, App2DSummary, Frame2DOutput, InteractiveWindow2D, Rect2D};
pub use renderer3d::{
    run_vulkan_3d_app, run_vulkan_mesh_app, App3DSummary, Frame3DOutput, Instance3D, Vertex3D,
};
pub use shader::{
    validate_spirv_bytes, MESH_FRAG_SPV, MESH_VERT_SPV, QUAD_FRAG_SPV, QUAD_VERT_SPV, SPIRV_MAGIC,
    SPRITE_FRAG_SPV, TEXT_FRAG_SPV, TEXT_VERT_SPV, TRIANGLE_FRAG_SPV, TRIANGLE_VERT_SPV,
};
pub use sprite_pipeline::SpritePipeline;
pub use surface::VulkanSurface;
pub use swapchain::VulkanSwapchain;
pub use text_pipeline::{GlyphInstance, TextPipeline};
pub use texture::{probe_vulkan_texture, GpuTexture, TextureProbeResult};

use pyron_core::PyronResult;

/// Summary of a GPU buffer allocation, upload, readback, and deferred-deletion verification run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferProbeResult {
    pub bytes_verified: usize,
    pub live_allocations_after_cleanup: usize,
    pub live_bytes_after_cleanup: u64,
    pub total_allocations: u64,
    pub roundtrip_ok: bool,
}

/// Owns a Vulkan instance and selected logical device (drop order guaranteed).
pub struct VulkanContext {
    // Field declaration order matters: Rust drops `device` before `instance`.
    device: VulkanDevice,
    instance: VulkanInstance,
}

impl VulkanContext {
    /// Initializes Vulkan, optionally enabling `VK_LAYER_KHRONOS_validation` if installed.
    pub fn new(app_name: &str, request_validation: bool) -> PyronResult<Self> {
        let instance = VulkanInstance::new(app_name, request_validation)?;
        let device = VulkanDevice::pick_best(&instance)?;
        Ok(Self { device, instance })
    }

    pub fn instance(&self) -> &VulkanInstance {
        &self.instance
    }

    pub fn device(&self) -> &VulkanDevice {
        &self.device
    }

    pub fn info(&self) -> &VulkanDeviceInfo {
        self.device.info()
    }
}

/// Convenience probe that initializes Vulkan, captures GPU capabilities, and shuts down cleanly.
pub fn probe_vulkan(request_validation: bool) -> PyronResult<VulkanDeviceInfo> {
    let ctx = VulkanContext::new("PYRON Probe", request_validation)?;
    Ok(ctx.info().clone())
}

/// Allocates a real GPU buffer, uploads bytes, reads them back, defers destruction, and checks for leaks.
pub fn probe_vulkan_buffers(
    payload: &[u8],
    request_validation: bool,
) -> PyronResult<BufferProbeResult> {
    let ctx = VulkanContext::new("PYRON Buffer Probe", request_validation)?;
    let tracker = MemoryTracker::new();
    let mut deletions = DeferredDeletionQueue::new();

    let buf = GpuBuffer::new_host_visible(
        ctx.device(),
        payload.len().max(1) as u64,
        BufferUsage::Storage,
        &tracker,
    )?;
    buf.upload_bytes(ctx.device(), payload)?;
    let readback = buf.read_bytes(ctx.device(), payload.len())?;
    let roundtrip_ok = readback == payload;

    deletions.enqueue_buffer(1, buf);
    assert_eq!(deletions.collect_completed(0, ctx.device(), &tracker), 0);
    let _ = deletions.collect_completed(1, ctx.device(), &tracker);

    Ok(BufferProbeResult {
        bytes_verified: payload.len(),
        live_allocations_after_cleanup: tracker.live_allocations(),
        live_bytes_after_cleanup: tracker.live_bytes(),
        total_allocations: tracker.total_allocations(),
        roundtrip_ok,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_vulkan_and_reports_gpu_info() {
        let info = probe_vulkan(cfg!(debug_assertions)).expect("Vulkan should initialize on host");
        assert!(!info.device_name.is_empty());
        assert!(info.api_version.0 >= 1);
    }

    #[test]
    fn loads_compiled_triangle_shaders_when_present() {
        let vert_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../shaders/compiled/triangle.vert.spv"
        );
        let frag_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../shaders/compiled/triangle.frag.spv"
        );
        if let (Ok(vert), Ok(frag)) = (std::fs::read(vert_path), std::fs::read(frag_path)) {
            let ctx = VulkanContext::new("PYRON Shader Test", cfg!(debug_assertions)).unwrap();
            let vm = ctx.device().create_shader_module(&vert).unwrap();
            let fm = ctx.device().create_shader_module(&frag).unwrap();
            ctx.device().destroy_shader_module(vm);
            ctx.device().destroy_shader_module(fm);
        }
    }

    #[test]
    fn buffer_upload_readback_and_deferred_deletion_no_leaks() {
        let payload: Vec<u8> = (0..1024u32).map(|i| (i % 251) as u8).collect();
        let res = probe_vulkan_buffers(&payload, cfg!(debug_assertions)).unwrap();
        assert!(res.roundtrip_ok);
        assert_eq!(res.bytes_verified, payload.len());
        assert_eq!(res.total_allocations, 1);
        assert_eq!(res.live_allocations_after_cleanup, 0);
        assert_eq!(res.live_bytes_after_cleanup, 0);
    }
}
