//! `mac shell`: starts, stops and talks to the interface, wherever the project is.

use std::{
    env, fs,
    fs::{File, OpenOptions, TryLockError},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use macdots_proto::{autostart, paths};

use crate::util;

const USAGE: &str =
    "usage: mac shell <start|stop|restart|lock|preview|call TARGET FUNCTION [ARGUMENTS]>";
const APP_USAGE: &str = "usage: mac app <settings|wallpapers|tasks|updates|help|chat> [PAGE]";
const MAX_LOG: u64 = 2 * 1024 * 1024;
/// Pixels per second the processor draws without losing frames: 4K at 75 Hz.
const SOFTWARE_LIMIT: f64 = 625e6;
/// What a virtual machine has instead of a card: there the processor would draw anyway.
const NO_CARD: [&str; 7] = [
    "virtio_gpu",
    "virtio-pci",
    "vmwgfx",
    "qxl",
    "bochs-drm",
    "vkms",
    "vgem",
];

pub fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("start") => start(),
        Some("stop") => stop(),
        Some("restart") => restart(),
        Some("lock") => lock(),
        Some("preview") => preview(),
        Some("call") if args.len() >= 3 => call(&args[1..]),
        _ => Err(USAGE.into()),
    }
}

/// The installer keeps this link pointing at the project.
pub fn project() -> Result<PathBuf, String> {
    let dir = paths::project_dir().ok_or("HOME is not set")?;
    if dir.join("quickshell/shell.qml").is_file() {
        Ok(dir)
    } else {
        Err(format!(
            "no encuentro la interfaz en {}: entra en la carpeta de MacDots y ejecuta ./install.sh",
            dir.display()
        ))
    }
}

pub fn log_file() -> Result<PathBuf, String> {
    paths::shell_log().ok_or_else(|| "HOME is not set".into())
}

pub fn call(arguments: &[String]) -> Result<(), String> {
    let status = Command::new("quickshell")
        .args(["ipc", "-p"])
        .arg(project()?.join("quickshell"))
        .arg("call")
        .args(arguments)
        .status()
        .map_err(|error| format!("quickshell: {error}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "la interfaz no responde".into())
}

/// Opens an application or, if it is already open, brings it to the front.
pub fn app(args: &[String]) -> Result<(), String> {
    let (name, page) = match args {
        [name] => (name.as_str(), ""),
        [name, page] => (name.as_str(), page.as_str()),
        _ => return Err(APP_USAGE.into()),
    };
    let (entry, hosted) = match name {
        "help" => ("quickshell/apps/Help.qml", true),
        "settings" => ("quickshell/apps/Settings.qml", true),
        "tasks" => ("quickshell/apps/Tasks.qml", true),
        "updates" => ("quickshell/apps/Updates.qml", false),
        "wallpapers" => ("quickshell/apps/Wallpapers.qml", true),
        // Still windows of the bar.
        "chat" => return open_in_bar(name),
        _ => return Err(APP_USAGE.into()),
    };
    if hosted {
        let opened = Command::new("quickshell")
            .args(["ipc", "-p"])
            .arg(project()?.join("quickshell"))
            .args(["call", "windows", "openPage", name, page])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|error| format!("quickshell: {error}"))?
            .success();
        if opened {
            return Ok(());
        }
    }
    let open = Command::new("quickshell")
        .args(["ipc", "-p"])
        .arg(project()?.join(entry))
        .args(["call", "app", "open", page])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("quickshell: {error}"))?
        .success();
    if open {
        return Ok(());
    }
    quickshell(entry)?
        .env("MACDOTS_PAGE", page)
        .process_group(0)
        .spawn()
        .map(drop)
        .map_err(|error| format!("quickshell: {error}"))
}

fn open_in_bar(window: &str) -> Result<(), String> {
    call(&["windows".into(), "open".into(), window.into()])
}

fn quickshell(entry: &str) -> Result<Command, String> {
    quickshell_with(entry, true, draws_by_software(false))
}

