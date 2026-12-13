use std::path::Path;

use lancet_core::{APP_NAME, Method, ProcessEntry, Target, canonical_utf8};
use win_helper::{methods, process};

use super::print_inject_summary;

pub fn list_processes() -> Result<Vec<ProcessEntry>, String> {
    process::list_processes()
}

pub fn inject(target: &Target, dll: &Path, method: Method, verbose: bool) -> Result<(), String> {
    let proc = process::find_target(target)?;
    let raw = canonical_utf8(dll)?;
    let dll_path = raw.strip_prefix(r"\\?\").unwrap_or(&raw);

    print_inject_summary(&proc.name, proc.pid, method, dll_path);
    if verbose {
        println!("[{APP_NAME}] Mode:   native Windows");
    }

    let module_lo = methods::inject(proc.pid, dll_path, method)?;
    println!("[{APP_NAME}] Injected OK (HMODULE low32=0x{module_lo:08X})");
    Ok(())
}
