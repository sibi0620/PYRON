//! Physical device scoring, capability detection, and logical device creation.

use std::ffi::CStr;

use ash::{khr::swapchain, vk, Device};
use pyron_core::{PyronError, PyronResult};

use crate::instance::VulkanInstance;
use crate::surface::VulkanSurface;

/// Detected capabilities and metadata for a Vulkan physical device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VulkanDeviceInfo {
    pub device_name: String,
    pub device_type: String,
    pub api_version: (u32, u32, u32),
    pub graphics_queue_family: u32,
    pub compute_queue_family: Option<u32>,
    pub transfer_queue_family: Option<u32>,
    pub supports_dynamic_rendering: bool,
    pub supports_synchronization2: bool,
    pub supports_timeline_semaphores: bool,
    pub supports_descriptor_indexing: bool,
    pub validation_enabled: bool,
}

/// Owns a logical `VkDevice`, graphics & present queues, and detected capabilities.
pub struct VulkanDevice {
    device: Device,
    physical_device: vk::PhysicalDevice,
    graphics_queue: vk::Queue,
    present_queue: vk::Queue,
    present_queue_family: u32,
    memory_properties: vk::PhysicalDeviceMemoryProperties,
    info: VulkanDeviceInfo,
}

impl VulkanDevice {
    /// Selects the best available Vulkan physical device for headless compute/buffer tasks.
    pub fn pick_best(instance: &VulkanInstance) -> PyronResult<Self> {
        Self::pick_internal(instance, None)
    }

    /// Selects the best GPU compatible with `surface` and enables `VK_KHR_swapchain`.
    pub fn pick_best_for_surface(
        instance: &VulkanInstance,
        surface: &VulkanSurface,
    ) -> PyronResult<Self> {
        Self::pick_internal(instance, Some(surface))
    }

    fn pick_internal(
        instance: &VulkanInstance,
        surface: Option<&VulkanSurface>,
    ) -> PyronResult<Self> {
        let vk_inst = instance.handle();
        // SAFETY: Valid `VkInstance` handle.
        let physical_devices = unsafe { vk_inst.enumerate_physical_devices() }
            .map_err(|e| PyronError::Internal(format!("failed to enumerate GPUs: {e}")))?;

        if physical_devices.is_empty() {
            return Err(PyronError::NotFound("no Vulkan-capable GPU found".into()));
        }

        let mut best: Option<(u32, vk::PhysicalDevice, u32, VulkanDeviceInfo)> = None;

        for pd in physical_devices {
            let (score, present_family, info) = evaluate_device(instance, pd, surface);
            if let (Some(present_family), Some(info)) = (present_family, info) {
                let is_better = match &best {
                    None => true,
                    Some((best_score, _, _, _)) => score > *best_score,
                };
                if is_better {
                    best = Some((score, pd, present_family, info));
                }
            }
        }

        let (_, physical_device, present_queue_family, info) = best.ok_or_else(|| {
            PyronError::NotFound("no suitable Vulkan GPU with required queue support found".into())
        })?;

        let priorities = [1.0_f32];
        let mut queue_infos = vec![vk::DeviceQueueCreateInfo::default()
            .queue_family_index(info.graphics_queue_family)
            .queue_priorities(&priorities)];
        if present_queue_family != info.graphics_queue_family {
            queue_infos.push(
                vk::DeviceQueueCreateInfo::default()
                    .queue_family_index(present_queue_family)
                    .queue_priorities(&priorities),
            );
        }

        let swapchain_ext = swapchain::NAME;
        let enabled_extensions = if surface.is_some() {
            vec![swapchain_ext.as_ptr()]
        } else {
            Vec::new()
        };

        let create_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queue_infos)
            .enabled_extension_names(&enabled_extensions);

        // SAFETY: `physical_device`, `queue_infos`, and extensions are valid for device creation.
        let device = unsafe { vk_inst.create_device(physical_device, &create_info, None) }
            .map_err(|e| PyronError::Internal(format!("failed to create VkDevice: {e}")))?;

        // SAFETY: Queue index 0 exists in each requested queue family.
        let graphics_queue = unsafe { device.get_device_queue(info.graphics_queue_family, 0) };
        let present_queue = unsafe { device.get_device_queue(present_queue_family, 0) };
        let memory_properties =
            unsafe { vk_inst.get_physical_device_memory_properties(physical_device) };

