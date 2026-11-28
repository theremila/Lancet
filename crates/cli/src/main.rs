mod cli;
mod inject;
mod procfs;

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
            let procs = procfs::discover()?;
            if procs.is_empty() {
                println!("No running Wine/Proton processes found.");
                return Ok(());
            }
            println!("{:<8} {:<30} {}", "PID", "EXECUTABLE", "WINEPREFIX");
            for p in &procs {
                let prefix = p
                    .env
                    .get("WINEPREFIX")
                    .map(String::as_str)
                    .unwrap_or("<unset>");
                println!("{:<8} {:<30} {}", p.linux_pid, p.exe_name, prefix);
            }
            Ok(())
        }
        Action::Inject {
            target,
            dll,
            method,
            verbose,
        } => {
            let procs = procfs::discover()?;
            let proc_target = procfs::find_target(procs, &target)?;
            inject::inject(&proc_target, &dll, method, verbose)
        }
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
