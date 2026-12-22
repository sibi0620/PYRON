//! Vulkan instance creation with surface extension and validation-layer support.

use std::ffi::{CStr, CString};

use ash::{vk, Entry, Instance};
use pyron_core::{PyronError, PyronResult};

pub const VALIDATION_LAYER_NAME: &str = "VK_LAYER_KHRONOS_validation";

/// Owns the loaded Vulkan entry point and `VkInstance`.
pub struct VulkanInstance {
    entry: Entry,
    instance: Instance,
    validation_enabled: bool,
    instance_api_version: u32,
}

impl VulkanInstance {
    /// Loads the system Vulkan library and creates a Vulkan 1.3 instance.
    pub fn new(app_name: &str, request_validation: bool) -> PyronResult<Self> {
        Self::with_extensions(app_name, request_validation, &[])
    }

    /// Creates a Vulkan 1.3 instance with explicit required instance extensions (e.g. surface).
    pub fn with_extensions(
        app_name: &str,
        request_validation: bool,
        required_extensions: &[*const std::os::raw::c_char],
    ) -> PyronResult<Self> {
        // SAFETY: Loading the system Vulkan loader (`vulkan-1.dll` / `libvulkan.so`) is safe
        // when the library follows the standard Khronos ABI.
        let entry = unsafe { Entry::load() }
            .map_err(|e| PyronError::Internal(format!("failed to load Vulkan library: {e}")))?;

        let instance_api_version = unsafe { entry.try_enumerate_instance_version() }
            .map_err(|e| PyronError::Internal(format!("failed to query Vulkan version: {e}")))?
            .unwrap_or(vk::API_VERSION_1_0);

        let validation_available = if request_validation {
            has_layer(&entry, VALIDATION_LAYER_NAME)?
        } else {
            false
        };

        let app_cstr = CString::new(app_name)
            .map_err(|_| PyronError::InvalidArgument("app_name contains null byte".into()))?;
        let engine_cstr = CString::new("PYRON").unwrap();

        let app_info = vk::ApplicationInfo::default()
            .application_name(&app_cstr)
            .application_version(vk::make_api_version(0, 0, 1, 0))
            .engine_name(&engine_cstr)
            .engine_version(vk::make_api_version(0, 0, 1, 0))
            .api_version(vk::API_VERSION_1_3.min(instance_api_version));

        let layer_cstr = CString::new(VALIDATION_LAYER_NAME).unwrap();
        let enabled_layers = if validation_available {
            vec![layer_cstr.as_ptr()]
        } else {
            Vec::new()
        };

        let create_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_layer_names(&enabled_layers)
            .enabled_extension_names(required_extensions);

        // SAFETY: `app_info`, C strings, layers, and extensions remain valid for this call.
        let instance = unsafe { entry.create_instance(&create_info, None) }
            .map_err(|e| PyronError::Internal(format!("failed to create VkInstance: {e}")))?;

        Ok(Self {
            entry,
            instance,
            validation_enabled: validation_available,
            instance_api_version,
        })
    }

    pub fn entry(&self) -> &Entry {
        &self.entry
    }

    pub fn handle(&self) -> &Instance {
        &self.instance
    }

    pub fn validation_enabled(&self) -> bool {
        self.validation_enabled
    }

    pub fn instance_api_version(&self) -> u32 {
        self.instance_api_version
    }
}

impl Drop for VulkanInstance {
    fn drop(&mut self) {
        // SAFETY: All child surfaces/devices must be dropped before `VulkanInstance`.
        unsafe {
            self.instance.destroy_instance(None);
        }
    }
}

fn has_layer(entry: &Entry, target: &str) -> PyronResult<bool> {
    // SAFETY: Standard Khronos instance layer enumeration.
    let props = unsafe { entry.enumerate_instance_layer_properties() }
        .map_err(|e| PyronError::Internal(format!("failed to enumerate Vulkan layers: {e}")))?;
    Ok(props.iter().any(|layer| {
        // SAFETY: `layer_name` is a null-terminated C string from the Vulkan loader.
        unsafe { CStr::from_ptr(layer.layer_name.as_ptr()) }
            .to_str()
            .is_ok_and(|name| name == target)
    }))
}
