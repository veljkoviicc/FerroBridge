//! Minimal Win32 FFI declarations (kernel32 / powrprof / shell32) so the app
//! does not depend on a specific version of the `windows` crate.

#![allow(non_snake_case, dead_code)]

use std::ffi::c_void;

pub type BOOL = i32;
pub type DWORD = u32;
pub type HANDLE = *mut c_void;
pub type UINT = u32;

#[link(name = "kernel32")]
extern "system" {
    pub fn GetLogicalProcessorInformationEx(
        relationship_type: u32,
        buffer: *mut u8,
        returned_length: *mut u32,
    ) -> BOOL;
    pub fn GetActiveProcessorCount(group_number: u16) -> DWORD;
    pub fn GetActiveProcessorGroupCount() -> u16;
    pub fn GlobalMemoryStatusEx(buffer: *mut MEMORYSTATUSEX) -> BOOL;
    pub fn GetLastError() -> DWORD;
    pub fn CreateToolhelp32Snapshot(flags: DWORD, pid: DWORD) -> HANDLE;
    pub fn Process32FirstW(snapshot: HANDLE, entry: *mut PROCESSENTRY32W) -> BOOL;
    pub fn Process32NextW(snapshot: HANDLE, entry: *mut PROCESSENTRY32W) -> BOOL;
    pub fn CloseHandle(handle: HANDLE) -> BOOL;
    pub fn GetSystemDirectoryW(buffer: *mut u16, size: UINT) -> UINT;
}

#[link(name = "powrprof", kind = "raw-dylib")]
extern "system" {
    pub fn NtPowerInformation(
        information_level: i32,
        input: *mut c_void,
        input_len: u32,
        output: *mut c_void,
        output_len: u32,
    ) -> i32;
}

#[repr(C)]
#[derive(Default)]
pub struct MEMORYSTATUSEX {
    pub dwLength: u32,
    pub dwMemoryLoad: u32,
    pub ullTotalPhys: u64,
    pub ullAvailPhys: u64,
    pub ullTotalPageFile: u64,
    pub ullAvailPageFile: u64,
    pub ullTotalVirtual: u64,
    pub ullAvailVirtual: u64,
    pub ullAvailExtendedVirtual: u64,
}

#[repr(C)]
pub struct PROCESSENTRY32W {
    pub dwSize: u32,
    pub cntUsage: u32,
    pub th32ProcessID: u32,
    pub th32DefaultHeapID: usize,
    pub th32ModuleID: u32,
    pub cntThreads: u32,
    pub th32ParentProcessID: u32,
    pub pcPriClassBase: i32,
    pub dwFlags: u32,
    pub szExeFile: [u16; 260],
}

/// Snapshot of running process names (lower-case, without ".exe").
pub fn running_processes() -> Vec<String> {
    let mut names = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x0000_0002, 0);
        if snap == !0usize as HANDLE || snap.is_null() {
            return names;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let s = String::from_utf16_lossy(&entry.szExeFile[..len]);
                names.push(s.trim_end_matches(".exe").to_ascii_lowercase());
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    names
}

/// True if any Easy Anti-Cheat related process is running.
pub fn eac_running() -> Option<String> {
    running_processes()
        .into_iter()
        .find(|n| n.starts_with("easyanticheat") || n == "start_protected_game" || n == "eac_launcher")
}
