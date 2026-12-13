//! Estado de la batería de un portátil, leído de `/sys/class/power_supply`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::util;

fn ruta() -> Option<PathBuf> {
    fs::read_dir("/sys/class/power_supply")
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().starts_with("BAT"))
                .unwrap_or(false)
        })
}

fn leer(p: &Path, nombre: &str) -> Option<String> {
    fs::read_to_string(p.join(nombre))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn num(p: &Path, nombre: &str) -> Option<f64> {
    leer(p, nombre)?.parse().ok()
}

fn tiempo(energia_wh: f64, potencia_w: f64) -> String {
    if potencia_w <= 0.05 || !energia_wh.is_finite() {
        return "—".to_string();
    }
    let horas = energia_wh / potencia_w;
    let h = horas.floor() as u64;
    let m = ((horas - h as f64) * 60.0).round() as u64;
    format!("{h} h {m:02} min")
}

fn energia(p: &Path) -> Option<(f64, f64)> {
    if let (Some(now), Some(full)) = (num(p, "energy_now"), num(p, "energy_full")) {
        return Some((now / 1_000_000.0, full / 1_000_000.0));
    }
    let v = num(p, "voltage_now").map(|v| v / 1_000_000.0);
    let now = num(p, "charge_now").map(|c| c / 1_000_000.0);
    let full = num(p, "charge_full").map(|c| c / 1_000_000.0);
    match (v, now, full) {
        (Some(v), Some(now), Some(full)) if v > 0.0 => Some((now * v, full * v)),
        _ => None,
    }
}

fn potencia(p: &Path) -> Option<f64> {
    if let Some(w) = num(p, "power_now") {
        return Some(w / 1_000_000.0);
    }
    let v = num(p, "voltage_now")? / 1_000_000.0;
    let i = num(p, "current_now")? / 1_000_000.0;
    Some(v * i)
}

fn salud(p: &Path) -> Option<String> {
    if let Some(h) = num(p, "health") {
        return Some(format!("{h:.0}%"));
    }
    if let (Some(full), Some(diseno)) = (num(p, "energy_full"), num(p, "energy_full_design")) {
        if diseno > 0.0 {
            return Some(format!("{:.0}%", full / diseno * 100.0));
        }
    }
    if let (Some(full), Some(diseno)) = (num(p, "charge_full"), num(p, "charge_full_design")) {
        if diseno > 0.0 {
            return Some(format!("{:.0}%", full / diseno * 100.0));
        }
    }
    None
}

pub fn run(args: &[String]) -> Result<(), String> {
    let json = args.iter().any(|a| a == "--json");
    let Some(p) = ruta() else {
        if json {
            println!("{{\"present\":false}}");
        } else {
            println!("Este equipo no tiene batería (es un sobremesa o no se detecta).");
        }
        return Ok(());
    };

    let nombre = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "BAT".to_string());
    let capacidad = num(&p, "capacity").unwrap_or(0.0);
    let estado = leer(&p, "status").unwrap_or_else(|| "Desconocido".to_string());
    let (ahora, llena) = energia(&p).unwrap_or((0.0, 0.0));
    let vatios = potencia(&p).unwrap_or(0.0);
    let ciclos = leer(&p, "cycle_count").unwrap_or_default();
    let salud = salud(&p).unwrap_or_else(|| "—".to_string());

    let restante = if estado.eq_ignore_ascii_case("discharging") && vatios > 0.0 {
        tiempo(ahora, vatios)
    } else if estado.eq_ignore_ascii_case("charging") && vatios > 0.0 {
        tiempo((llena - ahora).max(0.0), vatios)
    } else {
        "—".to_string()
    };
    let clase = match estado.as_str() {
        "Charging" => "charging",
        "Full" => "full",
        _ if capacidad <= 15.0 => "critical",
        _ if capacidad <= 30.0 => "warning",
        _ => "",
    };

    if json {
        let tooltip = format!(
            "{nombre} · {capacidad:.0}% · {estado}\nTiempo: {restante}\nSalud: {salud} · {ciclos} ciclos"
        );
        println!(
            "{{\"present\":true,\"text\":\"{:.0}%\",\"tooltip\":\"{}\",\"class\":\"{}\",\"capacity\":{:.0},\"status\":\"{}\",\"time\":\"{}\",\"health\":\"{}\",\"cycles\":\"{}\"}}",
            capacidad,
            util::json_escape(&tooltip),
            clase,
            capacidad,
            util::json_escape(&estado),
            util::json_escape(&restante),
            util::json_escape(&salud),
            util::json_escape(&ciclos)
        );
        return Ok(());
    }

    println!("Batería {nombre}");
    println!("  {capacidad:.0}% · {estado}");
    if restante != "—" {
        println!("  Tiempo estimado: {restante}");
    }
    if llena > 0.0 {
        println!("  Energía: {ahora:.1} / {llena:.1} Wh");
        if vatios > 0.0 {
            println!("  Potencia: {vatios:.1} W");
        }
    }
    println!("  Salud: {salud}");
    if !ciclos.is_empty() {
        println!("  Ciclos: {ciclos}");
    }
    Ok(())
}
