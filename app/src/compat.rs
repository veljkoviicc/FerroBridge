//! Hardware compatibility database seeded from docs/HARDWARE_SUPPORT.md + evaluation.

use serde::{Deserialize, Serialize};

use crate::hw::cpu::CpuInfo;
use crate::hw::gpu::GpuReport;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Evidence {
    TestedWorking,
    TestedNotWorking,
    Expected,
    Unverified,
    Unsupported,
}

impl Evidence {
    pub fn label(&self) -> &'static str {
        match self {
            Evidence::TestedWorking => "TESTED - WORKS",
            Evidence::TestedNotWorking => "TESTED - NOT WORKING",
            Evidence::Expected => "EXPECTED (UNTESTED)",
            Evidence::Unverified => "UNVERIFIED",
            Evidence::Unsupported => "UNSUPPORTED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientPath {
    Native,
    IntelSde,
    IntelSdeAvxEmulated,
    None,
}

impl ClientPath {
    pub fn label(&self) -> &'static str {
        match self {
            ClientPath::Native => "Native (no SDE)",
            ClientPath::IntelSde => "Intel SDE",
            ClientPath::IntelSdeAvxEmulated => "Intel SDE (AVX1 also emulated)",
            ClientPath::None => "Not supported",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuArchRow {
    pub architecture: String,
    pub examples: String,
    pub isa_level: String,
    pub client_path: ClientPath,
    pub evidence: Evidence,
    pub source: String,
}

pub fn cpu_database() -> Vec<CpuArchRow> {
    let row = |architecture: &str, examples: &str, isa: &str, path: ClientPath, evidence: Evidence| CpuArchRow {
        architecture: architecture.into(),
        examples: examples.into(),
        isa_level: isa.into(),
        client_path: path,
        evidence,
        source: "docs/HARDWARE_SUPPORT.md".into(),
    };
    vec![
        row(
            "Intel Nehalem",
            "Core i7-9xx (Bloomfield), core i7-8xx / i5-7xx (Lynnfield), Xeon 3400/5500",
            "x86-64-v2, no AVX1",
            ClientPath::IntelSdeAvxEmulated,
            Evidence::Unverified,
        ),
        row(
            "Intel Westmere",
            "Core i7-6xx / i5-6xx (Clarkdale/Arrandale), Xeon 5600",
            "x86-64-v2, no AVX1",
            ClientPath::IntelSdeAvxEmulated,
            Evidence::Unverified,
        ),
        row(
            "Intel Sandy Bridge",
            "Core i5/i7-2xxx, Xeon E5 v1",
            "x86-64-v2 + AVX1",
            ClientPath::IntelSde,
            Evidence::Expected,
        ),
        row(
            "Intel Ivy Bridge",
            "Core i5/i7-3xxx, Xeon E5 v2 (2x E5-2697 v2 tested)",
            "x86-64-v2 + AVX1",
            ClientPath::IntelSde,
            Evidence::TestedWorking,
        ),
        row(
            "Intel Haswell",
            "Core i5/i7-4xxx, Xeon E5 v3",
            "x86-64-v3",
            ClientPath::Native,
            Evidence::Expected,
        ),
        row(
            "Intel Broadwell",
            "Core i5/i7-5xxx, Xeon E5 v4",
            "x86-64-v3",
            ClientPath::Native,
            Evidence::Expected,
        ),
        row(
            "Intel Skylake and newer",
            "Core i5/i7-6xxx..14xxx, Core Ultra, Xeon Scalable",
            "x86-64-v3/v4",
            ClientPath::Native,
            Evidence::Expected,
        ),
        row(
            "AMD Bulldozer",
            "FX-4xxx/6xxx/8xxx (Zambezi)",
            "x86-64-v2 + AVX1, no AVX2",
            ClientPath::IntelSde,
            Evidence::Unverified,
        ),
        row(
            "AMD Piledriver",
            "FX-4300/6300/8350/9590, APUs",
            "x86-64-v2 + AVX1, no AVX2",
            ClientPath::IntelSde,
            Evidence::Unverified,
        ),
        row(
            "AMD Steamroller / Excavator",
            "FX-8800P, A8/A10-8xxx/9xxx APUs",
            "mix of v2/v3 features",
            ClientPath::Native,
            Evidence::Unverified,
        ),
        row(
            "AMD Ryzen / EPYC (Zen 1+)",
            "Ryzen 1xxx+, EPYC 7xx1+",
            "x86-64-v3",
            ClientPath::Native,
            Evidence::Expected,
        ),
        row(
            "Intel Core 2 / Pentium / Celeron",
            "pre-Nehalem (2006-2008)",
            "x86-64-v1 (no SSE4.2/POPCNT)",
            ClientPath::None,
            Evidence::Unsupported,
        ),
        row(
            "ARM64 / non-x86",
            "Snapdragon X, Apple Silicon VMs",
            "n/a",
            ClientPath::None,
            Evidence::Unsupported,
        ),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuRow {
    pub name: String,
    pub notes: String,
    pub evidence: Evidence,
}

pub fn gpu_database() -> Vec<GpuRow> {
    let row = |name: &str, notes: &str, evidence: Evidence| GpuRow {
        name: name.into(),
        notes: notes.into(),
        evidence,
    };
    vec![
        row(
            "NVIDIA GeForce GTX 1080 Ti 11 GB (driver 581.57, Vulkan 1.4.312)",
            "Reference GPU. In-world 27-41 FPS at 2560x1440, ~9.7 GB VRAM used.",
            Evidence::TestedWorking,
        ),
        row(
            "Other NVIDIA Pascal (GTX 1050-1080, TITAN X/Xp)",
            "Same architecture/driver family; 4-6 GB cards unverified on VRAM.",
            Evidence::Expected,
        ),
        row(
            "NVIDIA Volta/Turing/Ampere/Ada/Blackwell (RTX 20-50)",
            "Vulkan 1.3-1.4 expected.",
            Evidence::Expected,
        ),
        row(
            "NVIDIA Maxwell / Kepler (GTX 6xx-9xx)",
            "Check driver Vulkan support and VRAM fit (<8 GB unverified).",
            Evidence::Unverified,
        ),
        row(
            "AMD Radeon GCN (R9/RX 4xx/5xx/Vega), RDNA 1-4",
            "Standard Vulkan driver expected; ships ferrite_fsr.dll.",
            Evidence::Unverified,
        ),
        row(
            "Intel Arc / Iris Xe / UHD (Vulkan 1.3)",
            "Discrete Arc expected similar to AMD/NVIDIA; integrated shares RAM (slow).",
            Evidence::Unverified,
        ),
        row(
            "Software renderer / Microsoft Basic Render Driver / no Vulkan",
            "Client refuses to initialize without a Vulkan device.",
            Evidence::Unsupported,
        ),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerdictLevel {
    Compatible,
    CompatibleWithEmulation,
    Experimental,
    Unsupported,
    MissingDependency,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Verdict {
    pub level: VerdictLevel,
    pub title: String,
    pub cpu_line: String,
    pub gpu_line: String,
    pub warnings: Vec<String>,
}

pub fn evaluate(cpu: &CpuInfo, gpu: &GpuReport, sde_found: bool, sde_path: Option<&str>) -> Verdict {
    let f = &cpu.features;
    let mut warnings = Vec::new();

    let (level, title) = if f.avx512_usable {
        (VerdictLevel::Compatible, "Compatible - native (x86-64-v4)".to_string())
    } else if f.avx_usable && f.avx2_usable && f.fma3 && f.bmi1 && f.bmi2 && f.f16c && f.lzcnt && f.movbe && f.sse42 && f.popcnt && f.cx16 {
        (VerdictLevel::Compatible, "Compatible - native (x86-64-v3)".to_string())
    } else if f.sse42 && f.popcnt && f.cx16 && f.avx_usable {
        // v2 + AVX1: SDE required
        if sde_found {
            (VerdictLevel::CompatibleWithEmulation, "Compatible with emulation (Intel SDE)".to_string())
        } else {
            warnings.push("Intel SDE was not found. Download it from Intel and set the path on the Dependencies page.".into());
            (VerdictLevel::MissingDependency, "Needs Intel SDE (not found)".to_string())
        }
    } else if f.sse42 && f.popcnt && f.cx16 {
        // v2 without AVX1 (1st gen i5/i7) - AVX1 also emulated, unverified
        if sde_found {
            (VerdictLevel::Experimental, "Experimental - Intel SDE with AVX1 emulated (unverified on 1st-gen i5/i7)".to_string())
        } else {
            warnings.push("Intel SDE was not found and this CPU lacks AVX1 (all AVX emulated, unverified, slower).".into());
            (VerdictLevel::MissingDependency, "Needs Intel SDE (not found)".to_string())
        }
    } else {
        (VerdictLevel::Unsupported, "Unsupported CPU (below x86-64-v2)".to_string())
    };

    let cpu_line = format!("{} - {} - {}", cpu.brand, cpu.family_name, cpu.isa_level);

    let (gpu_line, gpu_ok) = if !gpu.vulkan_loaded {
        warnings.push("Vulkan loader not found: the client requires a Vulkan device.".into());
        ("No Vulkan loader".to_string(), false)
    } else if gpu.devices.is_empty() {
        warnings.push("No Vulkan physical device reported.".into());
        ("No Vulkan device".to_string(), false)
    } else {
        let best = gpu.devices.iter().max_by_key(|d| d.vram_mb).unwrap();
        let vram_gb = best.vram_mb / 1024;
        if !best.discrete {
            warnings.push(format!("{} is not a discrete GPU ({} MB VRAM reported).", best.name, best.vram_mb));
        }
        if vram_gb < 8 {
            warnings.push(format!("VRAM {} GB is below the 8 GB practical floor (in-world measured ~9.7 GB at 2560x1440).", vram_gb));
        }
        (
            format!("{} - Vulkan {} - {} MB VRAM", best.name, best.api_version, best.vram_mb),
            vram_gb >= 8 && best.discrete,
        )
    };

    if !gpu_ok && matches!(level, VerdictLevel::Compatible | VerdictLevel::CompatibleWithEmulation) {
        warnings.push("GPU/Vulkan requirement not met - client will not render without a Vulkan device.".into());
    }
    if let Some(sde) = sde_path {
        warnings.push(format!("SDE: {sde}"));
    }
    if cpu.logical_processors > 64 {
        warnings.push(format!(
            "{} logical processors across {} processor groups - dual-socket NUMA scheduling may affect frametimes (not measured yet).",
            cpu.logical_processors, cpu.processor_groups.max(1)
        ));
    }
    Verdict { level, title, cpu_line, gpu_line, warnings }
}

#[allow(dead_code)]
pub fn is_emulation_needed(cpu: &CpuInfo) -> bool {
    let f = &cpu.features;
    !(f.avx2_usable && f.fma3 && f.bmi1 && f.bmi2 && f.f16c && f.lzcnt && f.movbe && f.sse42 && f.popcnt && f.cx16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hw::cpu::FeatureSet;
    use crate::hw::gpu::{GpuDevice, GpuReport};

    fn cpu_with(f: FeatureSet) -> CpuInfo {
        CpuInfo {
            brand: "Test CPU".into(),
            family_name: "Test".into(),
            isa_level: "x86-64-v2".into(),
            logical_processors: 8,
            processor_groups: 1,
            features: f,
            ..Default::default()
        }
    }

    fn v2_features() -> FeatureSet {
        FeatureSet { sse42: true, popcnt: true, cx16: true, osxsave: true, avx: true, avx_usable: true, ..Default::default() }
    }

    fn gpu_report(vram_mb: u64, discrete: bool) -> GpuReport {
        GpuReport {
            vulkan_loaded: true,
            vulkan_loader_version: "1.4.312".into(),
            error: None,
            devices: vec![GpuDevice {
                name: "Test GPU".into(),
                vendor: "NVIDIA".into(),
                vendor_id: 0x10DE,
                device_id: 0,
                device_type: "discrete GPU".into(),
                api_version: "1.4.312".into(),
                driver_version: "581.57".into(),
                driver_version_raw: 0,
                vram_mb,
                devices_local_heap_mb: vram_mb,
                timeline_semaphores: true,
                device_fault_ext: true,
                sampler_anisotropy: true,
                discrete,
            }],
        }
    }

    #[test]
    fn v3_cpu_is_native_compatible() {
        let mut f = v2_features();
        f.avx2 = true;
        f.avx2_usable = true;
        f.fma3 = true;
        f.bmi1 = true;
        f.bmi2 = true;
        f.f16c = true;
        f.lzcnt = true;
        f.movbe = true;
        let v = evaluate(&cpu_with(f), &gpu_report(11264, true), false, None);
        assert_eq!(v.level, VerdictLevel::Compatible);
        assert!(v.title.contains("native"));
    }

    #[test]
    fn ivy_bridge_v2_avx_needs_sde() {
        let c = cpu_with(v2_features());
        let with_sde = evaluate(&c, &gpu_report(11264, true), true, Some(r"C:\sde\sde.exe"));
        assert_eq!(with_sde.level, VerdictLevel::CompatibleWithEmulation);
        let without = evaluate(&c, &gpu_report(11264, true), false, None);
        assert_eq!(without.level, VerdictLevel::MissingDependency);
    }

    #[test]
    fn v2_without_avx_is_experimental() {
        let f = FeatureSet { sse42: true, popcnt: true, cx16: true, ..Default::default() };
        let v = evaluate(&cpu_with(f), &gpu_report(11264, true), true, None);
        assert_eq!(v.level, VerdictLevel::Experimental);
    }

    #[test]
    fn pre_v2_is_unsupported() {
        let v = evaluate(&cpu_with(FeatureSet::default()), &gpu_report(11264, true), true, None);
        assert_eq!(v.level, VerdictLevel::Unsupported);
    }

    #[test]
    fn low_vram_and_missing_vulkan_warn() {
        let c = cpu_with(v2_features());
        let v = evaluate(&c, &gpu_report(6144, true), true, None);
        assert!(v.warnings.iter().any(|w| w.contains("8 GB practical floor")));
        let mut g = gpu_report(11264, true);
        g.devices.clear();
        let v = evaluate(&c, &g, true, None);
        assert!(v.warnings.iter().any(|w| w.contains("No Vulkan physical device")));
    }
}
