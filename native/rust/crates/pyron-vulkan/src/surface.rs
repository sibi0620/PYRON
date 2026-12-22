//! Platform Vulkan surface wrapper built with `ash-window` and `raw-window-handle`.

use ash::khr::surface;
use ash::vk;
use pyron_core::{PyronError, PyronResult};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::instance::VulkanInstance;

/// Owns a `VkSurfaceKHR` and its Khronos surface function loader.
pub struct VulkanSurface {
    loader: surface::Instance,
    surface: vk::SurfaceKHR,
}

impl VulkanSurface {
    /// Creates a Vulkan surface for any window implementing `raw-window-handle` 0.6.
    pub fn new<W>(instance: &VulkanInstance, window: &W) -> PyronResult<Self>
    where
        W: HasDisplayHandle + HasWindowHandle,
    {
        let display_handle = window
            .display_handle()
            .map_err(|e| PyronError::Internal(format!("failed to get display handle: {e}")))?;
        let window_handle = window
            .window_handle()
            .map_err(|e| PyronError::Internal(format!("failed to get window handle: {e}")))?;

        let loader = surface::Instance::new(instance.entry(), instance.handle());
        // SAFETY: Handles come from a live OS window valid during surface creation.
        let surface = unsafe {
            ash_window::create_surface(
                instance.entry(),
                instance.handle(),
                display_handle.as_raw(),
                window_handle.as_raw(),
                None,
            )
        }
        .map_err(|e| PyronError::Internal(format!("failed to create VkSurfaceKHR: {e}")))?;

        Ok(Self { loader, surface })
    }

    pub fn loader(&self) -> &surface::Instance {
        &self.loader
    }

    pub fn handle(&self) -> vk::SurfaceKHR {
        self.surface
    }

    pub fn supports_present(
        &self,
        physical_device: vk::PhysicalDevice,
        queue_family_index: u32,
    ) -> bool {
        // SAFETY: Valid surface and physical device handles.
        unsafe {
            self.loader
                .get_physical_device_surface_support(
                    physical_device,
                    queue_family_index,
                    self.surface,
                )
                .unwrap_or(false)
        }
    }

    pub fn capabilities(
        &self,
        physical_device: vk::PhysicalDevice,
    ) -> PyronResult<vk::SurfaceCapabilitiesKHR> {
        unsafe {
            self.loader
                .get_physical_device_surface_capabilities(physical_device, self.surface)
        }
        .map_err(|e| PyronError::Internal(format!("failed to query surface capabilities: {e}")))
    }

    pub fn formats(
        &self,
        physical_device: vk::PhysicalDevice,
    ) -> PyronResult<Vec<vk::SurfaceFormatKHR>> {
        unsafe {
            self.loader
                .get_physical_device_surface_formats(physical_device, self.surface)
        }
        .map_err(|e| PyronError::Internal(format!("failed to query surface formats: {e}")))
    }

    pub fn present_modes(
        &self,
        physical_device: vk::PhysicalDevice,
    ) -> PyronResult<Vec<vk::PresentModeKHR>> {
        unsafe {
            self.loader
                .get_physical_device_surface_present_modes(physical_device, self.surface)
        }
        .map_err(|e| PyronError::Internal(format!("failed to query present modes: {e}")))
    }
}

impl Drop for VulkanSurface {
    fn drop(&mut self) {
        // SAFETY: Swapchains using this surface must be destroyed first.
        unsafe {
            self.loader.destroy_surface(self.surface, None);
        }
    }
}
