//! Vulkan memory type selection and allocation tracking.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use ash::vk;
use pyron_core::{PyronError, PyronResult};

/// Tracks live GPU memory allocations and bytes to catch leaks early.
#[derive(Debug, Default)]
pub struct MemoryTracker {
    live_allocations: AtomicUsize,
    live_bytes: AtomicU64,
    total_allocations: AtomicU64,
}

impl MemoryTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_alloc(&self, bytes: u64) {
        self.live_allocations.fetch_add(1, Ordering::Relaxed);
        self.live_bytes.fetch_add(bytes, Ordering::Relaxed);
        self.total_allocations.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_free(&self, bytes: u64) {
        self.live_allocations.fetch_sub(1, Ordering::Relaxed);
        self.live_bytes.fetch_sub(bytes, Ordering::Relaxed);
    }

    pub fn live_allocations(&self) -> usize {
        self.live_allocations.load(Ordering::Relaxed)
    }

    pub fn live_bytes(&self) -> u64 {
        self.live_bytes.load(Ordering::Relaxed)
    }

    pub fn total_allocations(&self) -> u64 {
        self.total_allocations.load(Ordering::Relaxed)
    }
}

/// Finds a Vulkan memory type index matching `type_filter` and required `properties`.
pub fn find_memory_type(
    mem_props: &vk::PhysicalDeviceMemoryProperties,
    type_filter: u32,
    required: vk::MemoryPropertyFlags,
) -> PyronResult<u32> {
    for idx in 0..mem_props.memory_type_count {
        let supported_bit = (type_filter & (1 << idx)) != 0;
        let has_props = mem_props.memory_types[idx as usize]
            .property_flags
            .contains(required);
        if supported_bit && has_props {
            return Ok(idx);
        }
    }
    Err(PyronError::NotFound(format!(
        "no Vulkan memory type matches filter {type_filter:#x} and flags {required:?}"
    )))
}
