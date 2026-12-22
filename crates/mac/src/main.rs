//! The `mac` command.

mod askpass;
mod capture;
mod claude;
mod clean;
mod restore;
mod shell;
mod volume;

use std::{env, process::ExitCode};

const USAGE: &str = "usage: mac <capture|volume|clean|restore|shell|askpass|claude|paths>";

fn main() -> ExitCode {
    let result = match env::args().nth(1).as_deref() {
        Some("capture") => capture::run(),
        Some("volume") => volume::run(),
        Some("clean") => clean::run(),
        Some("restore") => restore::run(),
        Some("shell") => shell::run(),
        Some("askpass") => askpass::run(),
        Some("claude") => claude::run(),
        Some("paths") => paths(),
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn paths() -> Result<(), String> {
    let dir = macdots_proto::paths::config_dir().ok_or("HOME is not set")?;
    println!("{}", dir.display());
    Ok(())
}
