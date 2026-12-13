mod procfs;
mod wine;

use std::path::Path;

use lancet_core::{Method, ProcessEntry, Target};

pub fn list_processes() -> Result<Vec<ProcessEntry>, String> {
    let procs = procfs::discover()?;
    Ok(procs
        .into_iter()
        .map(|p| {
            let prefix = p
                .env
                .get("WINEPREFIX")
                .cloned()
                .unwrap_or_else(|| "<unset>".into());
            ProcessEntry {
                pid: p.linux_pid,
                name: p.exe_name,
                extra: Some(prefix),
            }
        })
        .collect())
}

pub fn inject(target: &Target, dll: &Path, method: Method, verbose: bool) -> Result<(), String> {
    let procs = procfs::discover()?;
    let proc_target = procfs::find_target(procs, target)?;
    wine::inject(&proc_target, dll, method, verbose)
}
