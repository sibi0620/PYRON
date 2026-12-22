//! Vulkan GPU texture upload (`VkImage`, staging buffer, layout barriers, view, sampler).

use ash::vk;
use pyron_core::{PyronError, PyronResult};

use crate::buffer::{BufferUsage, GpuBuffer};
use crate::device::VulkanDevice;
use crate::instance::VulkanInstance;
use crate::memory::{find_memory_type, MemoryTracker};

/// Summary returned by [`probe_vulkan_texture`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureProbeResult {
    pub width: u32,
    pub height: u32,
    pub bytes_uploaded: usize,
    pub live_allocations_after_cleanup: usize,
    pub live_bytes_after_cleanup: u64,
    pub upload_ok: bool,
}

/// Owned GPU 2D RGBA8 texture with image view and linear sampler.
pub struct GpuTexture {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    sampler: vk::Sampler,
    width: u32,
    height: u32,
}

impl GpuTexture {
    /// Creates a `DEVICE_LOCAL` RGBA8 texture and uploads pixel data via a staging buffer.
    pub fn from_rgba8(
        instance: &VulkanInstance,
        device: &VulkanDevice,
        width: u32,
        height: u32,
        rgba8: &[u8],
        tracker: &MemoryTracker,
    ) -> PyronResult<Self> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| PyronError::InvalidArgument("texture dimensions overflow".into()))?;
        if width == 0 || height == 0 || rgba8.len() != expected {
            return Err(PyronError::InvalidArgument(format!(
                "invalid RGBA8 texture data: expected {expected} bytes for {width}x{height}, got {}",
                rgba8.len()
            )));
        }

        let dev = device.handle();
        let format = vk::Format::R8G8B8A8_UNORM;

        let staging =
            GpuBuffer::new_host_visible(device, rgba8.len() as u64, BufferUsage::Staging, tracker)?;
        staging.upload_bytes(device, rgba8)?;

        let img_info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .extent(vk::Extent3D {
                width,
                height,
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .format(format)
            .tiling(vk::ImageTiling::OPTIMAL)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .samples(vk::SampleCountFlags::TYPE_1);

        let image = unsafe { dev.create_image(&img_info, None) }
            .map_err(|e| PyronError::Internal(format!("create_image (texture) failed: {e}")))?;

        let reqs = unsafe { dev.get_image_memory_requirements(image) };
        let mem_props = unsafe {
            instance
                .handle()
                .get_physical_device_memory_properties(device.physical_device())
        };
        let mem_type = find_memory_type(
            &mem_props,
            reqs.memory_type_bits,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )?;

        let alloc_info = vk::MemoryAllocateInfo::default()
            .allocation_size(reqs.size)
            .memory_type_index(mem_type);
        let memory = unsafe { dev.allocate_memory(&alloc_info, None) }.map_err(|e| {
            unsafe { dev.destroy_image(image, None) };
            PyronError::Internal(format!("allocate_memory (texture) failed: {e}"))
        })?;
        unsafe { dev.bind_image_memory(image, memory, 0) }.map_err(|e| {
            unsafe {
                dev.destroy_image(image, None);
                dev.free_memory(memory, None);
            }
            PyronError::Internal(format!("bind_image_memory (texture) failed: {e}"))
        })?;
        tracker.record_alloc(reqs.size);

        let pool_info = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::TRANSIENT)
            .queue_family_index(device.info().graphics_queue_family);
        let pool = unsafe { dev.create_command_pool(&pool_info, None) }
            .map_err(|e| PyronError::Internal(format!("create_command_pool failed: {e}")))?;

        let cmd_alloc = vk::CommandBufferAllocateInfo::default()
            .command_pool(pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);
        let cmd = unsafe { dev.allocate_command_buffers(&cmd_alloc) }
            .map_err(|e| PyronError::Internal(format!("allocate_command_buffers failed: {e}")))?[0];

        unsafe {
            dev.begin_command_buffer(
                cmd,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )
            .map_err(|e| PyronError::Internal(format!("begin_command_buffer failed: {e}")))?;

            let subresource = vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            };

            let to_dst = vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(image)
                .subresource_range(subresource)
                .src_access_mask(vk::AccessFlags::empty())
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
            dev.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[to_dst],
            );

            let region = vk::BufferImageCopy::default()
                .buffer_offset(0)
                .buffer_row_length(0)
                .buffer_image_height(0)
                .image_subresource(vk::ImageSubresourceLayers {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    mip_level: 0,
                    base_array_layer: 0,
                    layer_count: 1,
                })
                .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
                .image_extent(vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                });
            dev.cmd_copy_buffer_to_image(
                cmd,
                staging.handle(),
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[region],
            );

            let to_read = vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(image)
                .subresource_range(subresource)
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::SHADER_READ);
            dev.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[to_read],
            );

            dev.end_command_buffer(cmd)
                .map_err(|e| PyronError::Internal(format!("end_command_buffer failed: {e}")))?;

            let cmd_bufs = [cmd];
            let submit = [vk::SubmitInfo::default().command_buffers(&cmd_bufs)];
            dev.queue_submit(device.graphics_queue(), &submit, vk::Fence::null())
                .map_err(|e| PyronError::Internal(format!("queue_submit (texture) failed: {e}")))?;
            dev.queue_wait_idle(device.graphics_queue()).map_err(|e| {
                PyronError::Internal(format!("queue_wait_idle (texture) failed: {e}"))
            })?;
            dev.destroy_command_pool(pool, None);
        }

        staging.destroy(device, tracker);

        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            });
        let view = unsafe { dev.create_image_view(&view_info, None) }
            .map_err(|e| PyronError::Internal(format!("create_image_view failed: {e}")))?;

        let sampler_info = vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .address_mode_u(vk::SamplerAddressMode::REPEAT)
            .address_mode_v(vk::SamplerAddressMode::REPEAT)
            .address_mode_w(vk::SamplerAddressMode::REPEAT)
            .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
            .max_lod(1.0);
        let sampler = unsafe { dev.create_sampler(&sampler_info, None) }
            .map_err(|e| PyronError::Internal(format!("create_sampler failed: {e}")))?;

        Ok(Self {
            image,
            memory,
            view,
            sampler,
            width,
            height,
        })
    }

    pub fn image(&self) -> vk::Image {
        self.image
    }

    pub fn view(&self) -> vk::ImageView {
        self.view
    }

    pub fn sampler(&self) -> vk::Sampler {
        self.sampler
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Destroys sampler, view, image, and backing memory, updating `tracker`.
    pub fn destroy(self, device: &VulkanDevice, tracker: &MemoryTracker) {
        let dev = device.handle();
        unsafe {
            let reqs = dev.get_image_memory_requirements(self.image);
            dev.destroy_sampler(self.sampler, None);
            dev.destroy_image_view(self.view, None);
            dev.destroy_image(self.image, None);
            dev.free_memory(self.memory, None);
            tracker.record_free(reqs.size);
        }
    }
}

/// Uploads an RGBA8 image into a real Vulkan `VkImage` + `VkSampler` and verifies zero-leak cleanup.
pub fn probe_vulkan_texture(
    width: u32,
    height: u32,
    rgba8: &[u8],
    request_validation: bool,
) -> PyronResult<TextureProbeResult> {
    let ctx = crate::VulkanContext::new("PYRON Texture Probe", request_validation)?;
    let tracker = MemoryTracker::new();
    let tex = GpuTexture::from_rgba8(ctx.instance(), ctx.device(), width, height, rgba8, &tracker)?;
    let dims = tex.dimensions();
    tex.destroy(ctx.device(), &tracker);

    Ok(TextureProbeResult {
        width: dims.0,
        height: dims.1,
        bytes_uploaded: rgba8.len(),
        live_allocations_after_cleanup: tracker.live_allocations(),
        live_bytes_after_cleanup: tracker.live_bytes(),
        upload_ok: dims == (width, height)
            && tracker.live_allocations() == 0
            && tracker.live_bytes() == 0,
    })
}
