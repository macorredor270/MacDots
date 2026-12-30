use std::{
    collections::{BTreeMap, HashSet},
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, UNIX_EPOCH},
};

use macdots_proto::{
    message::{Event, Fit},
    paths,
};

use crate::{files, monitors, theme};

pub mod lock;

const EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];
const MAX_DEPTH: usize = 32;
const MAX_FILES: usize = 5000;
const START_LIMIT: Duration = Duration::from_secs(2);
/// Not in 1.x, which has the same image everywhere.
const SCREENS: &str = "por-pantalla.json";

pub fn event() -> Event {
    match folders() {
        Ok(folders) => Event::Wallpapers {
            paths: scan(&folders, subfolders()),
            folders,
            subfolders: subfolders(),
            fit: fit(),
        },
        Err(message) => Event::Error { message },
    }
}

pub fn set_folders(folders: &[String]) -> Event {
    let change = || {
        if let Some(bad) = folders.iter().find(|folder| {
            let path = Path::new(folder);
            folder.contains(['\n', '\r'])
                || !path.is_absolute()
                || path == Path::new("/")
                || !path.is_dir()
        }) {
            return Err(format!("not a folder: {bad}"));
        }
        let lines: String = folders.iter().map(|folder| format!("{folder}\n")).collect();
        save("carpetas", &lines)
    };
    match change() {
        Ok(()) => event(),
        Err(message) => Event::Error { message },
    }
}

pub fn set_subfolders(on: bool) -> Event {
    let text = if on { "si\n" } else { "no\n" };
    save("subcarpetas", text).map_or_else(|message| Event::Error { message }, |()| event())
}

pub fn set_fit(fit: Fit) -> Event {
    let change = || {
        let name = match fit {
            Fit::Fill => "rellenar",
            Fit::Fit => "ajustar",
            Fit::Center => "centrar",
        };
        save("modo", &format!("{name}\n"))?;
        for (screen, image) in wanted()? {
            show(&image, &screen)?;
        }
        Ok(())
    };
    change().map_or_else(|message| Event::Error { message }, |()| event())
}

/// Puts the image on one screen or on all, and takes its colours to the desktop.
pub fn set(path: &str, screen: Option<&str>) -> Event {
    let put = || {
        let image = Path::new(path);
        if path.contains(['\n', '\r']) || !image.is_absolute() || !is_wallpaper(image) {
            return Err(format!("not an image: {path}"));
        }
        if !image.is_file() {
            return Err(format!("does not exist: {path}"));
        }
        let Some(screen) = screen else {
            show(image, "")?;
            save_screens(&BTreeMap::new())?;
            save("actual", &format!("{path}\n"))?;
            return theme::change(image);
        };
        if !monitors::names()?.iter().any(|name| name == screen) {
            return Err(format!("no such screen: {screen}"));
        }
        show(image, screen)?;
        let mut screens = screens();
        screens.insert(screen.into(), path.into());
        save_screens(&screens)?;
        Ok(theme::event())
    };
    put().unwrap_or_else(|message| Event::Error { message })
}

/// Any other of the folders, on every screen.
pub fn random() -> Event {
    let choose = || {
        let current = current();
        let mut images = scan(&folders()?, subfolders());
        images.retain(|image| Some(Path::new(image)) != current.as_deref());
        // The clock is random enough for a wallpaper.
        let now = UNIX_EPOCH.elapsed().unwrap_or_default().subsec_nanos() as usize / 1000;
        let chosen = now.checked_rem(images.len()).map(|n| images.swap_remove(n));
        chosen.ok_or_else(|| "there are no other wallpapers".to_string())
    };
    choose().map_or_else(
        |message| Event::Error { message },
        |image| set(&image, None),
    )
}

/// Touches only the screens that show something else, so nothing blinks.
pub fn restore() -> Event {
    let put = || {
        let wanted = wanted()?;
        if !wanted.is_empty() {
            let shown = start_awww()?;
            for (screen, image) in wanted {
                if !shows(&shown, &screen, &image) {
                    show(&image, &screen)?;
                }
            }
        }
        // 1.x or a new install may have left other colours in the programs.
        current().map_or_else(|| Ok(theme::event()), |image| theme::change(&image))
    };
    put().unwrap_or_else(|message| Event::Error { message })
}

pub fn current() -> Option<PathBuf> {
    state("actual")
        .map(PathBuf::from)
        .filter(|path| path.is_file())
}

