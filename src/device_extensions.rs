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

pub(crate) struct DeviceExtensions(Vec<&'static CStr>);

impl DeviceExtensions {
    pub(crate) fn new(
        mut enabled: Vec<&'static CStr>,
        additional: &[&'static CStr],
        wgpu: Vec<&'static CStr>,
    ) -> Self {
        enabled.extend(required_device_extensions());
        enabled.extend(additional);
        enabled.extend(wgpu);
        enabled.sort_unstable();
        enabled.dedup();
        Self(enabled)
    }

    pub(crate) fn as_slice(&self) -> &[&'static CStr] {
        &self.0
    }

    pub(crate) fn as_ptrs(&self) -> Vec<*const c_char> {
        self.as_slice().iter().map(|name| name.as_ptr()).collect()
    }
}
