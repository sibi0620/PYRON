//! Vulkan GPU buffer allocation, host-visible upload/readback, and deferred destruction.

use ash::vk;
use pyron_core::{PyronError, PyronResult};

use crate::device::VulkanDevice;
use crate::memory::{find_memory_type, MemoryTracker};

/// Logical purpose of a GPU buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferUsage {
    Vertex,
    Index,
    Uniform,
    Storage,
    Staging,
}

impl BufferUsage {
    pub fn to_vk(self) -> vk::BufferUsageFlags {
        match self {
            Self::Vertex => {
                vk::BufferUsageFlags::VERTEX_BUFFER | vk::BufferUsageFlags::TRANSFER_DST
            }
            Self::Index => vk::BufferUsageFlags::INDEX_BUFFER | vk::BufferUsageFlags::TRANSFER_DST,
            Self::Uniform => {
                vk::BufferUsageFlags::UNIFORM_BUFFER | vk::BufferUsageFlags::TRANSFER_DST
            }
            Self::Storage => {
                vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::TRANSFER_DST
            }
            Self::Staging => {
                vk::BufferUsageFlags::TRANSFER_SRC | vk::BufferUsageFlags::TRANSFER_DST
            }
        }
    }
}

/// Owned Vulkan buffer paired with its backing `VkDeviceMemory`.
pub struct GpuBuffer {
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    size: u64,
    usage: BufferUsage,
    host_visible: bool,
    mapped_ptr: Option<*mut u8>,
}

// SAFETY: Access to `mapped_ptr` is strictly synchronized by owning `&self`/`&mut self`
// and Vulkan frame fences.
unsafe impl Send for GpuBuffer {}

impl GpuBuffer {
    /// Allocates a host-visible, host-coherent GPU buffer suitable for direct CPU upload/readback.
    pub fn new_host_visible(
        device: &VulkanDevice,
        size: u64,
        usage: BufferUsage,
        tracker: &MemoryTracker,
    ) -> PyronResult<Self> {
        Self::new_host_visible_inner(device, size, usage, tracker, false)
    }

    /// Allocates a persistently mapped host-visible GPU buffer to avoid per-frame map/unmap calls.
    pub fn new_host_visible_mapped(
        device: &VulkanDevice,
        size: u64,
        usage: BufferUsage,
        tracker: &MemoryTracker,
    ) -> PyronResult<Self> {
        Self::new_host_visible_inner(device, size, usage, tracker, true)
    }

    fn new_host_visible_inner(
        device: &VulkanDevice,
        size: u64,
        usage: BufferUsage,
        tracker: &MemoryTracker,
        persistent_map: bool,
    ) -> PyronResult<Self> {
        if size == 0 {
            return Err(PyronError::InvalidArgument(
                "GPU buffer size must be greater than zero".into(),
            ));
        }

        let dev = device.handle();
        let buffer_info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(usage.to_vk())
            .sharing_mode(vk::SharingMode::EXCLUSIVE);

        // SAFETY: Valid logical device and buffer create info.
        let buffer = unsafe { dev.create_buffer(&buffer_info, None) }
            .map_err(|e| PyronError::Internal(format!("failed to create VkBuffer: {e}")))?;

        // SAFETY: `buffer` was just created on `dev`.
        let reqs = unsafe { dev.get_buffer_memory_requirements(buffer) };
        let required_flags =
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
        let mem_type = match find_memory_type(
            device.memory_properties(),
            reqs.memory_type_bits,
            required_flags,
        ) {
            Ok(idx) => idx,
            Err(err) => {
                // SAFETY: Clean up the created buffer before returning error.
                unsafe { dev.destroy_buffer(buffer, None) };
                return Err(err);
            }
        };

        let alloc_info = vk::MemoryAllocateInfo::default()
            .allocation_size(reqs.size)
            .memory_type_index(mem_type);

        // SAFETY: Valid allocation size and memory type index from driver requirements.
        let memory = match unsafe { dev.allocate_memory(&alloc_info, None) } {
            Ok(mem) => mem,
            Err(e) => {
                unsafe { dev.destroy_buffer(buffer, None) };
                return Err(PyronError::Internal(format!(
                    "failed to allocate VkDeviceMemory: {e}"
                )));
            }
        };

        // SAFETY: Newly allocated memory satisfies buffer requirements at offset 0.
        if let Err(e) = unsafe { dev.bind_buffer_memory(buffer, memory, 0) } {
            unsafe {
                dev.free_memory(memory, None);
                dev.destroy_buffer(buffer, None);
            }
            return Err(PyronError::Internal(format!(
                "failed to bind VkBuffer memory: {e}"
            )));
        }

        let mapped_ptr = if persistent_map {
            // SAFETY: Memory is host-visible and host-coherent; kept mapped until `destroy()`.
            let ptr = unsafe { dev.map_memory(memory, 0, size, vk::MemoryMapFlags::empty()) }
                .map_err(|e| PyronError::Internal(format!("vkMapMemory failed: {e}")))?;
            Some(ptr.cast::<u8>())
        } else {
            None
        };

        tracker.record_alloc(reqs.size);

        Ok(Self {
            buffer,
            memory,
            size,
            usage,
            host_visible: true,
            mapped_ptr,
        })
    }

