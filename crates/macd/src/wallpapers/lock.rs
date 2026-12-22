//! What else follows the wallpaper: the picture of the lock screen and the new tabs of Firefox.

use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    sync::Mutex,
    time::UNIX_EPOCH,
};

use macdots_proto::{message::Event, paths};

use crate::{files, settings};

/// Two changes in a row must not write the same files at the same time.
static WORKING: Mutex<()> = Mutex::new(());

/// The one chosen in Settings; otherwise the wallpaper, blurred.
pub fn event() -> Event {
    let find = || {
        let chosen = PathBuf::from(settings::load()?.lock_wallpaper);
        if chosen.is_file() {
            return Ok(Some(chosen));
        }
        let picture = picture()?;
        if !picture.is_file() {
            refresh()?;
        }
        Ok(picture.is_file().then_some(picture))
    };
    match find() {
        Ok(path) => Event::LockPicture {
            path: path.map(|path| path.display().to_string()),
        },
        Err(message) => Event::Error { message },
    }
}

/// Takes a second or two, so nobody waits for it.
pub fn refresh() -> Result<(), String> {
    let _working = WORKING.lock().unwrap_or_else(|broken| broken.into_inner());
    let Some(image) = super::current() else {
        return Ok(());
    };
    let picture = picture()?;
    let mark = picture.with_extension("source");
    let key = key(&image)?;
    if picture.is_file() && fs::read_to_string(&mark).is_ok_and(|old| old == key) {
        return Ok(());
    }
    convert(
        &image,
        &picture,
        "jpg",
        "960x960",
        &["-resize", "960x", "-blur", "0x4", "-quality", "88"],
    )?;
    // For hyprlock, which takes over if the lock screen fails and only reads PNG.
    convert(
        &image,
        &paths::wallpaper_state_dir()
            .ok_or("HOME is not set")?
            .join("bloqueo.png"),
        "png",
        "2560x1440",
        &[
            "-resize",
            "2560x1440>",
            "-define",
            "png:compression-level=1",
        ],
    )?;
    firefox(&image)?;
    files::write(&mark, &key)
}

fn picture() -> Result<PathBuf, String> {
    Ok(paths::cache_dir()
        .ok_or("HOME is not set")?
        .join("macdots/lock.jpg"))
}

/// The same name may have another image tomorrow.
fn key(image: &Path) -> Result<String, String> {
    let changed = fs::metadata(image)
        .and_then(|metadata| metadata.modified())
        .map_err(|error| format!("{}: {error}", image.display()))?
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    Ok(format!("{}\n{}\n", image.display(), changed.as_nanos()))
}

fn convert(
    from: &Path,
    to: &Path,
    format: &str,
    hint: &str,
    changes: &[&str],
) -> Result<(), String> {
    let dir = to.parent().ok_or("no folder")?;
    fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let temporary = dir.join(format!(".macdots.{}.{format}", process::id()));
    // Only the first frame of a GIF.
    let mut source = OsString::from(from);
    source.push("[0]");
    let mut target = OsString::from(format!("{format}:"));
    target.push(&temporary);
    let output = Command::new("nice")
        .args(["-n", "10", "magick", "-limit", "thread", "2", "-define"])
        .arg(format!("jpeg:size={hint}"))
        .arg(source)
        .arg("-auto-orient")
        .args(changes)
        .arg(target)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("magick: {error}"))?;
    if !output.status.success() {
        // It may not have got to create it.
        let _ = fs::remove_file(&temporary);
        return Err(format!(
            "magick: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    fs::rename(&temporary, to).map_err(|error| format!("{}: {error}", to.display()))
}

/// Only in the profiles that already have an image of their own in the new tabs.
fn firefox(image: &Path) -> Result<(), String> {
    let profiles = paths::config_home()
        .ok_or("HOME is not set")?
        .join("mozilla/firefox");
    for profile in fs::read_dir(profiles).into_iter().flatten().flatten() {
        let library = profile.path().join("wallpaper/library");
        for file in fs::read_dir(&library).into_iter().flatten().flatten() {
            if !file.file_name().to_string_lossy().starts_with("v1-custom-")
                || !file.path().is_file()
            {
                continue;
            }
            let temporary = library.join(format!(".macdots.{}", process::id()));
            fs::copy(image, &temporary)
                .and_then(|_| fs::rename(&temporary, file.path()))
                .map_err(|error| format!("{}: {error}", file.path().display()))?;
        }
    }
    Ok(())
}
