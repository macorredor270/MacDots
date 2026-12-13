//! Abrir el selector (Quickshell) sin dejar instancias viejas bloqueando.

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use super::wallpaper::{has, spawn_detached};

const NAMESPACE: &str = "fondos";

/// Abre la interfaz. Si ya hay una capa visible, no hace nada. Si quedó un
/// proceso vivo sin ventana (por un fallo anterior), lo cierra y abre uno nuevo.
pub fn open(ui: &Path) -> Result<(), String> {
    if !ui.join("shell.qml").is_file() {
        return Err(format!("falta el selector en {}", ui.display()));
    }
    if !has("quickshell") {
        return Err("falta quickshell para el selector".to_string());
    }

    let running = matching_picker_pids(ui);
    match layer_state() {
        Some(true) => return Ok(()),
        // Sin hyprctl no puedo comprobar la capa; si ya hay un proceso, no duplico.
        None if !running.is_empty() => return Ok(()),
        _ => {}
    }

    for pid in &running {
        let _ = Command::new("kill")
            .arg("-TERM")
            .arg(pid.to_string())
            .status();
    }
    if !running.is_empty() {
        sleep(Duration::from_millis(300));
    }

    spawn_detached(
        "quickshell",
        &[
            OsString::from("-n"),
            OsString::from("-p"),
            ui.as_os_str().to_os_string(),
        ],
    )
}

/// `Some(true)` si la capa del selector está visible; `Some(false)` si
/// Hyprland responde y no está; `None` si no se pudo preguntar.
fn layer_state() -> Option<bool> {
    if !has("hyprctl") {
        return None;
    }
    let out = Command::new("hyprctl")
        .args(["layers", "-j"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    Some(compact.contains(&format!("\"namespace\":\"{NAMESPACE}\"")))
}

fn uid() -> Option<String> {
    let text = fs::read_to_string("/proc/self/status").ok()?;
    text.lines().find_map(|line| {
        line.strip_prefix("Uid:")
            .and_then(|rest| rest.split_whitespace().next())
            .map(str::to_string)
    })
}

/// Procesos `quickshell` del usuario que están ejecutando esta interfaz.
fn matching_picker_pids(ui: &Path) -> Vec<u32> {
    let uid = match uid() {
        Some(u) => u,
        None => return Vec::new(),
    };
    let out = match Command::new("pgrep")
        .args(["-u", &uid, "-x", "quickshell", "-a"])
        .stdin(Stdio::null())
        .output()
    {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    let needle = ui.to_string_lossy();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let (pid, rest) = line.split_once(' ')?;
            if !rest.contains(needle.as_ref()) {
                return None;
            }
            pid.trim().parse().ok()
        })
        .collect()
}
