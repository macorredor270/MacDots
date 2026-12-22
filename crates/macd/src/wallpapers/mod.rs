use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, UNIX_EPOCH},
};

use macdots_proto::{message::Event, paths};

use crate::{files, theme};

const EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];
const MAX_DEPTH: usize = 32;

pub fn event() -> Event {
    match folders() {
        Ok(folders) => Event::Wallpapers {
            paths: scan(&folders, state("subcarpetas").as_deref() == Some("si")),
            folders,
        },
        Err(message) => Event::Error { message },
    }
}

pub fn set_folders(folders: &[String]) -> Event {
    let save = || {
        if let Some(bad) = folders
            .iter()
            .find(|folder| folder.contains(['\n', '\r']) || !Path::new(folder).is_dir())
        {
            return Err(format!("not a folder: {bad}"));
        }
        let dir = paths::wallpaper_state_dir().ok_or("HOME is not set")?;
        let lines: String = folders.iter().map(|folder| format!("{folder}\n")).collect();
        files::write(&dir.join("carpetas"), &lines)
    };
    match save() {
        Ok(()) => event(),
        Err(message) => Event::Error { message },
    }
}

/// Puts the image on every screen and takes its colours to the desktop.
pub fn set(path: &str) -> Event {
    let put = || {
        let image = Path::new(path);
        if path.contains(['\n', '\r']) || !image.is_absolute() || !is_wallpaper(image) {
            return Err(format!("not an image: {path}"));
        }
        if !image.is_file() {
            return Err(format!("does not exist: {path}"));
        }
        show(image)?;
        let dir = paths::wallpaper_state_dir().ok_or("HOME is not set")?;
        files::write(&dir.join("actual"), &format!("{path}\n"))?;
        theme::change(image)
    };
    put().unwrap_or_else(|message| Event::Error { message })
}

pub fn current() -> Option<PathBuf> {
    state("actual")
        .map(PathBuf::from)
        .filter(|path| path.is_file())
}

fn state(name: &str) -> Option<String> {
    let text = fs::read_to_string(paths::wallpaper_state_dir()?.join(name)).ok()?;
    let line = text.lines().next()?.trim();
    (!line.is_empty()).then(|| line.into())
}

fn folders() -> Result<Vec<String>, String> {
    let file = paths::wallpaper_state_dir()
        .ok_or("HOME is not set")?
        .join("carpetas");
    if let Ok(text) = fs::read_to_string(file) {
        let lines = text.lines().map(str::trim);
        return Ok(lines
            .filter(|line| !line.is_empty())
            .map(Into::into)
            .collect());
    }
    let pictures = paths::home()
        .ok_or("HOME is not set")?
        .join("Pictures/wallpapers");
    Ok(vec![pictures.display().to_string()])
}

fn show(image: &Path) -> Result<(), String> {
    start_awww()?;
    let resize = match state("modo").as_deref() {
        Some("ajustar") => "fit",
        Some("centrar") => "no",
        _ => "crop",
    };
    let output = Command::new("awww")
        .arg("img")
        .args(["--resize", resize, "--fill-color", "101010"])
        .args(["--transition-type", "fade", "--transition-duration", "0.5"])
        .args([
            "--transition-bezier",
            ".22,1,.36,1",
            "--transition-fps",
            "60",
        ])
        .arg("--")
        .arg(image)
        .output()
        .map_err(|error| format!("awww: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "awww: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn start_awww() -> Result<(), String> {
    let ready = || {
        Command::new("awww")
            .arg("query")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .map_err(|error| format!("awww: {error}"))
    };
    if ready()? {
        return Ok(());
    }
    Command::new("setsid")
        .args(["-f", "awww-daemon"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("awww-daemon: {error}"))?;
    for _ in 0..40 {
        thread::sleep(Duration::from_millis(50));
        if ready()? {
            return Ok(());
        }
    }
    Err("awww-daemon does not answer".into())
}

fn is_wallpaper(path: &Path) -> bool {
    let known = path.extension().is_some_and(|extension| {
        EXTENSIONS
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    });
    // The picture of the lock screen lives in the same folder.
    let avatar = path
        .file_stem()
        .is_some_and(|name| name.to_string_lossy().to_lowercase().starts_with("avatar"));
    known && !avatar
}

/// Images of the folders, newest first and without repeats. Folders that cannot be read
/// (an unplugged disk) are left out.
fn scan(folders: &[String], recursive: bool) -> Vec<String> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut pending: Vec<(PathBuf, usize)> =
        folders.iter().map(|folder| (folder.into(), 0)).collect();
    while let Some((dir, depth)) = pending.pop() {
        // By real path, so links that loop end.
        let Ok(real) = fs::canonicalize(&dir) else {
            continue;
        };
        if !seen.insert(real) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let hidden = entry.file_name().to_string_lossy().starts_with('.');
            let Ok(metadata) = fs::metadata(&path) else {
                continue;
            };
            if hidden {
                continue;
            }
            if metadata.is_dir() {
                if recursive && depth < MAX_DEPTH {
                    pending.push((path, depth + 1));
                }
            } else if is_wallpaper(&path)
                && fs::canonicalize(&path).is_ok_and(|real| seen.insert(real))
                && let Some(text) = path.to_str()
            {
                found.push((metadata.modified().unwrap_or(UNIX_EPOCH), text.to_string()));
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    found.into_iter().map(|(_, path)| path).collect()
}

#[cfg(test)]
mod tests {
    use std::{env, fs, os::unix::fs::symlink, process};

    #[test]
    fn finds_each_image_once() {
        let dir = env::temp_dir().join(format!("macd-walls-{}", process::id()));
        fs::create_dir_all(dir.join("sub")).unwrap();
        for name in [
            "a.PNG",
            "avatar.png",
            "notes.txt",
            ".hidden.png",
            "sub/b.jpg",
        ] {
            fs::write(dir.join(name), "").unwrap();
        }
        symlink(dir.join("a.PNG"), dir.join("again.png")).unwrap();
        symlink(&dir, dir.join("sub/loop")).unwrap();
        let folders = [dir.display().to_string(), "/missing".into()];
        let flat = super::scan(&folders, false).len();
        let deep = super::scan(&folders, true).len();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!((flat, deep), (1, 2));
    }
}
