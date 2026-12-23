//! CPU detection using CPUID + OS extended-state (XGETBV) verification.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct CpuInfo {
    pub vendor: String,
    pub brand: String,
    pub family: u32,
    pub model: u32,
    pub stepping: u32,
    pub display_model: u32,
    pub physical_cores: u32,
    pub logical_processors: u32,
    pub processor_groups: u16,
    pub numa_nodes: u32,
    pub numa_nodes_per_group: Vec<u32>,
    pub caches: Vec<CacheInfo>,
    pub max_mhz: u32,
    pub features: FeatureSet,
    pub isa_level: String,
    pub os_avx_state: bool,
    pub os_avx512_state: bool,
    pub arch: String,
    pub family_name: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct CacheInfo {
    pub level: u8,
    pub kind: String,
    pub size_kb: u64,
    pub associativity: u8,
    pub line_size: u16,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct FeatureSet {
    // CPUID-reported
    pub sse42: bool,
    pub popcnt: bool,
    pub osxsave: bool,
    pub avx: bool,
    pub fma3: bool,
    pub f16c: bool,
    pub bmi1: bool,
    pub bmi2: bool,
    pub avx2: bool,
    pub avx512f: bool,
    pub lzcnt: bool,
    pub movbe: bool,
    pub cx16: bool,
    // OS-enabled (feature && OS state)
    pub avx_usable: bool,
    pub avx2_usable: bool,
    pub avx512_usable: bool,
}

pub fn detect() -> CpuInfo {
    let mut info = CpuInfo::default();
    info.arch = std::env::consts::ARCH.to_string();

    unsafe {
        let leaf0 = cpuid(0, 0);
        let max_basic = leaf0.eax;
        let mut vendor = Vec::new();
        vendor.extend_from_slice(&leaf0.ebx.to_le_bytes());
        vendor.extend_from_slice(&leaf0.edx.to_le_bytes());
        vendor.extend_from_slice(&leaf0.ecx.to_le_bytes());
        info.vendor = String::from_utf8_lossy(&vendor).to_string();

        let leaf1 = cpuid(1, 0);
        info.stepping = leaf1.eax & 0xF;
        let base_model = (leaf1.eax >> 4) & 0xF;
        let base_family = (leaf1.eax >> 8) & 0xF;
        let ext_model = (leaf1.eax >> 16) & 0xF;
        let ext_family = (leaf1.eax >> 20) & 0xFF;
        info.family = if base_family == 0xF { base_family + ext_family } else { base_family };
        info.model = if base_family == 0x6 || base_family == 0xF {
            (ext_model << 4) | base_model
        } else {
            base_model
        };
        info.display_model = info.model;

        info.features.sse42 = leaf1.ecx & (1 << 20) != 0;
        info.features.popcnt = leaf1.ecx & (1 << 23) != 0;
        info.features.osxsave = leaf1.ecx & (1 << 27) != 0;
        info.features.avx = leaf1.ecx & (1 << 28) != 0;
        info.features.fma3 = leaf1.ecx & (1 << 12) != 0;
        info.features.f16c = leaf1.ecx & (1 << 29) != 0;
        info.features.cx16 = leaf1.ecx & (1 << 13) != 0;

        if max_basic >= 7 {
            let leaf7 = cpuid(7, 0);
            info.features.bmi1 = leaf7.ebx & (1 << 3) != 0;
            info.features.avx2 = leaf7.ebx & (1 << 5) != 0;
            info.features.bmi2 = leaf7.ebx & (1 << 8) != 0;
            info.features.avx512f = leaf7.ebx & (1 << 16) != 0;
            info.features.movbe = leaf7.ebx & (1 << 22) != 0;
        }

        let ext = cpuid(0x8000_0000, 0);
        let max_ext = ext.eax;
        if max_ext >= 0x8000_0001 {
            let leaf_e1 = cpuid(0x8000_0001, 0);
            info.features.lzcnt = leaf_e1.ecx & (1 << 5) != 0;
            info.features.movbe |= leaf_e1.ecx & (1 << 22) != 0;
        }

        let mut brand_bytes = [0u8; 48];
        if max_ext >= 0x8000_0004 {
            for (i, leaf) in [0x8000_0002u32, 0x8000_0003, 0x8000_0004].iter().enumerate() {
                let r = cpuid(*leaf, 0);
                brand_bytes[i * 16..i * 16 + 4].copy_from_slice(&r.eax.to_le_bytes());
                brand_bytes[i * 16 + 4..i * 16 + 8].copy_from_slice(&r.ebx.to_le_bytes());
                brand_bytes[i * 16 + 8..i * 16 + 12].copy_from_slice(&r.ecx.to_le_bytes());
                brand_bytes[i * 16 + 12..i * 16 + 16].copy_from_slice(&r.edx.to_le_bytes());
            }
        }
        info.brand = String::from_utf8_lossy(&brand_bytes)
            .trim_matches(|c: char| c == '\0' || c.is_whitespace())
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");

        // OS extended state: only trust AVX/AVX2/AVX-512 when the OS saves the state.
        if info.features.osxsave {
            let xcr0 = xgetbv0();
            info.os_avx_state = (xcr0 & 0x6) == 0x6;
            info.os_avx512_state = (xcr0 & 0xE6) == 0xE6;
        }
    }

    info.features.avx_usable = info.features.avx && info.os_avx_state;
    info.features.avx2_usable = info.features.avx2 && info.features.avx && info.os_avx_state;
    info.features.avx512_usable = info.features.avx512f && info.os_avx512_state;

    info.isa_level = classify_isa(&info.features);
    info.family_name = family_name(&info);
    info.physical_cores = physical_core_count().unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(1));
    info.logical_processors = logical_count();
    info.processor_groups = unsafe { crate::win32::GetActiveProcessorGroupCount() };
    let (nodes, per_group) = numa_info();
    info.numa_nodes = nodes;
    info.numa_nodes_per_group = per_group;
    info.caches = cache_info();
    info.max_mhz = max_mhz().unwrap_or(0);
    info
}

