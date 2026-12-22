use std::ffi::{CStr, c_char};

pub fn required_device_extensions() -> Vec<&'static CStr> {
    vec![
        ash::ext::image_drm_format_modifier::NAME,
        ash::ext::external_memory_dma_buf::NAME,
        ash::khr::external_memory_fd::NAME,
        ash::khr::external_memory::NAME,
        ash::ext::queue_family_foreign::NAME,
        ash::khr::swapchain::NAME,
    ]
}

pub(crate) struct DeviceExtensions {
    vulkan: Vec<&'static CStr>,
    wgpu: Vec<&'static CStr>,
}

impl DeviceExtensions {
    pub(crate) fn new(
        mut vulkan: Vec<&'static CStr>,
        additional: &[&'static CStr],
        wgpu: Vec<&'static CStr>,
    ) -> Self {
        vulkan.extend(required_device_extensions());
        vulkan.extend(additional);
        vulkan.dedup();
        Self { vulkan, wgpu }
    }

    pub(crate) fn as_slice(&self) -> &[&'static CStr] {
        &self.wgpu
    }

    pub(crate) fn as_ptrs(&self) -> Vec<*const c_char> {
        self.vulkan.iter().map(|name| name.as_ptr()).collect()
    }
}
