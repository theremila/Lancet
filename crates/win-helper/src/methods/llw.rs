use crate::methods::remote_load_library;

pub fn inject(pid: u32, dll_path: &str) -> Result<u32, String> {
    let mut bytes = Vec::with_capacity((dll_path.len() + 1) * 2);
    for unit in dll_path.encode_utf16().chain(std::iter::once(0)) {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    remote_load_library(pid, b"LoadLibraryW\0", &bytes, dll_path)
}
