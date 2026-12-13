//! Capturas sin editor: guarda en ~/Pictures/Screenshots, copia al portapapeles
//! y manda un aviso. Uso: `screenshot region|full`.

use std::fs::{self, File};
use std::process::{Command, Stdio};

use crate::util;

pub fn run(args: &[String]) -> Result<(), String> {
    let mode = args.first().map(String::as_str).unwrap_or("");
    if mode != "region" && mode != "full" {
        return Err("uso: screenshot region|full".to_string());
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

    if util::has("wl-copy") {
        if let Ok(f) = File::open(&file) {
            let _ = Command::new("wl-copy")
                .args(["--type", "image/png"])
                .stdin(Stdio::from(f))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
    if util::has("notify-send") {
        let _ = Command::new("notify-send")
            .arg("-i")
            .arg(&file)
            .arg("Captura guardada")
            .arg(&file)
            .status();
    }
    Ok(())
}
