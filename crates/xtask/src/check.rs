use std::process::Command;

use crate::{Result, exec, i18n, qml};

pub fn run() -> Result {
    cargo(&["fmt", "--all", "--check"])?;
    cargo(&[
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])?;
    cargo(&["test", "--workspace", "--quiet"])?;
    cargo(&["deny", "--log-level", "error", "check"])?;
    i18n::run()?;
    qml::run()?;
    println!("all checks passed");
    Ok(())
}

pub fn format() -> Result {
    cargo(&["fmt", "--all"])?;
    qml::format()
}

fn cargo(args: &[&str]) -> Result {
    exec(Command::new("cargo").args(args))
}
