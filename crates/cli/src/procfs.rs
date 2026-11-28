use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::cli::Target;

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
            exe_name: windows_basename(&arg0),
            cmdline_arg0: arg0,
            wine_bin,
            env,
        });
    }

    procs.sort_by_key(|p| p.linux_pid);
    Ok(procs)
}

pub fn find_target(procs: Vec<WineProcess>, target: &Target) -> Result<WineProcess, String> {
    match target {
        Target::Pid(pid) => procs
            .into_iter()
            .find(|p| p.linux_pid == *pid)
            .ok_or_else(|| format!("Wine/Proton process with PID {pid} not found")),
        Target::Name(name) => {
            let needle = name.to_ascii_lowercase();
            let with_ext = if needle.ends_with(".exe") {
                needle.clone()
            } else {
                format!("{needle}.exe")
            };
            procs
                .into_iter()
                .find(|p| {
                    let exe = p.exe_name.to_ascii_lowercase();
                    exe == needle || exe == with_ext
                })
                .ok_or_else(|| {
                    format!(
                        "process '{name}' not found (run `lancet --list` to check active processes)"
                    )
                })
        }
    }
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
    if arg0.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(arg0).into_owned())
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

fn resolve_wine_binary(exe_path: &Path, env: &HashMap<String, String>) -> Option<PathBuf> {
    for ancestor in exe_path.ancestors().take(5) {
        for rel in ["bin/wine64", "bin/wine", "wine64", "wine"] {
            let p = ancestor.join(rel);
            if p.is_file() {
                return Some(p);
            }
        }
    }

    if let Some(loader) = env.get("WINELOADER") {
        let p = PathBuf::from(loader);
        if p.is_file() {
            return Some(p);
        }
    }

    if let Some(paths) = env.get("STEAM_COMPAT_TOOL_PATHS") {
        for base in paths.split(':') {
            for rel in ["files/bin/wine64", "files/bin/wine", "dist/bin/wine64"] {
                let p = Path::new(base).join(rel);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }

    None
}

fn windows_basename(arg0: &str) -> String {
    arg0.rsplit(['\\', '/']).next().unwrap_or(arg0).to_string()
}
