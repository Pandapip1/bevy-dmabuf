#[path = "../src/device_extensions.rs"]
mod device_extensions;

use ash::{khr, vk};
use device_extensions::{DeviceExtensions, required_device_extensions};

#[test]
fn device_creation_includes_native_and_requested_extensions() {
    let native = khr::timeline_semaphore::NAME;
    let requested = khr::external_semaphore_fd::NAME;
    let adapter = khr::swapchain::NAME;
    let extensions = DeviceExtensions::new(vec![native], &[requested], vec![adapter]);
    let names = extensions.as_ptrs();
    let info = vk::DeviceCreateInfo::default().enabled_extension_names(&names);

    assert_eq!(info.pp_enabled_extension_names, names.as_ptr());
    assert_eq!(info.enabled_extension_count as usize, names.len());
    assert!(extensions.as_slice().contains(&adapter));
    for name in required_device_extensions()
        .into_iter()
        .chain([native, requested])
    {
        assert!(names.contains(&name.as_ptr()), "missing {name:?}");
    }
}