fn quickshell_with(entry: &str, no_duplicate: bool, software: bool) -> Result<Command, String> {
    let path = log_file()?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    }
    if fs::metadata(&path).is_ok_and(|file| file.len() > MAX_LOG) {
        // Rename instead of truncating in place while another process may still hold the fd.
        let _ = fs::rename(&path, path.with_extension("log.old"));
    }
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let errors = log.try_clone().map_err(|error| error.to_string())?;
    let mut command = Command::new("quickshell");
    if no_duplicate {
        // A crashed one starts again on its own: never a second bar on top.
        command.arg("--no-duplicate");
    }
    command
        .arg("-p")
        .arg(project()?.join(entry))
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(errors);
    if software {
        command.env("QT_QUICK_BACKEND", "software");
    } else {
        // Each window moves with its own screen. Without it, they all follow the first one: another
        // at 40 Hz throws half away and another at 144 Hz does not go beyond it.
        command.env("QSG_USE_SIMPLE_ANIMATION_DRIVER", "1");
    }
    Ok(command)
}

/// The card draws at the rate of each screen, and the bar and the cube share one process. With the
/// processor everything moves every 16 ms, whatever the screen shows.
/// `MACDOTS_GPU` decides instead: 1, the card; 0, the processor.
fn draws_by_software(inherited: bool) -> bool {
    forced(inherited).unwrap_or_else(|| !has_card(Path::new("/sys/class/drm")))
}

/// The lock does not need the card, which may come back wrong from a suspension, unless the
/// processor cannot keep up.
fn locks_by_software() -> bool {
    forced(false).unwrap_or_else(|| {
        util::output_trim("hyprctl", &["monitors", "-j"])
            .is_none_or(|json| load(&json) <= SOFTWARE_LIMIT)
    })
}

fn forced(inherited: bool) -> Option<bool> {
    if let Some(card) = env::var_os("MACDOTS_GPU").filter(|value| !value.is_empty()) {
        return Some(card == "0");
    }
    // Quickshell reads it by itself.
    (!inherited && env::var_os("QT_QUICK_BACKEND").is_some_and(|v| !v.is_empty())).then_some(false)
}

fn has_card(class: &Path) -> bool {
    fs::read_dir(class)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            entry.file_name().to_string_lossy().starts_with("renderD")
                && fs::read_link(entry.path().join("device/driver")).is_ok_and(|driver| {
                    driver
                        .file_name()
                        .is_some_and(|name| !NO_CARD.iter().any(|virtual_one| name == *virtual_one))
                })
        })
}

fn load(monitors: &str) -> f64 {
    let monitors: serde_json::Value = serde_json::from_str(monitors).unwrap_or_default();
    let value = |monitor: &serde_json::Value, key: &str| monitor[key].as_f64().unwrap_or_default();
    monitors
        .as_array()
        .into_iter()
        .flatten()
        .map(|monitor| {
            value(monitor, "width") * value(monitor, "height") * value(monitor, "refreshRate")
        })
        .fold(0.0, f64::max)
}

/// Opens what the user wants at login, once per session: the bar may start many times.
fn autostart() {
    let Some(runtime) = env::var_os("XDG_RUNTIME_DIR") else {
        return;
    };
    let mark = PathBuf::from(runtime).join("macdots-autostart");
    if File::create_new(mark).is_err() {
        return;
    }
    for (path, entry) in autostart::entries() {
        if !entry.enabled {
            continue;
        }
        if let Err(error) = Command::new("gio").arg("launch").arg(&path).status() {
            eprintln!("mac: {}: {error}", path.display());
        }
    }
}

fn start() -> Result<(), String> {
    autostart();
    let software = draws_by_software(false);
    // `quickshell` takes it from the environment too, when it is not decided here.
    open_cube(software || env::var_os("QT_QUICK_BACKEND").is_some_and(|it| it == "software"));
    match quickshell_with("quickshell", true, software) {
        Ok(mut command) => Err(format!("quickshell: {}", command.exec())),
        Err(message) => {
            // From the start of the session there is no terminal to read this.
            util::notify("MacDots: la barra no arranca", &message);
            Err(message)
        }
    }
}

fn kill_entry(path: &Path) -> Result<(), String> {
    // Each call ends one instance; the limit is for one that keeps coming back.
    for _ in 0..5 {
        let status = Command::new("quickshell")
            .args(["kill", "-p"])
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|error| format!("quickshell: {error}"))?;
        if !status.success() {
            break;
        }
    }
    Ok(())
}

fn stop() -> Result<(), String> {
    let root = project()?;
    kill_entry(&root.join("quickshell"))?;
    let cube = root.join("quickshell/apps/Cube.qml");
    if cube.is_file() {
        let _ = kill_entry(&cube);
    }
    Ok(())
}

