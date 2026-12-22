//! Swapchain creation, image views, format/present-mode selection, and recreation.

use ash::khr::swapchain;
use ash::vk;
use pyron_core::{PyronError, PyronResult};

use crate::device::VulkanDevice;
use crate::instance::VulkanInstance;
use crate::surface::VulkanSurface;

/// Owns a `VkSwapchainKHR`, its images, and corresponding color `VkImageView`s.
pub struct VulkanSwapchain {
    loader: swapchain::Device,
    swapchain: vk::SwapchainKHR,
    format: vk::Format,
    present_mode: vk::PresentModeKHR,
    extent: vk::Extent2D,
    images: Vec<vk::Image>,
    image_views: Vec<vk::ImageView>,
}

impl VulkanSwapchain {
    pub fn new(
        instance: &VulkanInstance,
        device: &VulkanDevice,
        surface: &VulkanSurface,
        desired_width: u32,
        desired_height: u32,
        prefer_mailbox: bool,
        old_swapchain: Option<vk::SwapchainKHR>,
    ) -> PyronResult<Self> {
        let pd = device.physical_device();
        let caps = surface.capabilities(pd)?;
        let formats = surface.formats(pd)?;
        let present_modes = surface.present_modes(pd)?;

        let surface_format = choose_surface_format(&formats)?;
        let present_mode = choose_present_mode(&present_modes, prefer_mailbox);
        let extent = choose_extent(&caps, desired_width, desired_height);

        let mut image_count = caps.min_image_count.saturating_add(1);
        if caps.max_image_count > 0 && image_count > caps.max_image_count {
            image_count = caps.max_image_count;
        }

        let graphics_family = device.info().graphics_queue_family;
        let present_family = device.present_queue_family();
        let queue_family_indices = [graphics_family, present_family];

        let (sharing_mode, indices_slice): (vk::SharingMode, &[u32]) =
            if graphics_family != present_family {
                (vk::SharingMode::CONCURRENT, &queue_family_indices)
            } else {
                (vk::SharingMode::EXCLUSIVE, &[])
            };

        let create_info = vk::SwapchainCreateInfoKHR::default()
            .surface(surface.handle())
            .min_image_count(image_count)
            .image_format(surface_format.format)
            .image_color_space(surface_format.color_space)
            .image_extent(extent)
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .image_sharing_mode(sharing_mode)
            .queue_family_indices(indices_slice)
            .pre_transform(caps.current_transform)
            .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
            .present_mode(present_mode)
            .clipped(true)
            .old_swapchain(old_swapchain.unwrap_or(vk::SwapchainKHR::null()));

        let loader = swapchain::Device::new(instance.handle(), device.handle());
        // SAFETY: Valid device, surface, and swapchain creation parameters.
        let swapchain_handle = unsafe { loader.create_swapchain(&create_info, None) }
            .map_err(|e| PyronError::Internal(format!("failed to create VkSwapchainKHR: {e}")))?;

        let images = unsafe { loader.get_swapchain_images(swapchain_handle) }
            .map_err(|e| PyronError::Internal(format!("failed to get swapchain images: {e}")))?;

        let mut image_views = Vec::with_capacity(images.len());
        for &image in &images {
            let view_info = vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(surface_format.format)
                .subresource_range(vk::ImageSubresourceRange {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    base_mip_level: 0,
                    level_count: 1,
                    base_array_layer: 0,
                    layer_count: 1,
                });
            let view = unsafe { device.handle().create_image_view(&view_info, None) }
                .map_err(|e| PyronError::Internal(format!("failed to create image view: {e}")))?;
            image_views.push(view);
        }

        Ok(Self {
            loader,
            swapchain: swapchain_handle,
            format: surface_format.format,
            present_mode,
            extent,
            images,
            image_views,
        })
    }

    pub fn loader(&self) -> &swapchain::Device {
        &self.loader
    }

    pub fn handle(&self) -> vk::SwapchainKHR {
        self.swapchain
    }

    pub fn format(&self) -> vk::Format {
        self.format
    }

    pub fn present_mode(&self) -> vk::PresentModeKHR {
        self.present_mode
    }

    pub fn extent(&self) -> vk::Extent2D {
        self.extent
    }

    pub fn image_count(&self) -> usize {
        self.images.len()
    }

    pub fn image_views(&self) -> &[vk::ImageView] {
        &self.image_views
    }

    /// Explicitly destroys image views and swapchain handle (after `device_wait_idle`).
    pub fn destroy(&mut self, device: &VulkanDevice) {
        // SAFETY: Caller guarantees GPU is idle or no longer referencing this swapchain.
        unsafe {
            for view in self.image_views.drain(..) {
                device.handle().destroy_image_view(view, None);
            }
            if self.swapchain != vk::SwapchainKHR::null() {
                self.loader.destroy_swapchain(self.swapchain, None);
                self.swapchain = vk::SwapchainKHR::null();
            }
        }
    }
}

fn choose_surface_format(formats: &[vk::SurfaceFormatKHR]) -> PyronResult<vk::SurfaceFormatKHR> {
    if formats.is_empty() {
        return Err(PyronError::Internal(
            "Vulkan surface reports no supported formats".into(),
        ));
    }
    Ok(formats
        .iter()
        .copied()
        .find(|f| {
            f.format == vk::Format::B8G8R8A8_UNORM
                && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
        })
        .or_else(|| {
            formats.iter().copied().find(|f| {
                f.format == vk::Format::B8G8R8A8_SRGB
                    && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
            })
        })
        .unwrap_or(formats[0]))
}

fn choose_present_mode(modes: &[vk::PresentModeKHR], prefer_mailbox: bool) -> vk::PresentModeKHR {
    if prefer_mailbox {
        if modes.contains(&vk::PresentModeKHR::MAILBOX) {
            return vk::PresentModeKHR::MAILBOX;
        }
        if modes.contains(&vk::PresentModeKHR::IMMEDIATE) {
            return vk::PresentModeKHR::IMMEDIATE;
        }
    }
    // FIFO is guaranteed by the Vulkan specification.
    vk::PresentModeKHR::FIFO
}

fn choose_extent(caps: &vk::SurfaceCapabilitiesKHR, width: u32, height: u32) -> vk::Extent2D {
    if caps.current_extent.width != u32::MAX {
        caps.current_extent
    } else {
        vk::Extent2D {
            width: width.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
            height: height.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
        }
    }
}
