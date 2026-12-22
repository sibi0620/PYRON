//! Unified renderer resource descriptors and generational lifetime manager.

use pyron_core::{HandleArena, PyronResult, ResourceHandle};

pub const KIND_BUFFER: u16 = 1;
pub const KIND_TEXTURE: u16 = 2;
pub const KIND_SHADER: u16 = 3;
pub const KIND_RENDER_TARGET: u16 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureFormat {
    Rgba8Srgb,
    Rgba8Unorm,
    Bgra8Srgb,
    Depth32Float,
    Depth24Stencil8,
    Rgba16Float,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferDescriptor {
    pub label: String,
    pub size_bytes: u64,
    pub dynamic: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureDescriptor {
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub mip_levels: u32,
    pub samples: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderDescriptor {
    pub label: String,
    pub entry_point: String,
    pub spirv_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderTargetDescriptor {
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub color_format: TextureFormat,
    pub depth_format: Option<TextureFormat>,
    pub offscreen: bool,
}

/// Manages renderer-level GPU resource handles with generational lifetime tracking.
#[derive(Debug)]
pub struct RenderResourceManager {
    buffers: HandleArena<BufferDescriptor>,
    textures: HandleArena<TextureDescriptor>,
    shaders: HandleArena<ShaderDescriptor>,
    render_targets: HandleArena<RenderTargetDescriptor>,
}

impl Default for RenderResourceManager {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderResourceManager {
    pub fn new() -> Self {
        Self {
            buffers: HandleArena::new(KIND_BUFFER),
            textures: HandleArena::new(KIND_TEXTURE),
            shaders: HandleArena::new(KIND_SHADER),
            render_targets: HandleArena::new(KIND_RENDER_TARGET),
        }
    }

    pub fn create_buffer(&mut self, desc: BufferDescriptor) -> PyronResult<ResourceHandle> {
        self.buffers.insert(desc)
    }

    pub fn create_texture(&mut self, desc: TextureDescriptor) -> PyronResult<ResourceHandle> {
        self.textures.insert(desc)
    }

    pub fn create_shader(&mut self, desc: ShaderDescriptor) -> PyronResult<ResourceHandle> {
        self.shaders.insert(desc)
    }

    pub fn create_render_target(
        &mut self,
        desc: RenderTargetDescriptor,
    ) -> PyronResult<ResourceHandle> {
        self.render_targets.insert(desc)
    }

    pub fn get_texture(&self, handle: ResourceHandle) -> PyronResult<&TextureDescriptor> {
        self.textures.get(handle)
    }

    pub fn get_render_target(
        &self,
        handle: ResourceHandle,
    ) -> PyronResult<&RenderTargetDescriptor> {
        self.render_targets.get(handle)
    }

    pub fn destroy_buffer(&mut self, handle: ResourceHandle) -> PyronResult<BufferDescriptor> {
        self.buffers.remove(handle)
    }

    pub fn destroy_texture(&mut self, handle: ResourceHandle) -> PyronResult<TextureDescriptor> {
        self.textures.remove(handle)
    }

    pub fn live_counts(&self) -> (usize, usize, usize, usize) {
        (
            self.buffers.len(),
            self.textures.len(),
            self.shaders.len(),
            self.render_targets.len(),
        )
    }

    pub fn clear(&mut self) {
        self.buffers.clear();
        self.textures.clear();
        self.shaders.clear();
        self.render_targets.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manages_resource_lifetimes_across_kinds() {
        let mut mgr = RenderResourceManager::new();
        let tex = mgr
            .create_texture(TextureDescriptor {
                label: "albedo".into(),
                width: 512,
                height: 512,
                format: TextureFormat::Rgba8Srgb,
                mip_levels: 1,
                samples: 1,
            })
            .unwrap();
        let rt = mgr
            .create_render_target(RenderTargetDescriptor {
                label: "offscreen_hdr".into(),
                width: 1280,
                height: 720,
                color_format: TextureFormat::Rgba16Float,
                depth_format: Some(TextureFormat::Depth32Float),
                offscreen: true,
            })
            .unwrap();

        assert_eq!(mgr.live_counts(), (0, 1, 0, 1));
        assert!(mgr.get_render_target(rt).unwrap().offscreen);
        mgr.destroy_texture(tex).unwrap();
        assert!(mgr.get_texture(tex).is_err());
        mgr.clear();
        assert_eq!(mgr.live_counts(), (0, 0, 0, 0));
    }
}