    pub fn handle(&self) -> vk::Buffer {
        self.buffer
    }

    pub fn size(&self) -> u64 {
        self.size
    }

    pub fn usage(&self) -> BufferUsage {
        self.usage
    }

    /// Copies `data` into the start of a host-visible buffer.
    pub fn upload_bytes(&self, device: &VulkanDevice, data: &[u8]) -> PyronResult<()> {
        if !self.host_visible {
            return Err(PyronError::InvalidArgument(
                "cannot directly upload to non-host-visible buffer".into(),
            ));
        }
        if data.len() as u64 > self.size {
            return Err(PyronError::InvalidArgument(format!(
                "upload size {} exceeds buffer capacity {}",
                data.len(),
                self.size
            )));
        }
        if data.is_empty() {
            return Ok(());
        }

        if let Some(ptr) = self.mapped_ptr {
            // SAFETY: Buffer is persistently mapped and `data.len() <= self.size`.
            unsafe {
                std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
            }
            return Ok(());
        }

        let dev = device.handle();
        // SAFETY: Buffer memory is host-visible and host-coherent; unmapped before return.
        unsafe {
            let ptr = dev
                .map_memory(
                    self.memory,
                    0,
                    data.len() as u64,
                    vk::MemoryMapFlags::empty(),
                )
                .map_err(|e| PyronError::Internal(format!("vkMapMemory failed: {e}")))?;
            std::ptr::copy_nonoverlapping(data.as_ptr(), ptr.cast::<u8>(), data.len());
            dev.unmap_memory(self.memory);
        }
        Ok(())
    }

    /// Reads `len` bytes from the start of a host-visible buffer.
    pub fn read_bytes(&self, device: &VulkanDevice, len: usize) -> PyronResult<Vec<u8>> {
        if !self.host_visible {
            return Err(PyronError::InvalidArgument(
                "cannot directly read non-host-visible buffer".into(),
            ));
        }
        if len as u64 > self.size {
            return Err(PyronError::InvalidArgument(format!(
                "read length {len} exceeds buffer capacity {}",
                self.size
            )));
        }
        if len == 0 {
            return Ok(Vec::new());
        }

        let mut out = vec![0u8; len];
        let dev = device.handle();
        // SAFETY: Buffer memory is host-visible and host-coherent; unmapped before return.
        unsafe {
            let ptr = dev
                .map_memory(self.memory, 0, len as u64, vk::MemoryMapFlags::empty())
                .map_err(|e| PyronError::Internal(format!("vkMapMemory failed: {e}")))?;
            std::ptr::copy_nonoverlapping(ptr.cast::<u8>(), out.as_mut_ptr(), len);
            dev.unmap_memory(self.memory);
        }
        Ok(out)
    }

    /// Immediately destroys the buffer and frees its backing memory, updating `tracker`.
    pub fn destroy(self, device: &VulkanDevice, tracker: &MemoryTracker) {
        let dev = device.handle();
        // SAFETY: `self` owns both buffer and memory; querying requirements gives allocated size.
        unsafe {
            if self.mapped_ptr.is_some() {
                dev.unmap_memory(self.memory);
            }
            let reqs = dev.get_buffer_memory_requirements(self.buffer);
            dev.destroy_buffer(self.buffer, None);
            dev.free_memory(self.memory, None);
            tracker.record_free(reqs.size);
        }
    }
}

/// Defers GPU buffer destruction until the frame fence where it was retired completes.
#[derive(Default)]
pub struct DeferredDeletionQueue {
    pending_buffers: Vec<(u64, GpuBuffer)>,
}

impl DeferredDeletionQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enqueue_buffer(&mut self, retire_frame: u64, buffer: GpuBuffer) {
        self.pending_buffers.push((retire_frame, buffer));
    }

    /// Destroys every resource retired on or before `completed_frame`.
    pub fn collect_completed(
        &mut self,
        completed_frame: u64,
        device: &VulkanDevice,
        tracker: &MemoryTracker,
    ) -> usize {
        let mut destroyed = 0usize;
        let mut remaining = Vec::with_capacity(self.pending_buffers.len());
        for (frame, buf) in self.pending_buffers.drain(..) {
            if frame <= completed_frame {
                buf.destroy(device, tracker);
                destroyed += 1;
            } else {
                remaining.push((frame, buf));
            }
        }
        self.pending_buffers = remaining;
        destroyed
    }

    /// Destroys all pending resources unconditionally (used during shutdown after `wait_idle`).
    pub fn flush_all(&mut self, device: &VulkanDevice, tracker: &MemoryTracker) -> usize {
        let count = self.pending_buffers.len();
        for (_, buf) in self.pending_buffers.drain(..) {
            buf.destroy(device, tracker);
        }
        count
    }

    pub fn pending_count(&self) -> usize {
        self.pending_buffers.len()
    }
}
