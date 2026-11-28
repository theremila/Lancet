use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cli::Method;
use crate::procfs::WineProcess;

const EMBEDDED_HELPER: &[u8] =
    include_bytes!("../../../target/x86_64-pc-windows-msvc/release/win-helper.exe");

pub fn inject(target: &WineProcess, dll: &Path, method: Method, verbose: bool) -> Result<(), String> {
    let helper_path = extract_helper()?;
    let wine_dll = linux_to_wine_path(dll)?;

    println!(
        "[lancet] Target: {} (PID {})",
        target.exe_name, target.linux_pid
    );
    println!("[lancet] Method: {}", method.as_str());
    println!("[lancet] DLL:    {wine_dll}");
    if verbose {
        println!("[lancet] Cmd0:   {}", target.cmdline_arg0);
        println!("[lancet] Wine:   {}", target.wine_bin.display());
        if let Some(pfx) = target.env.get("WINEPREFIX") {
            println!("[lancet] Prefix: {pfx}");
        }
    }

    let mut cmd = Command::new(&target.wine_bin);
    cmd.arg(&helper_path)
        .arg(method.as_str())
        .arg(&target.exe_name)
        .arg(&wine_dll);

    for (k, v) in &target.env {
        if should_forward_env(k) {
            cmd.env(k, v);
        }
    }
    cmd.env("WINEDEBUG", "-all");

    let status = cmd
        .status()
        .map_err(|e| format!("failed to launch '{}': {e}", target.wine_bin.display()))?;

    if !status.success() {
        return Err(format!("injection helper exited with {status}"));
    }

    Ok(())
}

fn extract_helper() -> Result<PathBuf, String> {
    let user = env::var("USER").unwrap_or_else(|_| "user".into());
    let dir = env::temp_dir().join(format!("lancet-{user}"));
    fs::create_dir_all(&dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))?;

    let helper_path = dir.join("win-helper.exe");
    let up_to_date = fs::read(&helper_path)
        .map(|existing| existing == EMBEDDED_HELPER)
        .unwrap_or(false);

    if !up_to_date {
        fs::write(&helper_path, EMBEDDED_HELPER)
            .map_err(|e| format!("failed to write {}: {e}", helper_path.display()))?;
    }

    Ok(helper_path)
}

fn linux_to_wine_path(path: &Path) -> Result<String, String> {
    let abs = fs::canonicalize(path)
        .map_err(|e| format!("failed to resolve '{}': {e}", path.display()))?;
    let s = abs
        .to_str()
        .ok_or_else(|| format!("non-UTF8 path: {}", abs.display()))?;
    Ok(format!("Z:{}", s.replace('/', "\\")))
}

fn should_forward_env(key: &str) -> bool {
    if matches!(
        key,
        "WINESERVERSOCKET"
            | "WINELOADERNOEXEC"
            | "WINEPRELOADRESERVE"
            | "WINE_LD_PRELOAD"
            | "WINEDLLOVERRIDES"
            | "LD_PRELOAD"
    ) {
        return false;
    }

    key.starts_with("WINE")
        || key.starts_with("PROTON")
        || key.starts_with("STEAM_COMPAT")
        || matches!(
            key,
            "DISPLAY" | "WAYLAND_DISPLAY" | "XDG_RUNTIME_DIR" | "DBUS_SESSION_BUS_ADDRESS"
        )
}
