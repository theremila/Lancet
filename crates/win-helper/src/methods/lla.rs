use std::ffi::CString;

use crate::methods::remote_load_library;

pub fn inject(pid: u32, dll_path: &str) -> Result<u32, String> {
    let c_path = CString::new(dll_path).map_err(|_| "DLL path contains NUL byte".to_string())?;
    remote_load_library(pid, c"LoadLibraryA".to_bytes_with_nul(), c_path.as_bytes_with_nul(), dll_path)
}
