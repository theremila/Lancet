#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

use std::path::Path;

use lancet_core::{APP_NAME, Method, ProcessEntry, Target};

pub(crate) fn print_inject_summary(name: &str, pid: u32, method: Method, dll: &str) {
    println!("[{APP_NAME}] Target: {name} (PID {pid})");
    println!("[{APP_NAME}] Method: {}", method.as_str());
    println!("[{APP_NAME}] DLL:    {dll}");
}

pub fn list_processes() -> Result<Vec<ProcessEntry>, String> {
    #[cfg(target_os = "linux")]
    return linux::list_processes();
    #[cfg(target_os = "windows")]
    return windows::list_processes();
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    Err("unsupported platform".into())
}

pub fn inject(target: &Target, dll: &Path, method: Method, verbose: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return linux::inject(target, dll, method, verbose);
    #[cfg(target_os = "windows")]
    return windows::inject(target, dll, method, verbose);
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = (target, dll, method, verbose);
        Err("unsupported platform".into())
    }
}
