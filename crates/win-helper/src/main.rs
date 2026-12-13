use std::env;
use std::process::ExitCode;

use lancet_core::Method;
use win_helper::{methods, process};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 {
        eprintln!("Usage: win-helper.exe <lla|llw> <process_name> <dll_path>");
        return ExitCode::FAILURE;
    }

    let method = match Method::parse(&args[1]) {
        Ok(m) => m,
        Err(err) => {
            eprintln!("[lancet-helper] {err}");
            return ExitCode::FAILURE;
        }
    };

    let process_name = &args[2];
    let dll_path = &args[3];

    let pid = match process::find_pid_by_name(process_name) {
        Ok(pid) => pid,
        Err(err) => {
            eprintln!("[lancet-helper] {err}");
            return ExitCode::FAILURE;
        }
    };

    println!(
        "[lancet-helper] Target {process_name} (Wine PID {pid}), injecting via {}...",
        method.as_str()
    );
    match methods::inject(pid, dll_path, method) {
        Ok(module_lo) => {
            println!("[lancet-helper] Injected OK (HMODULE low32=0x{module_lo:08X})");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("[lancet-helper] {err}");
            ExitCode::FAILURE
        }
    }
}
