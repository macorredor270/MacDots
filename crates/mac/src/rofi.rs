//! Menús de rofi: Wi-Fi, Bluetooth, portapapeles y sesión.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::util;

fn require(program: &str) -> Result<(), String> {
    if util::has(program) {
        Ok(())
    } else {
        Err(format!("falta {program}"))
    }
}

pub fn wifi() -> Result<(), String> {
    require("nmcli")?;
    require("rofi")?;
    let _ = Command::new("nmcli")
        .args(["dev", "wifi", "rescan"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let out = util::output(
        "nmcli",
        &["-t", "-f", "SSID,SIGNAL,SECURITY", "dev", "wifi", "list"],
    )?;
    let mut nets: Vec<(String, u32, String)> = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let fields = util::split_escaped(line, ':');
        if fields.len() < 3 {
            continue;
        }
        let ssid = fields[0].trim().to_string();
        if ssid.is_empty() {
            continue;
        }
        let signal: u32 = fields[1].trim().parse().unwrap_or(0);
        let security = fields[2].trim().to_string();
        if let Some(i) = nets.iter().position(|n| n.0 == ssid) {
            if signal > nets[i].1 {
                nets[i].1 = signal;
                nets[i].2 = security;
            }
        } else {
            nets.push((ssid, signal, security));
        }
    }
    if nets.is_empty() {
        return Err("no hay redes Wi-Fi a la vista".to_string());
    }
    nets.sort_by_key(|a| std::cmp::Reverse(a.1));

    let lineas: Vec<String> = nets
        .iter()
        .map(|(ssid, signal, security)| {
            let abierta = security.is_empty() || security == "--";
            format!(
                "{}  [{}%] {}",
                ssid,
                signal,
                if abierta { "abierta" } else { "🔒" }
            )
        })
        .collect();

    let sel = match util::rofi_dmenu("wifi", &lineas, &[]) {
        Some(s) => s,
        None => return Ok(()),
    };
    let idx = lineas
        .iter()
        .position(|l| l == &sel)
        .ok_or_else(|| "selección no válida".to_string())?;
    let (ssid, _, security) = nets[idx].clone();

    let existente = util::output("nmcli", &["-g", "NAME", "connection", "show"])
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .any(|l| l.trim() == ssid)
        })
        .unwrap_or(false);

    let status = if existente {
        Command::new("nmcli")
            .args(["connection", "up", &ssid])
            .status()
    } else if security.is_empty() || security == "--" {
        Command::new("nmcli")
            .args(["dev", "wifi", "connect", &ssid])
            .status()
    } else {
        let pass = match util::rofi_password(&format!("clave {ssid}")) {
            Some(p) => p,
            None => return Ok(()),
        };
        Command::new("nmcli")
            .args(["dev", "wifi", "connect", &ssid, "password", &pass])
            .status()
    }
    .map_err(|e| format!("no pude ejecutar nmcli: {e}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("no pude conectar a {ssid}"))
    }
}

pub fn bluetooth() -> Result<(), String> {
    require("bluetoothctl")?;
    require("rofi")?;
    let _ = Command::new("bluetoothctl")
        .args(["power", "on"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let out = util::output("bluetoothctl", &["devices"])?;
    let lineas: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix("Device ").map(str::to_string))
        .collect();
    if lineas.is_empty() {
        return Err("no hay dispositivos Bluetooth emparejados".to_string());
    }
    let sel = match util::rofi_dmenu("bluetooth", &lineas, &[]) {
        Some(s) => s,
        None => return Ok(()),
    };
    let mac = sel
        .split_whitespace()
        .next()
        .ok_or_else(|| "selección no válida".to_string())?;
    let info = util::output_trim("bluetoothctl", &["info", mac]).unwrap_or_default();
    let status = if info.contains("Connected: yes") {
        Command::new("bluetoothctl")
            .args(["disconnect", mac])
            .status()
    } else {
        Command::new("bluetoothctl").args(["connect", mac]).status()
    }
    .map_err(|e| format!("no pude ejecutar bluetoothctl: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("no pude cambiar el estado de {mac}"))
    }
}

pub fn clipboard() -> Result<(), String> {
    require("cliphist")?;
    require("wl-copy")?;
    require("rofi")?;
    let out = util::output("cliphist", &["list"])?;
    let lineas: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    if lineas.is_empty() {
        return Ok(());
    }
    let sel = match util::rofi_dmenu("clipboard", &lineas, &[]) {
        Some(s) => s,
        None => return Ok(()),
    };

    let mut decode = Command::new("cliphist")
        .arg("decode")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("no pude abrir cliphist: {e}"))?;
    if let Some(mut stdin) = decode.stdin.take() {
        stdin
            .write_all(sel.as_bytes())
            .map_err(|e| format!("no pude enviar la entrada a cliphist: {e}"))?;
    }
    let stdout = decode
        .stdout
        .take()
        .ok_or_else(|| "cliphist no devolvió datos".to_string())?;
    let status = Command::new("wl-copy")
        .stdin(Stdio::from(stdout))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("no pude abrir wl-copy: {e}"))?;
    let _ = decode.wait();
    if status.success() {
        Ok(())
    } else {
        Err("no pude copiar la entrada".to_string())
    }
}

fn confirmar(accion: &str) -> bool {
    let opciones = vec![format!("sí, {accion}"), "no".to_string()];
    util::rofi_dmenu(&format!("¿{accion}?"), &opciones, &[]).as_deref()
        == Some(format!("sí, {accion}").as_str())
}

fn salir_hyprland() -> Result<(), String> {
    let ok = Command::new("hyprctl")
        .args(["dispatch", "hl.dsp.exit()"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        return Ok(());
    }
    Command::new("hyprctl")
        .args(["dispatch", "exit"])
        .status()
        .map(|s| {
            if s.success() {
                Ok(())
            } else {
                Err("no pude cerrar Hyprland".to_string())
            }
        })
        .map_err(|e| format!("no pude ejecutar hyprctl: {e}"))?
}

pub fn power() -> Result<(), String> {
    require("rofi")?;
    let opciones = vec![
        "bloquear".to_string(),
        "suspender".to_string(),
        "reiniciar".to_string(),
        "apagar".to_string(),
        "cerrar sesión".to_string(),
    ];
    let sel = match util::rofi_dmenu("sesión", &opciones, &[]) {
        Some(s) => s,
        None => return Ok(()),
    };
    match sel.as_str() {
        "bloquear" => {
            if !util::has("hyprlock") {
                return Err("falta hyprlock".to_string());
            }
            let _ = Command::new("hyprlock").status();
            Ok(())
        }
        "suspender" => systemctl("suspend"),
        "reiniciar" => {
            if confirmar("reiniciar") {
                systemctl("reboot")
            } else {
                Ok(())
            }
        }
        "apagar" => {
            if confirmar("apagar") {
                systemctl("poweroff")
            } else {
                Ok(())
            }
        }
        "cerrar sesión" => {
            if confirmar("cerrar sesión") {
                salir_hyprland()
            } else {
                Ok(())
            }
        }
        _ => Ok(()),
    }
}

fn systemctl(accion: &str) -> Result<(), String> {
    require("systemctl")?;
    let status = Command::new("systemctl")
        .arg(accion)
        .status()
        .map_err(|e| format!("no pude ejecutar systemctl: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("systemctl {accion} falló"))
    }
}