        Ok(Self {
            device,
            physical_device,
            graphics_queue,
            present_queue,
            present_queue_family,
            memory_properties,
            info,
        })
    }

    pub fn handle(&self) -> &Device {
        &self.device
    }

    pub fn physical_device(&self) -> vk::PhysicalDevice {
        self.physical_device
    }

    pub fn graphics_queue(&self) -> vk::Queue {
        self.graphics_queue
    }

    pub fn present_queue(&self) -> vk::Queue {
        self.present_queue
    }

    pub fn present_queue_family(&self) -> u32 {
        self.present_queue_family
    }

    pub fn memory_properties(&self) -> &vk::PhysicalDeviceMemoryProperties {
        &self.memory_properties
    }

    pub fn info(&self) -> &VulkanDeviceInfo {
        &self.info
    }

    /// Creates a `VkShaderModule` from validated SPIR-V bytes.
    pub fn create_shader_module(&self, spirv_bytes: &[u8]) -> PyronResult<vk::ShaderModule> {
        let words = crate::shader::validate_spirv_bytes(spirv_bytes)?;
        let create_info = vk::ShaderModuleCreateInfo::default().code(&words);
        // SAFETY: `words` is a valid, aligned SPIR-V slice alive for this call.
        unsafe { self.device.create_shader_module(&create_info, None) }
            .map_err(|e| PyronError::Internal(format!("failed to create VkShaderModule: {e}")))
    }

    /// Destroys a `VkShaderModule` owned by this logical device.
    pub fn destroy_shader_module(&self, module: vk::ShaderModule) {
        // SAFETY: Caller transfers ownership of a valid shader module from this device.
        unsafe { self.device.destroy_shader_module(module, None) };
    }
}

impl Drop for VulkanDevice {
    fn drop(&mut self) {
        // SAFETY: Wait for pending GPU work before destroying the logical device.
        unsafe {
            let _ = self.device.device_wait_idle();
            self.device.destroy_device(None);
        }
    }
}

fn supports_extension(instance: &VulkanInstance, pd: vk::PhysicalDevice, target: &CStr) -> bool {
    let Ok(props) = (unsafe { instance.handle().enumerate_device_extension_properties(pd) }) else {
        return false;
    };
    props.iter().any(|ext| {
        let name = unsafe { CStr::from_ptr(ext.extension_name.as_ptr()) };
        name == target
    })
}

fn evaluate_device(
    instance: &VulkanInstance,
    pd: vk::PhysicalDevice,
    surface: Option<&VulkanSurface>,
) -> (u32, Option<u32>, Option<VulkanDeviceInfo>) {
    let vk_inst = instance.handle();
    let props = unsafe { vk_inst.get_physical_device_properties(pd) };
    let queue_families = unsafe { vk_inst.get_physical_device_queue_family_properties(pd) };

    let graphics_idx = queue_families
        .iter()
        .position(|q| q.queue_flags.contains(vk::QueueFlags::GRAPHICS))
        .map(|i| i as u32);
    let Some(graphics_queue_family) = graphics_idx else {
        return (0, None, None);
    };

    let present_queue_family = if let Some(surf) = surface {
        if !supports_extension(instance, pd, swapchain::NAME) {
            return (0, None, None);
        }
        if surf.supports_present(pd, graphics_queue_family) {
            graphics_queue_family
        } else {
            let Some(p_idx) =
                (0..queue_families.len() as u32).find(|&idx| surf.supports_present(pd, idx))
            else {
                return (0, None, None);
            };
            p_idx
        }
    } else {
        graphics_queue_family
    };

    let compute_queue_family = queue_families
        .iter()
        .position(|q| q.queue_flags.contains(vk::QueueFlags::COMPUTE))
        .map(|i| i as u32);
    let transfer_queue_family = queue_families
        .iter()
        .position(|q| q.queue_flags.contains(vk::QueueFlags::TRANSFER))
        .map(|i| i as u32);

    let mut features12 = vk::PhysicalDeviceVulkan12Features::default();
    let mut features13 = vk::PhysicalDeviceVulkan13Features::default();
    let mut features2 = vk::PhysicalDeviceFeatures2::default()
        .push_next(&mut features12)
        .push_next(&mut features13);

    if props.api_version >= vk::API_VERSION_1_2 {
        unsafe { vk_inst.get_physical_device_features2(pd, &mut features2) };
    }

    let type_score = match props.device_type {
        vk::PhysicalDeviceType::DISCRETE_GPU => 1000,
        vk::PhysicalDeviceType::INTEGRATED_GPU => 500,
        vk::PhysicalDeviceType::VIRTUAL_GPU => 200,
        vk::PhysicalDeviceType::CPU => 50,
        _ => 10,
    };

    let device_type = match props.device_type {
        vk::PhysicalDeviceType::DISCRETE_GPU => "discrete_gpu",
        vk::PhysicalDeviceType::INTEGRATED_GPU => "integrated_gpu",
        vk::PhysicalDeviceType::VIRTUAL_GPU => "virtual_gpu",
        vk::PhysicalDeviceType::CPU => "cpu",
        _ => "other",
    }
    .to_string();

    let device_name = unsafe { CStr::from_ptr(props.device_name.as_ptr()) }
        .to_string_lossy()
        .into_owned();

    let api_version = (
        vk::api_version_major(props.api_version),
        vk::api_version_minor(props.api_version),
        vk::api_version_patch(props.api_version),
    );

    let info = VulkanDeviceInfo {
        device_name,
        device_type,
        api_version,
        graphics_queue_family,
        compute_queue_family,
        transfer_queue_family,
        supports_dynamic_rendering: features13.dynamic_rendering == vk::TRUE,
        supports_synchronization2: features13.synchronization2 == vk::TRUE,
        supports_timeline_semaphores: features12.timeline_semaphore == vk::TRUE,
        supports_descriptor_indexing: features12.descriptor_indexing == vk::TRUE,
        validation_enabled: instance.validation_enabled(),
    };

    (type_score, Some(present_queue_family), Some(info))
}