fn restart() -> Result<(), String> {
    stop()?;
    // Wait briefly for the previous instance to release the notifications bus name and askpass socket.
    let shell_dir = project()?.join("quickshell");
    let deadline = Instant::now() + Duration::from_millis(1200);
    thread::sleep(Duration::from_millis(150));
    while Instant::now() < deadline {
        let alive = Command::new("quickshell")
            .args(["ipc", "-p"])
            .arg(&shell_dir)
            .arg("show")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if !alive {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    // Asked from the bar, what it was drawn with comes inherited: it is decided again.
    let inherited = env::var_os("QT_QUICK_BACKEND").is_some_and(|backend| backend == "software");
    let software = draws_by_software(inherited);
    let mut command = quickshell_with("quickshell", true, software)?;
    if inherited && !software {
        command.env_remove("QT_QUICK_BACKEND");
    }
    command.process_group(0);
    command
        .spawn()
        .map(drop)
        .map_err(|error| format!("quickshell: {error}"))?;
    open_cube(software);
    Ok(())
}

/// The cube needs the graphics card: with it, it is part of the bar; without it, another process.
fn open_cube(software: bool) {
    if !software {
        return;
    }
    if let Ok(mut cube) = quickshell_with("quickshell/apps/Cube.qml", true, false) {
        // It would inherit the drawing without the card: a black screen.
        cube.env_remove("QT_QUICK_BACKEND").process_group(0);
        if let Err(error) = cube.spawn() {
            eprintln!("mac: quickshell: {error}");
        }
    }
}

/// Its own process: the lock survives the bar. If it fails, hyprlock takes its place.
fn lock() -> Result<(), String> {
    let dir = env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set")?;
    let guard = File::create(PathBuf::from(dir).join("macdots-lock"))
        .map_err(|error| format!("macdots-lock: {error}"))?;
    match guard.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(()),
        Err(TryLockError::Error(error)) => return Err(format!("macdots-lock: {error}")),
    }
    // Holding `macdots-lock` guarantees any running `lock.qml` is a preview window, not an active
    // session lock; close it and launch without `--no-duplicate` so a preview cannot bypass locking.
    if let Ok(lock_entry) = project().map(|root| root.join("quickshell/lock.qml")) {
        let _ = kill_entry(&lock_entry);
    }
    let unlocked = quickshell_with("quickshell/lock.qml", false, locks_by_software())
        .and_then(|mut command| {
            let status = command.env("MACDOTS_LOCK", "1").status();
            status.map_err(|error| error.to_string())
        })
        .is_ok_and(|status| status.success());
    if unlocked {
        return Ok(());
    }
    let status = Command::new("hyprlock")
        .status()
        .map_err(|error| format!("hyprlock: {error}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "hyprlock failed".into())
}

/// The same screen in a window, without locking anything.
fn preview() -> Result<(), String> {
    quickshell("quickshell/lock.qml")?
        .env("MACDOTS_LOCK", "preview")
        .status()
        .map(drop)
        .map_err(|error| format!("quickshell: {error}"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_very_demanding_screens_lock_with_the_graphics_card() {
        let load = |width: u32, height: u32, rate: f64| {
            super::load(&format!(
                r#"[{{"width":1920,"height":1080,"refreshRate":60}},{{"width":{width},"height":{height},"refreshRate":{rate}}}]"#
            ))
        };
        assert!(load(3840, 2160, 75.0) <= super::SOFTWARE_LIMIT);
        assert!(load(3840, 2160, 144.0) > super::SOFTWARE_LIMIT);
        assert!(super::load("not json") <= super::SOFTWARE_LIMIT);
    }

    #[test]
    fn a_virtual_card_does_not_count() {
        let class = std::env::temp_dir().join(format!("macdots-drm-{}", std::process::id()));
        let add = |name: &str, driver: &str| {
            let device = class.join(name).join("device");
            std::fs::create_dir_all(&device).unwrap();
            std::os::unix::fs::symlink(format!("/drivers/{driver}"), device.join("driver"))
                .unwrap();
        };
        assert!(!super::has_card(&class));
        add("renderD128", "virtio_gpu");
        add("card0", "amdgpu");
        assert!(!super::has_card(&class));
        add("renderD129", "i915");
        assert!(super::has_card(&class));
        std::fs::remove_dir_all(&class).unwrap();
    }
}
