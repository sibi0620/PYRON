//! Physical device scoring, capability detection, and logical device creation.

use std::ffi::CStr;

use ash::{vk, Device};
use pyron_core::{PyronError, PyronResult};

use crate::instance::VulkanInstance;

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

/// Owns a logical `VkDevice`, primary graphics queue, and detected capabilities.
pub struct VulkanDevice {
    device: Device,
    graphics_queue: vk::Queue,
    memory_properties: vk::PhysicalDeviceMemoryProperties,
    info: VulkanDeviceInfo,
}

impl VulkanDevice {
    /// Selects the best available Vulkan physical device and creates a logical device.
    pub fn pick_best(instance: &VulkanInstance) -> PyronResult<Self> {
        let vk_inst = instance.handle();
        // SAFETY: Valid `VkInstance` handle.
        let physical_devices = unsafe { vk_inst.enumerate_physical_devices() }
            .map_err(|e| PyronError::Internal(format!("failed to enumerate GPUs: {e}")))?;

        if physical_devices.is_empty() {
            return Err(PyronError::NotFound("no Vulkan-capable GPU found".into()));
        }

        let mut best: Option<(u32, vk::PhysicalDevice, VulkanDeviceInfo)> = None;

        for pd in physical_devices {
            let (score, info) = evaluate_device(instance, pd);
            if let Some(info) = info {
                let is_better = match &best {
                    None => true,
                    Some((best_score, _, _)) => score > *best_score,
                };
                if is_better {
                    best = Some((score, pd, info));
                }
            }
        }

        let (_, physical_device, info) = best.ok_or_else(|| {
            PyronError::NotFound("no Vulkan GPU with a graphics queue family found".into())
        })?;

        let priorities = [1.0_f32];
        let queue_infos = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(info.graphics_queue_family)
            .queue_priorities(&priorities)];

        let create_info = vk::DeviceCreateInfo::default().queue_create_infos(&queue_infos);

        // SAFETY: `physical_device` and `queue_infos` are valid for logical device creation.
        let device = unsafe { vk_inst.create_device(physical_device, &create_info, None) }
            .map_err(|e| PyronError::Internal(format!("failed to create VkDevice: {e}")))?;

        // SAFETY: Queue index 0 exists in the requested graphics queue family.
        let graphics_queue = unsafe { device.get_device_queue(info.graphics_queue_family, 0) };
        // SAFETY: Query physical device memory properties for buffer/image allocation.
        let memory_properties =
            unsafe { vk_inst.get_physical_device_memory_properties(physical_device) };

        Ok(Self {
            device,
            graphics_queue,
            memory_properties,
            info,
        })
    }

    pub fn handle(&self) -> &Device {
        &self.device
    }

    pub fn graphics_queue(&self) -> vk::Queue {
        self.graphics_queue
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

fn evaluate_device(
    instance: &VulkanInstance,
    pd: vk::PhysicalDevice,
) -> (u32, Option<VulkanDeviceInfo>) {
    let vk_inst = instance.handle();
    // SAFETY: Standard Khronos physical device queries.
    let props = unsafe { vk_inst.get_physical_device_properties(pd) };
    let queue_families = unsafe { vk_inst.get_physical_device_queue_family_properties(pd) };

    let graphics_idx = queue_families
        .iter()
        .position(|q| q.queue_flags.contains(vk::QueueFlags::GRAPHICS))
        .map(|i| i as u32);
    let Some(graphics_queue_family) = graphics_idx else {
        return (0, None);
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

    let is_vk12_plus = props.api_version >= vk::API_VERSION_1_2;
    if is_vk12_plus {
        // SAFETY: Valid pNext chain of Vulkan 1.2 & 1.3 feature structs.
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

    // SAFETY: `device_name` is a null-terminated C string from the Vulkan driver.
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

    (type_score, Some(info))
}
