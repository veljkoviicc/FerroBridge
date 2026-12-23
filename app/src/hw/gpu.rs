//! GPU detection: Vulkan (dynamic load of vulkan-1.dll via `ash`) + registry driver info.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct GpuReport {
    pub vulkan_loaded: bool,
    pub vulkan_loader_version: String,
    pub error: Option<String>,
    pub devices: Vec<GpuDevice>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct GpuDevice {
    pub name: String,
    pub vendor: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub device_type: String,
    pub api_version: String,
    pub driver_version: String,
    pub driver_version_raw: u32,
    pub vram_mb: u64,
    pub devices_local_heap_mb: u64,
    pub timeline_semaphores: bool,
    pub device_fault_ext: bool,
    pub sampler_anisotropy: bool,
    pub discrete: bool,
}

pub fn detect() -> GpuReport {
    let mut report = GpuReport::default();
    let entry = match unsafe { ash::Entry::load() } {
        Ok(e) => e,
        Err(e) => {
            report.error = Some(format!("vulkan-1.dll could not be loaded: {e}"));
            return report;
        }
    };
    report.vulkan_loaded = true;

    if let Ok(Some(v)) = unsafe { entry.try_enumerate_instance_version() } {
        report.vulkan_loader_version = version_string(v);
    }

    let app_info = ash::vk::ApplicationInfo::default()
        .application_name(c"FerroBridge")
        .application_version(ash::vk::make_api_version(0, 0, 1, 0))
        .api_version(ash::vk::API_VERSION_1_1);
    let create_info = ash::vk::InstanceCreateInfo::default().application_info(&app_info);
    let instance = match unsafe { entry.create_instance(&create_info, None) } {
        Ok(i) => i,
        Err(e) => {
            report.error = Some(format!("vkCreateInstance failed: {e}"));
            return report;
        }
    };

    let devices = match unsafe { instance.enumerate_physical_devices() } {
        Ok(d) => d,
        Err(e) => {
            report.error = Some(format!("vkEnumeratePhysicalDevices failed: {e}"));
            unsafe { instance.destroy_instance(None) };
            return report;
        }
    };

    for pd in devices {
        let props = unsafe { instance.get_physical_device_properties(pd) };
        let mem = unsafe { instance.get_physical_device_memory_properties(pd) };
        let name = unsafe { std::ffi::CStr::from_ptr(props.device_name.as_ptr()) }
            .to_string_lossy()
            .to_string();
        let vendor_id = props.vendor_id;

        let mut vram: u64 = 0;
        let mut device_local: u64 = 0;
        for i in 0..mem.memory_heap_count as usize {
            let heap = mem.memory_heaps[i];
            if heap.flags.contains(ash::vk::MemoryHeapFlags::DEVICE_LOCAL) {
                device_local += heap.size;
                if heap.flags.contains(ash::vk::MemoryHeapFlags::MULTI_INSTANCE) {
                    vram += heap.size;
                } else if !heap
                    .flags
                    .contains(ash::vk::MemoryHeapFlags::DEVICE_LOCAL)
                {
                    vram += heap.size;
                }
            }
        }
        if vram == 0 {
            vram = device_local;
        }

        let (timeline, sampler_aniso) = unsafe {
            let mut f12 = ash::vk::PhysicalDeviceVulkan12Features::default().timeline_semaphore(true);
            let mut f2 = ash::vk::PhysicalDeviceFeatures2::default().push_next(&mut f12);
            instance.get_physical_device_features2(pd, &mut f2);
            let feats = f2.features;
            let timeline = f12.timeline_semaphore == ash::vk::TRUE;
            (timeline, feats.sampler_anisotropy == ash::vk::TRUE)
        };

        let has_ext = |wanted: &str| -> bool {
            unsafe { instance.enumerate_device_extension_properties(pd) }
                .map(|exts| {
                    exts.iter().any(|e| {
                        let n = unsafe { std::ffi::CStr::from_ptr(e.extension_name.as_ptr()) };
                        n.to_string_lossy() == wanted
                    })
                })
                .unwrap_or(false)
        };

        report.devices.push(GpuDevice {
            name,
            vendor: vendor_name(vendor_id).into(),
            vendor_id,
            device_id: props.device_id,
            device_type: match props.device_type {
                ash::vk::PhysicalDeviceType::DISCRETE_GPU => "discrete GPU",
                ash::vk::PhysicalDeviceType::INTEGRATED_GPU => "integrated GPU",
                ash::vk::PhysicalDeviceType::VIRTUAL_GPU => "virtual GPU",
                ash::vk::PhysicalDeviceType::CPU => "CPU (software)",
                _ => "other",
            }
            .to_string(),
            api_version: version_string(props.api_version),
            driver_version: format_driver_version(vendor_id, props.driver_version),
            driver_version_raw: props.driver_version,
            vram_mb: vram / (1024 * 1024),
            devices_local_heap_mb: device_local / (1024 * 1024),
            timeline_semaphores: timeline,
            device_fault_ext: has_ext("VK_EXT_device_fault"),
            sampler_anisotropy: sampler_aniso,
            discrete: props.device_type == ash::vk::PhysicalDeviceType::DISCRETE_GPU,
        });
    }

    unsafe { instance.destroy_instance(None) };
    report
}

fn vendor_name(id: u32) -> &'static str {
    match id {
        0x10DE => "NVIDIA",
        0x1002 => "AMD",
        0x8086 => "Intel",
        0x13B5 => "ARM",
        0x5143 => "Qualcomm",
        0x1010 => "Imagination",
        _ => "Unknown",
    }
}

fn version_string(v: u32) -> String {
    format!("{}.{}.{}", (v >> 22) & 0x7F, (v >> 12) & 0x3FF, v & 0xFFF)
}

fn format_driver_version(vendor_id: u32, v: u32) -> String {
    match vendor_id {
        0x10DE => format!("{}.{}", (v >> 22) & 0x3FF, (v >> 14) & 0xFF),
        0x8086 => format!("{}.{}.{}", v >> 14, (v >> 7) & 0x7F, v & 0x7F),
        0x1002 => {
            if v >= 0x8000_0000 {
                format!("{}.{}.{}", (v >> 22) & 0x3FF, (v >> 12) & 0x3FF, v & 0xFFF)
            } else {
                format!("{}.{}.{}", (v >> 22) & 0x3FF, (v >> 12) & 0x3FF, v & 0xFFF)
            }
        }
        _ => format!("0x{v:08x}"),
    }
}