unsafe fn cpuid(leaf: u32, subleaf: u32) -> CpuIdResult {
    let r = std::arch::x86_64::__cpuid_count(leaf, subleaf);
    CpuIdResult { eax: r.eax, ebx: r.ebx, ecx: r.ecx, edx: r.edx }
}

struct CpuIdResult {
    eax: u32,
    ebx: u32,
    ecx: u32,
    edx: u32,
}

#[inline]
fn xgetbv0() -> u64 {
    let (eax, edx): (u32, u32);
    unsafe {
        std::arch::asm!(
            "xgetbv",
            in("ecx") 0u32,
            out("eax") eax,
            out("edx") edx,
            options(nomem, nostack, preserves_flags)
        );
    }
    ((edx as u64) << 32) | eax as u64
}

/// x86-64 microarchitecture level derived strictly from CPUID + OS state.
fn classify_isa(f: &FeatureSet) -> String {
    let v2 = f.cx16 && f.sse42 && f.popcnt; // SSSE3/SSE4.1 are baseline on all x86-64 CPUs that pass this check
    let v3 = v2 && f.avx_usable && f.avx2_usable && f.fma3 && f.bmi1 && f.bmi2 && f.f16c && f.lzcnt && f.movbe;
    let v4 = v3 && f.avx512_usable;
    if v4 {
        "x86-64-v4".into()
    } else if v3 {
        "x86-64-v3".into()
    } else if v2 {
        if f.avx_usable { "x86-64-v2 + AVX1".into() } else { "x86-64-v2 (no AVX1)".into() }
    } else {
        "below x86-64-v2".into()
    }
}

