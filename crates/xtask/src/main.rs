//! Development tasks: `cargo xtask <task>`.

mod check;
mod i18n;
mod qml;

use std::{
    env,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

type Result<T = ()> = std::result::Result<T, String>;

const USAGE: &str = "usage: cargo xtask <check|format|i18n|qml>";

fn main() -> ExitCode {
    let result = match env::args().nth(1).as_deref() {
        Some("check") => check::run(),
        Some("format") => check::format(),
        Some("i18n") => i18n::run(),
        Some("qml") => qml::run(),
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

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs a command from the project root and fails if it does.
fn exec(command: &mut Command) -> Result {
    println!("> {command:?}");
    let status = command
        .current_dir(root())
        .status()
        .map_err(|error| format!("{command:?}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?}: {status}"))
    }
}
