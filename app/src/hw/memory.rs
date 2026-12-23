use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct MemoryInfo {
    pub total_mb: u64,
    pub avail_mb: u64,
    pub load_percent: u32,
    pub total_commit_mb: u64,
    pub avail_commit_mb: u64,
}

pub fn detect() -> MemoryInfo {
    let mut s = crate::win32::MEMORYSTATUSEX::default();
    s.dwLength = std::mem::size_of::<crate::win32::MEMORYSTATUSEX>() as u32;
    let ok = unsafe { crate::win32::GlobalMemoryStatusEx(&mut s) };
    if ok == 0 {
        return MemoryInfo::default();
    }
    MemoryInfo {
        total_mb: s.ullTotalPhys / (1024 * 1024),
        avail_mb: s.ullAvailPhys / (1024 * 1024),
        load_percent: s.dwMemoryLoad,
        total_commit_mb: s.ullTotalPageFile / (1024 * 1024),
        avail_commit_mb: s.ullAvailPageFile / (1024 * 1024),
    }
}