/// Marketing family derived from vendor + family/model (only for display).
fn family_name(c: &CpuInfo) -> String {
    let f = c.vendor.contains("Intel");
    let a = c.vendor.contains("AMD");
    if f {
        match c.family {
            6 => match c.model {
                0x0A..=0x0F => "Intel Nehalem (1st gen Core)",
                0x1A | 0x1E | 0x1F | 0x25 | 0x2C | 0x2E | 0x2F => "Intel Westmere (1st gen Core)",
                0x2A | 0x2D => "Intel Sandy Bridge (2nd gen Core)",
                0x3A | 0x3E => "Intel Ivy Bridge (3rd gen Core)",
                0x3C | 0x3F | 0x45 | 0x46 => "Intel Haswell (4th gen Core)",
                0x3D | 0x47 | 0x4F | 0x56 => "Intel Broadwell",
                0x4E | 0x5E => "Intel Skylake",
                0x8E | 0x9E => "Intel Kaby Lake",
                0x55 => "Intel Skylake-SP/X (Xeon Scalable 1st/2nd gen)",
                0x6A | 0x6C | 0x7D => "Intel Ice Lake",
                0x8C | 0x8D => "Intel Tiger Lake",
                0x97 | 0x9A => "Intel Alder Lake",
                0x8F | 0xCF => "Intel Sapphire Rapids / Emerald Rapids",
                0xA5 | 0xAF => "Intel Meteor Lake / Arrow Lake",
                _ => "Intel (unknown family 6 model)",
            },
            15 => "Intel Pentium 4 era (family 15)",
            _ => "Intel (unknown family)",
        }
    } else if a {
        match c.family {
            0x0F => "AMD K8/K10 era (Athlon/Phenom)",
            0x10 => "AMD K10 (Phenom II / Opteron)",
            0x15 => "AMD Bulldozer/Piledriver/Steamroller/Excavator (FX/APU)",
            0x17 => "AMD Zen / Zen 2 (Ryzen, EPYC)",
            0x19 => "AMD Zen 3 / Zen 4 (Ryzen, EPYC)",
            0x1A => "AMD Zen 5 (Ryzen, EPYC)",
            _ => "AMD (unknown family)",
        }
    } else {
        "Unknown vendor"
    }
    .to_string()
}

const RELATION_PROCESSOR_CORE: u32 = 0;
const RELATION_NUMA_NODE: u32 = 1;
const RELATION_CACHE: u32 = 2;

fn query_relation(rel: u32) -> Vec<u8> {
    unsafe {
        let mut len: u32 = 0;
        crate::win32::GetLogicalProcessorInformationEx(rel, std::ptr::null_mut(), &mut len);
        if len == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        let ok = crate::win32::GetLogicalProcessorInformationEx(
            rel,
            buf.as_mut_ptr() as *mut u8,
            &mut len,
        );
        if ok == 0 {
            return Vec::new();
        }
        let bytes = std::slice::from_raw_parts(buf.as_ptr() as *const u8, len as usize);
        bytes.to_vec()
    }
}

fn logical_count() -> u32 {
    // 0xFFFF = ALL_PROCESSOR_GROUPS
    let n = unsafe { crate::win32::GetActiveProcessorCount(0xFFFF) };
    if n > 0 { n } else { std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(1) }
}

fn physical_core_count() -> Option<u32> {
    let bytes = query_relation(RELATION_PROCESSOR_CORE);
    if bytes.is_empty() {
        return None;
    }
    let mut count = 0u32;
    let mut off = 0usize;
    while off + 8 <= bytes.len() {
        let size = u32::from_ne_bytes(bytes[off + 4..off + 8].try_into().unwrap()) as usize;
        if size < 8 {
            break;
        }
        count += 1;
        off += size;
    }
    Some(count)
}

