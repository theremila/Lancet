use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use lancet_core::{Target, find_by_target};

pub struct WineProcess {
    pub linux_pid: u32,
    pub exe_name: String,
    pub cmdline_arg0: String,
    pub wine_bin: PathBuf,
    pub env: HashMap<String, String>,
}

pub fn discover() -> Result<Vec<WineProcess>, String> {
    let entries = fs::read_dir("/proc").map_err(|e| format!("failed to read /proc: {e}"))?;
    let mut procs = Vec::new();

    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };

        let Ok(exe_path) = fs::read_link(entry.path().join("exe")) else {
            continue;
        };
        if !is_wine_binary(&exe_path) {
            continue;
        }

        let Some(arg0) = read_arg0(&entry.path()) else {
            continue;
        };
        let Some(env) = read_environ(pid) else {
            continue;
        };
        let Some(wine_bin) = resolve_wine_binary(&exe_path, &env) else {
            continue;
        };

        procs.push(WineProcess {
            linux_pid: pid,
            exe_name: arg0.rsplit(['\\', '/']).next().unwrap_or(&arg0).to_owned(),
            cmdline_arg0: arg0,
            wine_bin,
            env,
        });
    }

    procs.sort_by_key(|p| p.linux_pid);
    Ok(procs)
}

pub fn find_target(procs: Vec<WineProcess>, target: &Target) -> Result<WineProcess, String> {
    find_by_target(procs, target, |p| p.linux_pid, |p| &p.exe_name)
}

fn is_wine_binary(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|n| n.to_str()),
        Some("wine64-preloader" | "wine-preloader" | "wine64" | "wine")
    )
}

fn read_arg0(proc_dir: &Path) -> Option<String> {
    let raw = fs::read(proc_dir.join("cmdline")).ok()?;
    let arg0 = raw.split(|&b| b == 0).next()?;
    (!arg0.is_empty()).then(|| String::from_utf8_lossy(arg0).into_owned())
}

fn read_environ(pid: u32) -> Option<HashMap<String, String>> {
    let raw = fs::read(format!("/proc/{pid}/environ")).ok()?;
    let mut map = HashMap::new();
    for entry in raw.split(|&b| b == 0) {
        if let Some((k, v)) = String::from_utf8_lossy(entry).split_once('=') {
            map.insert(k.to_string(), v.to_string());
        }
    }
    Some(map)
}

fn first_existing(base: &Path, rels: &[&str]) -> Option<PathBuf> {
    rels.iter().map(|rel| base.join(rel)).find(|p| p.is_file())
}

fn resolve_wine_binary(exe_path: &Path, env: &HashMap<String, String>) -> Option<PathBuf> {
    for ancestor in exe_path.ancestors().take(5) {
        if let Some(p) = first_existing(ancestor, &["bin/wine64", "bin/wine", "wine64", "wine"]) {
            return Some(p);
        }
    }

    if let Some(p) = env
        .get("WINELOADER")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
    {
        return Some(p);
    }

    env.get("STEAM_COMPAT_TOOL_PATHS")?
        .split(':')
        .find_map(|base| {
            first_existing(
                Path::new(base),
                &["files/bin/wine64", "files/bin/wine", "dist/bin/wine64"],
            )
        })
}
