use std::ffi::c_void;
use std::mem::{self, size_of};

use lancet_core::{ProcessEntry, Target, find_by_target};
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

pub fn win_err(call: &str) -> String {
    format!("{call} failed (err={})", unsafe { GetLastError() })
}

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

pub fn list_processes() -> Result<Vec<ProcessEntry>, String> {
    let mut procs = Vec::new();
    unsafe {
        let raw_snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if raw_snap == INVALID_HANDLE_VALUE {
            return Err(win_err("CreateToolhelp32Snapshot"));
        }
        let snapshot = OwnedHandle(raw_snap);

        let mut entry: PROCESSENTRY32W = mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot.0, &mut entry) == 0 {
            return Err(win_err("Process32FirstW"));
        }

        loop {
            let len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            procs.push(ProcessEntry {
                pid: entry.th32ProcessID,
                name: String::from_utf16_lossy(&entry.szExeFile[..len]),
                extra: None,
            });
            if Process32NextW(snapshot.0, &mut entry) == 0 {
                break;
            }
        }
    }
    procs.sort_by_key(|p| p.pid);
    Ok(procs)
}

pub fn find_target(target: &Target) -> Result<ProcessEntry, String> {
    find_by_target(list_processes()?, target, |p| p.pid, |p| &p.name)
}

pub fn find_pid_by_name(target: &str) -> Result<u32, String> {
    find_target(&Target::Name(target.to_owned())).map(|p| p.pid)
}

pub fn open_target(pid: u32) -> Result<OwnedHandle, String> {
    let access = PROCESS_CREATE_THREAD
        | PROCESS_QUERY_INFORMATION
        | PROCESS_VM_OPERATION
        | PROCESS_VM_WRITE
        | PROCESS_VM_READ;

    let raw = unsafe { OpenProcess(access, 0, pid) };
    if raw.is_null() {
        return Err(win_err(&format!("OpenProcess(pid={pid})")));
    }
    Ok(OwnedHandle(raw))
}
