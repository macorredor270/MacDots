//! Control de volumen perceptual (0–100% en pasos de 5%, audible desde 5% sin saturar al 100%).
//!
//! PipeWire/PulseAudio usa escala cúbica (`gain = (pa/65536)^3`, `dB = 60·log10(pa/65536)`),
//! donde 5% equivale a -78 dB (silencio total) y 40% a -24 dB. Esta curva mapea:
//!   - `0%`       -> `0` (silencio)
//!   - `5%..100%` -> `-36.0 dB .. 0.0 dB` lineales en dB (+1.89 dB por cada paso de 5%)
//!   - `100%`     -> `65536` exacto (`0.00 dB`, máximo limpio sin clipping)

use std::process::Command;

const PA_NORM: f64 = 65536.0;
const MIN_AUDIBLE_DB: f64 = -36.0;
const STEP: u32 = 5;

/// Convierte porcentaje perceptual de UI (`0..=100`) a valor `pa_volume_t` (`0..=65536`).
pub fn ui_to_pa(ui: u32) -> u32 {
    let pct = ui.min(100);
    if pct == 0 {
        return 0;
    }
    if pct >= 100 {
        return 65536;
    }
    let pa5 = PA_NORM * 10f64.powf(MIN_AUDIBLE_DB / 60.0);
    if pct < 5 {
        return (pa5 * (pct as f64) / 5.0).round().clamp(1.0, pa5) as u32;
    }
    let db = MIN_AUDIBLE_DB * (100.0 - pct as f64) / 95.0;
    (PA_NORM * 10f64.powf(db / 60.0))
        .round()
        .clamp(1.0, PA_NORM) as u32
}

/// Convierte valor `pa_volume_t` (`0..=65536`) a porcentaje perceptual de UI (`0..=100`).
pub fn pa_to_ui(pa: u32) -> u32 {
    if pa == 0 {
        return 0;
    }
    if pa >= 65536 {
        return 100;
    }
    let pa5 = PA_NORM * 10f64.powf(MIN_AUDIBLE_DB / 60.0);
    if (pa as f64) < pa5 {
        return ((pa as f64 / pa5) * 5.0).round().clamp(1.0, 5.0) as u32;
    }
    let db = 60.0 * (pa as f64 / PA_NORM).log10();
    (100.0 + db * 95.0 / (-MIN_AUDIBLE_DB))
        .round()
        .clamp(5.0, 100.0) as u32
}

fn parse_pa_volume(output: &str) -> Option<u32> {
    // Formato pactl: "Volume: front-left: 40631 /  62% / -12.46 dB, ..."
    let mut after_colon = false;
    for token in output.split_whitespace() {
        if token.ends_with(':') {
            after_colon = token != "Volume:";
            continue;
        }
        if after_colon {
            if let Ok(raw) = token.parse::<u32>() {
                return Some(raw);
            }
            after_colon = false;
        }
    }
    // Fallback por porcentaje si el formato difiere.
    for token in output.split_whitespace() {
        if let Some(num) = token.strip_suffix('%') {
            if let Ok(p) = num.parse::<u32>() {
                return Some(((p.min(100) as f64 / 100.0) * PA_NORM).round() as u32);
            }
        }
    }
    None
}

fn pactl(args: &[&str]) -> Result<String, String> {
    let out = Command::new("pactl")
        .env("LC_ALL", "C")
        .args(args)
        .output()
        .map_err(|e| format!("no se pudo ejecutar pactl: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn linked_eq_target_sink() -> Option<String> {
    let out = Command::new("pw-link").args(["-l"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut in_eq_out = false;
    for line in text.lines() {
        if line.starts_with("mac_eq_out:") {
            in_eq_out = true;
            continue;
        }
        if in_eq_out {
            if let Some(rest) = line.trim().strip_prefix("|-> ") {
                if let Some((node, _port)) = rest.split_once(':') {
                    if !node.is_empty() && node != "mac_eq" {
                        return Some(node.to_string());
                    }
                }
            } else if !line.starts_with(' ') {
                in_eq_out = false;
            }
        }
    }
    None
}

fn ensure_backend_unity() {
    // Si el sink por defecto es mac_eq, mantener el sink físico conectado detrás al 100%
    // (sin doble atenuación ni mute oculto), funcionando en cualquier hardware.
    if let Ok(def) = pactl(&["get-default-sink"]) {
        if def.trim() == "mac_eq" {
            if let Some(target) = linked_eq_target_sink() {
                let _ = pactl(&["set-sink-mute", &target, "0"]);
                let _ = pactl(&["set-sink-volume", &target, "65536"]);
            }
        }
    }
}

fn current_ui_vol() -> Result<u32, String> {
    let out = pactl(&["get-sink-volume", "@DEFAULT_SINK@"])?;
    let raw =
        parse_pa_volume(&out).ok_or_else(|| "no se pudo leer el volumen actual".to_string())?;
    Ok(pa_to_ui(raw))
}

fn apply_ui_vol(target_ui: u32, unmute: bool) -> Result<(), String> {
    ensure_backend_unity();
    let clamped = target_ui.min(100);
    let pa = ui_to_pa(clamped);
    if unmute && clamped > 0 {
        let _ = pactl(&["set-sink-mute", "@DEFAULT_SINK@", "0"]);
    }
    pactl(&["set-sink-volume", "@DEFAULT_SINK@", &pa.to_string()])?;
    Ok(())
}

pub fn run(args: &[String]) -> Result<(), String> {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("get");
    match sub {
        "up" => {
            let step = args
                .get(1)
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(STEP)
                .max(1);
            let cur = current_ui_vol()?;
            let next = (((cur / step) + 1) * step).min(100);
            apply_ui_vol(next, true)
        }
        "down" => {
            let step = args
                .get(1)
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(STEP)
                .max(1);
            let cur = current_ui_vol()?;
            let next = if cur == 0 {
                0
            } else if cur % step == 0 {
                cur.saturating_sub(step)
            } else {
                (cur / step) * step
            };
            apply_ui_vol(next, false)
        }
        "set" => {
            let raw = args
                .get(1)
                .ok_or_else(|| "uso: mac vol set <0-100>".to_string())?;
            let val: u32 = raw
                .trim_end_matches('%')
                .parse()
                .map_err(|_| format!("porcentaje inválido: {raw}"))?;
            apply_ui_vol(val.min(100), false)
        }
        "mute" => {
            pactl(&["set-sink-mute", "@DEFAULT_SINK@", "toggle"])?;
            Ok(())
        }
        "get" => {
            let cur = current_ui_vol()?;
            println!("{cur}%");
            Ok(())
        }
        other => Err(format!(
            "suborden desconocida para vol: {other} (usa up|down|set|mute|get)"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curva_perceptual_biyectiva() {
        assert_eq!(ui_to_pa(0), 0);
        assert_eq!(pa_to_ui(0), 0);
        assert_eq!(ui_to_pa(100), 65536);
        assert_eq!(pa_to_ui(65536), 100);
        // Cada paso de 0 a 100 debe ida-y-vuelta exacto sin saltos ni pérdidas.
        let mut prev_pa = 0;
        for ui in 1..=100 {
            let pa = ui_to_pa(ui);
            assert!(pa > prev_pa, "no estrictamente creciente en {ui}%");
            assert_eq!(pa_to_ui(pa), ui, "ida y vuelta falló en {ui}% (pa={pa})");
            prev_pa = pa;
        }
    }
}
