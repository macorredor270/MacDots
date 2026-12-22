//! `~/.face`: the picture of the lock screen, of SDDM and of the chat.

use std::{ffi::OsString, fs, path::Path, process};

use macdots_proto::paths;

use crate::magick;

const SIZE: u32 = 512;
/// A picture of a camera takes 10 or 20.
const MAX_MEGABYTES: u64 = 40;

/// The square starts at `x`, `y` and measures `side`: from 0 to 1, of the width, of the height
/// and of the shortest side.
pub fn set(path: &Path, x: f64, y: f64, side: f64) -> Result<(), String> {
    if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) || !(0.05..=1.0).contains(&side) {
        return Err("wrong crop".into());
    }
    let size = fs::metadata(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .len();
    if size > MAX_MEGABYTES * 1024 * 1024 {
        return Err(format!("{}: too large", path.display()));
    }
    let face = paths::home().ok_or("HOME is not set")?.join(".face");
    let temporary = face.with_file_name(format!(".face.{}", process::id()));
    let mut target = OsString::from("png:");
    target.push(&temporary);
    let square = format!("%[fx:round(min(w,h)*{side})]");
    let crop = format!("{square}x{square}+%[fx:floor(w*{x})]+%[fx:floor(h*{y})]");
    let resize = format!("{SIZE}x{SIZE}!");
    magick::run(
        path,
        "jpeg:size=2048x2048",
        &[
            "-auto-orient",
            "-crop",
            &crop,
            "+repage",
            "-resize",
            &resize,
            "-strip",
        ],
        &target,
        &temporary,
    )?;
    fs::rename(&temporary, &face).map_err(|error| format!("{}: {error}", face.display()))
}
