mod cli;
mod platform;

use std::process::ExitCode;

use cli::Action;

fn run() -> Result<(), String> {
    let action = match cli::parse_args() {
        Ok(a) => a,
        Err(err) => {
            cli::print_usage();
            return Err(err);
        }
    };

    match action {
        Action::Help => {
            cli::print_usage();
            Ok(())
        }
        Action::List => {
            let procs = platform::list_processes()?;
            if procs.is_empty() {
                println!("No target processes found.");
                return Ok(());
            }
            if cfg!(target_os = "linux") {
                println!("{:<8} {:<30} WINEPREFIX", "PID", "EXECUTABLE");
            } else {
                println!("{:<8} EXECUTABLE", "PID");
            }
            for p in &procs {
                if let Some(extra) = &p.extra {
                    println!("{:<8} {:<30} {}", p.pid, p.name, extra);
                } else {
                    println!("{:<8} {}", p.pid, p.name);
                }
            }
            Ok(())
        }
        Action::Inject {
            target,
            dll,
            method,
            verbose,
        } => platform::inject(&target, &dll, method, verbose),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("[lancet] Error: {err}");
            ExitCode::FAILURE
        }
    }
}
