use std::ffi::c_void;
use std::mem::{self, size_of};

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Memory::{MEM_RELEASE, VirtualFreeEx};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_CREATE_THREAD, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION,
    PROCESS_VM_READ, PROCESS_VM_WRITE,
};

pub struct OwnedHandle(pub HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

pub struct RemoteAlloc {
    pub process: HANDLE,
    pub ptr: *mut c_void,
}

impl Drop for RemoteAlloc {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                VirtualFreeEx(self.process, self.ptr, 0, MEM_RELEASE);
            }
        }
    }
}

pub fn find_pid_by_name(target: &str) -> Result<u32, String> {
    let target_lower = target.to_ascii_lowercase();

    unsafe {
        let raw_snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if raw_snap == INVALID_HANDLE_VALUE {
            return Err(format!(
                "CreateToolhelp32Snapshot failed (err={})",
                GetLastError()
            ));
        }
        let snapshot = OwnedHandle(raw_snap);

        let mut entry: PROCESSENTRY32W = mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot.0, &mut entry) == 0 {
            return Err(format!("Process32FirstW failed (err={})", GetLastError()));
        }

        loop {
            let len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
            if name.to_ascii_lowercase() == target_lower {
                return Ok(entry.th32ProcessID);
            }
            if Process32NextW(snapshot.0, &mut entry) == 0 {
                break;
            }
        }
    }

    Err(format!("process '{target}' not found inside Wine prefix"))
}

pub fn open_target(pid: u32) -> Result<OwnedHandle, String> {
    let access = PROCESS_CREATE_THREAD
        | PROCESS_QUERY_INFORMATION
        | PROCESS_VM_OPERATION
        | PROCESS_VM_WRITE
        | PROCESS_VM_READ;

    let raw = unsafe { OpenProcess(access, 0, pid) };
    if raw.is_null() {
        return Err(format!(
            "OpenProcess(pid={pid}) failed (err={})",
            unsafe { GetLastError() }
        ));
    }
    Ok(OwnedHandle(raw))
}
