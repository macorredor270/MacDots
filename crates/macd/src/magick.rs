//! `ImageMagick`, without hurry: the desktop goes first.

use std::{
    ffi::{OsStr, OsString},
    fs,
    path::Path,
    process::{Command, Stdio},
};

/// `hint` is the size that is enough: a JPEG is read faster. Writes in `target`, which is `temporary` with its format in front. If it fails, `temporary`
/// is removed.
pub fn run(
    source: &Path,
    hint: &str,
    changes: &[&str],
    target: &OsStr,
    temporary: &Path,
) -> Result<(), String> {
    // Only the first frame of a GIF.
    let mut first = OsString::from(source);
    first.push("[0]");
    let output = Command::new("nice")
        .args([
            "-n", "10", "magick", "-limit", "thread", "2", "-define", hint,
        ])
        .arg(first)
        .args(changes)
        .arg(target)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("magick: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    // It may not have got to create it.
    let _ = fs::remove_file(temporary);
    let message = String::from_utf8_lossy(&output.stderr);
    Err(format!("magick: {}", message.trim()))
}