/// Screens with an image of their own that still exists.
pub fn screens() -> BTreeMap<String, String> {
    let saved = paths::wallpaper_state_dir()
        .and_then(|dir| fs::read_to_string(dir.join(SCREENS)).ok())
        .and_then(|text| serde_json::from_str::<BTreeMap<String, String>>(&text).ok());
    let mut screens = saved.unwrap_or_default();
    screens.retain(|_, path| Path::new(path).is_file());
    screens
}

/// The image of each connected screen.
fn wanted() -> Result<Vec<(String, PathBuf)>, String> {
    let (common, mut own) = (current(), screens());
    Ok(monitors::names()?
        .into_iter()
        .filter_map(|name| {
            let image = own.remove(&name).map(PathBuf::from).or(common.clone())?;
            Some((name, image))
        })
        .collect())
}

/// Lines like `: DP-1: 1920x1080, scale: 1, currently displaying: image: /a.png`.
fn shows(query: &str, screen: &str, image: &Path) -> bool {
    query.lines().any(|line| {
        line.trim_start_matches([':', ' '])
            .strip_prefix(screen)
            .and_then(|rest| rest.strip_prefix(':')?.split_once("displaying: image: "))
            .is_some_and(|(_, shown)| Path::new(shown) == image)
    })
}

fn fit() -> Fit {
    match state("modo").as_deref() {
        Some("ajustar") => Fit::Fit,
        Some("centrar") => Fit::Center,
        _ => Fit::Fill,
    }
}

fn save_screens(screens: &BTreeMap<String, String>) -> Result<(), String> {
    let text = serde_json::to_string_pretty(screens).map_err(|error| error.to_string())?;
    save(SCREENS, &(text + "\n"))
}

fn save(name: &str, text: &str) -> Result<(), String> {
    let dir = paths::wallpaper_state_dir().ok_or("HOME is not set")?;
    files::write(&dir.join(name), text)
}

fn subfolders() -> bool {
    state("subcarpetas").as_deref() == Some("si")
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
    // The ones that come with the desktop: without them, a new one has nothing to choose.
    let samples = pictures.join("samples");
    let samples = samples.is_dir().then_some(samples);
    Ok(std::iter::once(pictures)
        .chain(samples)
        .map(|folder| folder.display().to_string())
        .collect())
}

/// Without a name, on every screen.
fn show(image: &Path, screen: &str) -> Result<(), String> {
    start_awww()?;
    let resize = match fit() {
        Fit::Fill => "crop",
        Fit::Fit => "fit",
        Fit::Center => "no",
    };
    let mut arguments: Vec<&OsStr> = [
        "img",
        "--outputs",
        screen,
        "--resize",
        resize,
        "--fill-color",
        "101010",
        "--transition-type",
        "fade",
        "--transition-duration",
        "0.6",
        "--transition-bezier",
        ".22,1,.36,1",
        "--transition-fps",
        "60",
        "--",
    ]
    .map(OsStr::new)
    .into();
    arguments.push(image.as_os_str());
    awww(&arguments).map(drop)
}

fn awww(arguments: &[&OsStr]) -> Result<String, String> {
    let output = Command::new("awww")
        .args(arguments)
        .output()
        .map_err(|error| format!("awww: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into())
    } else {
        Err(format!(
            "awww: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn start_awww() -> Result<String, String> {
    let query = || -> Result<Option<String>, String> {
        let output = Command::new("awww")
            .arg("query")
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("awww: {error}"))?;
        Ok(output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned()))
    };
    if let Some(shown) = query()? {
        return Ok(shown);
    }
    Command::new("setsid")
        .args(["-f", "awww-daemon"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("awww-daemon: {error}"))?;
    // By the clock: with the socket of a dead daemon, each question takes half a second.
    let start = Instant::now();
    while start.elapsed() < START_LIMIT {
        thread::sleep(Duration::from_millis(50));
        if let Some(shown) = query()? {
            return Ok(shown);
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
        if found.len() >= MAX_FILES {
            break;
        }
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
            if found.len() >= MAX_FILES {
                break;
            }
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
    fn reads_what_a_screen_shows() {
        let query = ": DP-1: 1920x1080, scale: 1, currently displaying: image: /a b.png\n\
                     : DP-10: 1920x1080, scale: 1, currently displaying: color: 000000";
        assert!(super::shows(query, "DP-1", "/a b.png".as_ref()));
        assert!(!super::shows(query, "DP-1", "/a".as_ref()));
        assert!(!super::shows(query, "DP-10", "/a b.png".as_ref()));
    }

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
