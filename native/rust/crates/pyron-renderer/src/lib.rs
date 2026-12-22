//! PYRON advanced rendering architecture (render graph, PBR descriptors, post-processing).

pub mod material;
pub mod render_graph;

pub use material::{PbrMaterial, PostProcessConfig};
pub use render_graph::{RenderGraph, RenderPassNode};
