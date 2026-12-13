use std::fs;
use std::path::Path;

pub const APP_NAME: &str = "lancet";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    LoadLibraryA,
    LoadLibraryW,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LoadLibraryA => "lla",
            Self::LoadLibraryW => "llw",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.to_ascii_lowercase().as_str() {
            "lla" | "loadlibrarya" => Ok(Self::LoadLibraryA),
            "llw" | "loadlibraryw" => Ok(Self::LoadLibraryW),
            other => Err(format!("unsupported method '{other}' (use 'lla' or 'llw')")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Name(String),
    Pid(u32),
}

#[derive(Debug, Clone)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub extra: Option<String>,
}

pub fn matches_exe_name(candidate: &str, query: &str) -> bool {
    let cand = candidate.to_ascii_lowercase();
    let needle = query.to_ascii_lowercase();
    cand == needle || (!needle.ends_with(".exe") && cand == format!("{needle}.exe"))
}

pub fn find_by_target<T>(
    items: Vec<T>,
    target: &Target,
    pid_of: impl Fn(&T) -> u32,
    name_of: impl Fn(&T) -> &str,
) -> Result<T, String> {
    match target {
        Target::Pid(pid) => items
            .into_iter()
            .find(|item| pid_of(item) == *pid)
            .ok_or_else(|| format!("process with PID {pid} not found")),
        Target::Name(name) => items
            .into_iter()
            .find(|item| matches_exe_name(name_of(item), name))
            .ok_or_else(|| {
                format!(
                    "process '{name}' not found (run `{APP_NAME} --list` to check active processes)"
                )
            }),
    }
}

pub fn canonical_utf8(path: &Path) -> Result<String, String> {
    let abs = fs::canonicalize(path)
        .map_err(|e| format!("failed to resolve '{}': {e}", path.display()))?;
    abs.to_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("non-UTF8 path: {}", abs.display()))
}
