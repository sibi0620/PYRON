//! PYRON reusable renderer architecture (frame scheduler, resource manager, pipeline cache,
//! render graph, PBR material descriptors, and post-process config).

pub mod frame;
pub mod material;
pub mod pipeline_cache;
pub mod render_graph;
pub mod resources;

pub use frame::FrameScheduler;
pub use material::{PbrMaterial, PostProcessConfig};
pub use pipeline_cache::{PipelineCache, PipelineKey};
pub use render_graph::{RenderGraph, RenderPassNode};
pub use resources::{
    BufferDescriptor, RenderResourceManager, RenderTargetDescriptor, ShaderDescriptor,
    TextureDescriptor, TextureFormat,
};
