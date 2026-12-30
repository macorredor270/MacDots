//! `~/.face`: the picture of the lock screen, of SDDM and of the chat.

use std::{
    ffi::OsString,
    fs,
    path::Path,
    process,
    sync::atomic::{AtomicU64, Ordering},
};

use macdots_proto::paths;

use crate::magick;

const SIZE: u32 = 512;
/// A picture of a camera takes 10 or 20.
const MAX_MEGABYTES: u64 = 40;
const EXTENSIONS: [&str; 11] = [
    "png", "jpg", "jpeg", "webp", "gif", "bmp", "avif", "heic", "heif", "tif", "tiff",
];
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// The square starts at `x`, `y` and measures `side`: from 0 to 1, of the width, of the height
/// and of the shortest side.
pub fn set(path: &Path, x: f64, y: f64, side: f64) -> Result<(), String> {
    if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) || !(0.05..=1.0).contains(&side) {
        return Err("wrong crop".into());
    }
    if !path.is_absolute()
        || !path.extension().is_some_and(|ext| {
            EXTENSIONS
                .iter()
                .any(|allowed| ext.eq_ignore_ascii_case(allowed))
        })
    {
        return Err(format!("{}: not an image", path.display()));
    }
    let meta = fs::metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("{}: not a regular file", path.display()));
    }
    if meta.len() > MAX_MEGABYTES * 1024 * 1024 {
        return Err(format!("{}: too large", path.display()));
    }
    let face = paths::home().ok_or("HOME is not set")?.join(".face");
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let temporary = face.with_file_name(format!(".face.{}.{seq}", process::id()));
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
    if let Err(error) = fs::rename(&temporary, &face) {
        let _ = fs::remove_file(&temporary);
        return Err(format!("{}: {error}", face.display()));
    }
    Ok(())
}
