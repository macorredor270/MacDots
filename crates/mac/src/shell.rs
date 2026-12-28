//! `mac shell`: starts, stops and talks to the interface, wherever the project is.

use std::{
    env, fs,
    fs::{File, OpenOptions, TryLockError},
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

use macdots_proto::{autostart, paths};

use crate::util;

const USAGE: &str =
    "usage: mac shell <start|stop|restart|lock|preview|call TARGET FUNCTION [ARGUMENTS]>";
const APP_USAGE: &str = "usage: mac app <settings|wallpapers|tasks|updates|help|chat> [PAGE]";
const MAX_LOG: u64 = 2 * 1024 * 1024;
/// Pixels per second the processor draws without losing frames: 4K at 75 Hz.
const SOFTWARE_LIMIT: f64 = 625e6;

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
    let path = log_file()?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    }
    let full = fs::metadata(&path).is_ok_and(|file| file.len() > MAX_LOG);
    let log = OpenOptions::new()
        .create(true)
        .append(!full)
        .write(true)
        .truncate(full)
        .open(&path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let errors = log.try_clone().map_err(|error| error.to_string())?;
    let mut command = Command::new("quickshell");
    command
        // A crashed one starts again on its own: never a second bar on top.
        .arg("--no-duplicate")
        .arg("-p")
        .arg(project()?.join(entry))
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(errors);
    if draws_by_software() {
        command.env("QT_QUICK_BACKEND", "software");
    }
    Ok(command)
}

/// About 50 MB less and no video memory. `MACDOTS_GPU=1` forces the graphics card.
fn draws_by_software() -> bool {
    if env::var_os("MACDOTS_GPU").is_some() || env::var_os("QT_QUICK_BACKEND").is_some() {
        return false;
    }
    util::output_trim("hyprctl", &["monitors", "-j"])
        .is_none_or(|json| load(&json) <= SOFTWARE_LIMIT)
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
    match quickshell("quickshell") {
        Ok(mut command) => Err(format!("quickshell: {}", command.exec())),
        Err(message) => {
            // From the start of the session there is no terminal to read this.
            util::notify("MacDots: la barra no arranca", &message);
            Err(message)
        }
    }
}

fn stop() -> Result<(), String> {
    let project = project()?.join("quickshell");
    // Each call ends one instance; the limit is for one that keeps coming back.
    for _ in 0..5 {
        let status = Command::new("quickshell")
            .args(["kill", "-p"])
            .arg(&project)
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

fn restart() -> Result<(), String> {
    stop()?;
    // It has to let go of the notifications name and of the askpass socket.
    thread::sleep(Duration::from_millis(400));
    let mut command = quickshell("quickshell")?;
    command.process_group(0);
    command
        .spawn()
        .map(drop)
        .map_err(|error| format!("quickshell: {error}"))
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
    let unlocked = quickshell("quickshell/lock.qml")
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
        let load = |width: u32, height: u32, rate: f64| {
            super::load(&format!(
                r#"[{{"width":1920,"height":1080,"refreshRate":60}},{{"width":{width},"height":{height},"refreshRate":{rate}}}]"#
            ))
        };
        assert!(load(3840, 2160, 75.0) <= super::SOFTWARE_LIMIT);
        assert!(load(3840, 2160, 144.0) > super::SOFTWARE_LIMIT);
        assert!(super::load("not json") <= super::SOFTWARE_LIMIT);
    }
}
