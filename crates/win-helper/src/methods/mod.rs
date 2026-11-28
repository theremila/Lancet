pub mod lla;
pub mod llw;

use std::ffi::c_void;
use std::mem;

use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx};
use windows_sys::Win32::System::Threading::{
    CreateRemoteThread, GetExitCodeThread, INFINITE, WaitForSingleObject,
};

use crate::process::{OwnedHandle, RemoteAlloc, open_target};

#[derive(Clone, Copy)]
pub enum Method {
    LoadLibraryA,
    LoadLibraryW,
}

impl Method {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.to_ascii_lowercase().as_str() {
            "lla" | "loadlibrarya" => Ok(Self::LoadLibraryA),
            "llw" | "loadlibraryw" => Ok(Self::LoadLibraryW),
            other => Err(format!("unsupported method '{other}' (expected lla or llw)")),
        }
    }
}

pub fn inject(pid: u32, dll_path: &str, method: Method) -> Result<u32, String> {
    match method {
        Method::LoadLibraryA => lla::inject(pid, dll_path),
        Method::LoadLibraryW => llw::inject(pid, dll_path),
    }
}

pub(crate) fn remote_load_library(
    pid: u32,
    export_name: &[u8],
    payload: &[u8],
    dll_path: &str,
) -> Result<u32, String> {
    let process = open_target(pid)?;

    unsafe {
        let kernel32 = GetModuleHandleA(b"kernel32.dll\0".as_ptr());
        if kernel32.is_null() {
            return Err(format!(
                "GetModuleHandleA(kernel32.dll) failed (err={})",
                GetLastError()
            ));
        }

        let Some(load_library) = GetProcAddress(kernel32, export_name.as_ptr()) else {
            return Err(format!("GetProcAddress failed (err={})", GetLastError()));
        };

        let remote_ptr = VirtualAllocEx(
            process.0,
            std::ptr::null(),
            payload.len(),
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        );
        if remote_ptr.is_null() {
            return Err(format!("VirtualAllocEx failed (err={})", GetLastError()));
        }
        let remote = RemoteAlloc {
            process: process.0,
            ptr: remote_ptr,
        };

        let mut written = 0usize;
        if WriteProcessMemory(
            process.0,
            remote.ptr,
            payload.as_ptr().cast::<c_void>(),
            payload.len(),
            &mut written,
        ) == 0
        {
            return Err(format!(
                "WriteProcessMemory failed (err={})",
                GetLastError()
            ));
        }

        let start: unsafe extern "system" fn(*mut c_void) -> u32 = mem::transmute(load_library);
        let raw_thread = CreateRemoteThread(
            process.0,
            std::ptr::null(),
            0,
            Some(start),
            remote.ptr,
            0,
            std::ptr::null_mut(),
        );
        if raw_thread.is_null() {
            return Err(format!(
                "CreateRemoteThread failed (err={})",
                GetLastError()
            ));
        }
        let thread = OwnedHandle(raw_thread);

        WaitForSingleObject(thread.0, INFINITE);

        let mut exit_code = 0u32;
        GetExitCodeThread(thread.0, &mut exit_code);

        if exit_code == 0 {
            return Err(format!(
                "LoadLibrary returned NULL for '{dll_path}' (missing dependency or invalid path)"
            ));
        }

        Ok(exit_code)
    }
}
