//! Installer. This skeleton only lists what it would do: it never changes the system.

mod hardware;
mod migrate;
mod phases;
mod progress;

use std::{env, process::ExitCode};

fn main() -> ExitCode {
    if env::args().nth(1).as_deref() != Some("--dry-run") {
        eprintln!("installing is not implemented yet; use --dry-run");
        return ExitCode::FAILURE;
    }
    let steps = hardware::STEPS
        .iter()
        .chain(phases::STEPS)
        .chain(migrate::STEPS);
    let total = steps.clone().count();
    for (index, step) in steps.enumerate() {
        progress::show(index + 1, total, step);
    }
    if let Some(dir) = macdots_proto::paths::config_dir() {
        println!("settings: {}", dir.display());
    }
    ExitCode::SUCCESS
}