fn numa_info() -> (u32, Vec<u32>) {
    let bytes = query_relation(RELATION_NUMA_NODE);
    if bytes.is_empty() {
        return (1, Vec::new());
    }
    let mut nodes = 0u32;
    let mut per_group: Vec<u32> = Vec::new();
    let mut off = 0usize;
    while off + 8 <= bytes.len() {
        let size = u32::from_ne_bytes(bytes[off + 4..off + 8].try_into().unwrap()) as usize;
        if size < 8 {
            break;
        }
        nodes += 1;
        // NUMA_NODE_RELATIONSHIP: NodeNumber u32, Reserved [u8;18], GroupCount u16, GroupMask[]
        if off + 8 + 24 <= bytes.len() {
            let group_count = u16::from_ne_bytes(bytes[off + 8 + 22..off + 8 + 24].try_into().unwrap());
            if per_group.is_empty() {
                per_group = vec![0; group_count as usize];
            }
            for g in 0..group_count as usize {
                if g < per_group.len() {
                    per_group[g] += 1;
                }
            }
        }
        off += size;
    }
    (nodes, per_group)
}

fn cache_info() -> Vec<CacheInfo> {
    let bytes = query_relation(RELATION_CACHE);
    if bytes.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<CacheInfo> = Vec::new();
    let mut off = 0usize;
    while off + 8 + 12 <= bytes.len() {
        let size = u32::from_ne_bytes(bytes[off + 4..off + 8].try_into().unwrap()) as usize;
        if size < 8 {
            break;
        }
        // CACHE_RELATIONSHIP: Level u8, Associativity u8, LineSize u16, CacheSize u32, Type i32
        let level = bytes[off + 8];
        let assoc = bytes[off + 9];
        let line = u16::from_ne_bytes(bytes[off + 10..off + 12].try_into().unwrap());
        let cache_size = u32::from_ne_bytes(bytes[off + 12..off + 16].try_into().unwrap());
        let ctype = i32::from_ne_bytes(bytes[off + 16..off + 20].try_into().unwrap());
        let kind = match ctype {
            0 => "Unified",
            1 => "Instruction",
            2 => "Data",
            3 => "Trace",
            _ => "Unknown",
        };
        // One entry per logical processor; collapse duplicates (same level/kind/size).
        if !out.iter().any(|c| c.level == level && c.kind == kind && c.size_kb == (cache_size as u64 / 1024)) {
            out.push(CacheInfo {
                level,
                kind: kind.into(),
                size_kb: cache_size as u64 / 1024,
                associativity: assoc,
                line_size: line,
            });
        }
        off += size;
    }
    out.sort_by_key(|c| (c.level, c.kind.clone()));
    out
}

/// Maximum nominal clock across logical processors (NtPowerInformation, ProcessorInformation=11).
fn max_mhz() -> Option<u32> {
    let n = logical_count() as usize;
    if n == 0 || n > 4096 {
        return None;
    }
    // PROCESSOR_POWER_INFORMATION is 6 x u32 per logical processor
    let mut buf = vec![0u32; n * 6];
    let status = unsafe {
        crate::win32::NtPowerInformation(
            11,
            std::ptr::null_mut(),
            0,
            buf.as_mut_ptr() as *mut std::ffi::c_void,
            (buf.len() * 4) as u32,
        )
    };
    if status != 0 {
        return None;
    }
    let mut best = 0u32;
    for i in 0..n {
        let max_mhz = buf[i * 6 + 1];
        if max_mhz > best {
            best = max_mhz;
        }
    }
    Some(best)
}

pub fn summarize_features(f: &FeatureSet) -> Vec<(&'static str, bool)> {
    vec![
        ("SSE4.2", f.sse42),
        ("POPCNT", f.popcnt),
        ("CMPXCHG16B", f.cx16),
        ("AVX", f.avx_usable),
        ("AVX2", f.avx2_usable),
        ("FMA3", f.fma3),
        ("BMI1", f.bmi1),
        ("BMI2", f.bmi2),
        ("F16C", f.f16c),
        ("LZCNT", f.lzcnt),
        ("MOVBE", f.movbe),
        ("AVX-512F", f.avx512_usable),
    ]
}
