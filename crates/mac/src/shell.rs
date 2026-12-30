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
/// Drawing with the processor, animations move every 16 ms whatever the screen can show.
const SOFTWARE_RATE: f64 = 63.0;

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
    quickshell_with(entry, true, draws_by_software(SOFTWARE_RATE, false))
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
    }
    Ok(command)
}

/// About 50 MB less and no video memory, on screens where it is as smooth as the graphics card.
/// `MACDOTS_GPU` decides instead: 1, the card; 0, the processor.
fn draws_by_software(fastest: f64, inherited: bool) -> bool {
    if let Some(card) = env::var_os("MACDOTS_GPU").filter(|value| !value.is_empty()) {
        return card == "0";
    }
    if !inherited && env::var_os("QT_QUICK_BACKEND").is_some_and(|v| !v.is_empty()) {
        return false;
    }
    util::output_trim("hyprctl", &["monitors", "-j"])
        .is_none_or(|json| processor_is_enough(&json, fastest))
}

fn processor_is_enough(monitors: &str, fastest: f64) -> bool {
    let monitors: serde_json::Value = serde_json::from_str(monitors).unwrap_or_default();
    let value = |monitor: &serde_json::Value, key: &str| monitor[key].as_f64().unwrap_or_default();
    monitors.as_array().into_iter().flatten().all(|monitor| {
        let rate = value(monitor, "refreshRate");
        rate <= fastest
            && value(monitor, "width") * value(monitor, "height") * rate <= SOFTWARE_LIMIT
    })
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
    match quickshell("quickshell") {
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
    let software = draws_by_software(SOFTWARE_RATE, inherited);
    let mut command = quickshell_with("quickshell", true, software)?;
    if inherited && !software {
        command.env_remove("QT_QUICK_BACKEND");
    }
    command.process_group(0);
    command
        .spawn()
        .map(drop)
        .map_err(|error| format!("quickshell: {error}"))?;
    if project()?.join("quickshell/apps/Cube.qml").is_file() {
        // Cube uses its own GPU-accelerated process (see autostart.lua).
        if let Ok(mut cube) = quickshell_with("quickshell/apps/Cube.qml", true, false) {
            // Asked from the bar, it would inherit its drawing without the card: a black screen.
            cube.env_remove("QT_QUICK_BACKEND");
            cube.process_group(0);
            let _ = cube.spawn();
        }
    }
    Ok(())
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
    let unlocked = quickshell_with(
        "quickshell/lock.qml",
        false,
        draws_by_software(f64::INFINITY, false),
    )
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
    fn only_very_demanding_screens_need_the_graphics_card() {
        let enough = |width: u32, height: u32, rate: f64, fastest: f64| {
            super::processor_is_enough(
                &format!(
                    r#"[{{"width":1920,"height":1080,"refreshRate":60}},{{"width":{width},"height":{height},"refreshRate":{rate}}}]"#
                ),
                fastest,
            )
        };
        assert!(enough(3840, 2160, 75.0, f64::INFINITY));
        assert!(!enough(3840, 2160, 144.0, f64::INFINITY));
        assert!(enough(3840, 2160, 60.0, super::SOFTWARE_RATE));
        assert!(!enough(1920, 1080, 74.973, super::SOFTWARE_RATE));
        assert!(!enough(2880, 1920, 120.0, super::SOFTWARE_RATE));
        assert!(super::processor_is_enough("not json", super::SOFTWARE_RATE));
    }
}
