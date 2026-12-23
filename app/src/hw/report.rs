use serde::Serialize;

use super::cpu::CpuInfo;
use super::gpu::GpuReport;
use super::memory::MemoryInfo;

#[derive(Debug, Clone, Serialize)]
pub struct HardwareReport {
    pub schema: u32,
    pub machine: String,
    pub os: String,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub gpu: GpuReport,
    pub eac_running: Option<String>,
}

impl Default for HardwareReport {
    fn default() -> Self {
        Self {
            schema: 1,
            machine: String::new(),
            os: String::new(),
            cpu: CpuInfo::default(),
            memory: MemoryInfo::default(),
            gpu: GpuReport::default(),
            eac_running: None,
        }
    }
}

pub fn os_string() -> String {
    let mut parts = vec![format!("Windows x{}", usize::BITS)];
    if let Some(v) = os_version() {
        parts.push(v);
    }
    parts.join(" ")
}

fn os_version() -> Option<String> {
    // RtlGetVersion via ntdll for the true build number (GetVersionEx is shimmed).
    #[repr(C)]
    struct RtlOsVersionInfoExw {
        dw_os_version_info_size: u32,
        dw_major_version: u32,
        dw_minor_version: u32,
        dw_build_number: u32,
        dw_platform_id: u32,
        sz_csd_version: [u16; 128],
        w_service_pack_major: u16,
        w_service_pack_minor: u16,
        w_suite_mask: u16,
        w_product_type: u8,
        w_reserved: u8,
    }
    #[link(name = "ntdll")]
    extern "system" {
        fn RtlGetVersion(info: *mut RtlOsVersionInfoExw) -> i32;
    }
    unsafe {
        let mut v: RtlOsVersionInfoExw = std::mem::zeroed();
        v.dw_os_version_info_size = std::mem::size_of::<RtlOsVersionInfoExw>() as u32;
        if RtlGetVersion(&mut v) == 0 {
            Some(format!("build {}.{}", v.dw_major_version * 10 + v.dw_minor_version, v.dw_build_number))
        } else {
            None
        }
    }
}

pub fn detect() -> HardwareReport {
    let machine = std::env::var("COMPUTERNAME").unwrap_or_default();
    HardwareReport {
        schema: 1,
        machine,
        os: os_string(),
        cpu: super::cpu::detect(),
        memory: super::memory::detect(),
        gpu: super::gpu::detect(),
        eac_running: crate::win32::eac_running(),
    }
}
