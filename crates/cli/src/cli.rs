use std::env;
use std::path::PathBuf;

use lancet_core::{Method, Target};

const USAGE: &str = "\
lancet — inject a Windows DLL into a running process (Windows & Linux/Proton)

Usage:
  lancet -p <process.exe> -d <mod.dll> [-m lla|llw] [-v]
  lancet --pid <pid> -d <mod.dll> [-m lla|llw] [-v]
  lancet --list

Options:
  -p, --process <name>   Target executable name
      --pid <pid>        Target process PID
  -d, --dll <path>       Path to the .dll to inject
  -m, --method <lla|llw> Injection method (default: lla)
  -l, --list             List running target processes
  -v, --verbose          Print extra runtime details
  -h, --help             Show this help
";

#[derive(Debug)]
pub enum Action {
    Help,
    List,
    Inject {
        target: Target,
        dll: PathBuf,
        method: Method,
        verbose: bool,
    },
}

pub fn parse_args() -> Result<Action, String> {
    let mut args = env::args().skip(1);
    let mut process: Option<String> = None;
    let mut pid: Option<u32> = None;
    let mut dll: Option<PathBuf> = None;
    let mut method = Method::LoadLibraryA;
    let mut list = false;
    let mut verbose = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-p" | "--process" => process = Some(next_val(&mut args, "--process")?),
            "--pid" => {
                let raw = next_val(&mut args, "--pid")?;
                pid = Some(
                    raw.parse::<u32>()
                        .map_err(|_| format!("invalid --pid '{raw}'"))?,
                );
            }
            "-d" | "--dll" => dll = Some(PathBuf::from(next_val(&mut args, "--dll")?)),
            "-m" | "--method" => method = Method::parse(&next_val(&mut args, "--method")?)?,
            "-l" | "--list" => list = true,
            "-v" | "--verbose" => verbose = true,
            "-h" | "--help" => return Ok(Action::Help),
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    if list {
        return Ok(Action::List);
    }

    let target = match (pid, process) {
        (Some(p), _) => Target::Pid(p),
        (None, Some(name)) => Target::Name(name),
        (None, None) => return Err("missing --process <name> or --pid <pid>".into()),
    };

    let dll = dll.ok_or_else(|| "missing --dll <path>".to_string())?;
    if !dll.is_file() {
        return Err(format!("DLL not found: {}", dll.display()));
    }

    Ok(Action::Inject {
        target,
        dll,
        method,
        verbose,
    })
}

pub fn print_usage() {
    print!("{USAGE}");
}

fn next_val(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    args.next()
        .ok_or_else(|| format!("{flag} requires a value"))
}
