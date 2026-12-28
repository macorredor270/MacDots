//! Capturas sin editor: guarda en ~/Pictures/Screenshots, copia al portapapeles
//! y manda un aviso. Uso: `screenshot region|full`.

use std::fs::{self, File};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::util;

pub fn run(args: &[String]) -> Result<(), String> {
    let mode = args.first().map(String::as_str).unwrap_or("");
    if mode == "path" {
        return copy_latest_path();
    }
    if mode != "region" && mode != "full" {
        return Err("uso: screenshot region|full|path".to_string());
    }
    if !util::has("grim") {
        return Err("falta grim para hacer capturas".to_string());
    }

    let dir = util::home()?.join("Pictures/Screenshots");
    fs::create_dir_all(&dir).map_err(|e| format!("no pude crear {}: {e}", dir.display()))?;
    let stamp =
        util::output_trim("date", &["+%F_%H-%M-%S"]).unwrap_or_else(|| "captura".to_string());
    let mut file = dir.join(format!("{stamp}.png"));
    if file.exists() {
        file = dir.join(format!("{stamp}-{}.png", std::process::id()));
    }

    if mode == "region" {
        if !util::has("slurp") {
            return Err("falta slurp para elegir la región".to_string());
        }
        let out = Command::new("slurp")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .map_err(|e| format!("no pude abrir slurp: {e}"))?;
        if !out.status.success() {
            return Ok(()); // cancelado con Esc
        }
        let geom = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if geom.is_empty() {
            return Ok(());
        }
        // Dejar que el compositor cierre la capa de slurp antes de leer el framebuffer.
        thread::sleep(Duration::from_millis(60));
        let ok = Command::new("grim")
            .args(["-g", &geom])
            .arg(&file)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            return Err("grim no pudo guardar la captura".to_string());
        }
    } else {
        let ok = Command::new("grim")
            .arg(&file)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            return Err("grim no pudo guardar la captura".to_string());
        }
    }

    if util::has("wl-copy")
        && let Ok(f) = File::open(&file)
    {
        let _ = Command::new("wl-copy")
            .args(["--type", "image/png"])
            .stdin(Stdio::from(f))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    if util::has("notify-send") {
        let _ = Command::new("notify-send")
            .args(["-a", "MacDots", "-i"])
            .arg(&file)
            .arg("Captura guardada")
            .arg(file.file_name().unwrap_or_default())
            .status();
    }
    Ok(())
}

fn copy_latest_path() -> Result<(), String> {
    let dir = util::home()?.join("Pictures/Screenshots");
    let mut latest: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    if let Ok(rd) = fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) != Some("png") {
                continue;
            }
            if let Ok(mtime) = entry.metadata().and_then(|m| m.modified())
                && latest.as_ref().map(|(t, _)| mtime > *t).unwrap_or(true)
            {
                latest = Some((mtime, p));
            }
        }
    }
    let Some((_, file)) = latest else {
        return Err("no hay capturas recientes en ~/Pictures/Screenshots".to_string());
    };
    let path_str = file.to_string_lossy().to_string();
    if util::has("wl-copy")
        && let Ok(mut child) = Command::new("wl-copy")
            .args(["-t", "text/plain"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            let _ = stdin.write_all(path_str.as_bytes());
        }
        let _ = child.wait();
    }
    if util::has("notify-send") {
        let _ = Command::new("notify-send")
            .arg("Ruta copiada")
            .arg(&path_str)
            .status();
    }
    Ok(())
}
