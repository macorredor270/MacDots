//! Pantallas activas y resolución personalizada de cada una.
//!
//! Hyprland manda el estado real. `equipo.lua` / `equipo.conf` mandan cuando
//! existe un modo personalizado para ese conector.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pantalla {
    pub name: String,
    pub ancho: u32,
    pub alto: u32,
}

impl Pantalla {
    pub fn resolucion(&self) -> String {
        format!("{}x{}", self.ancho, self.alto)
    }
}

/// Pantallas conectadas y activas, con la resolución que debe usarse para el
/// fondo: primero la personalizada de equipo.lua/equipo.conf y si no la actual.
pub fn activas(home: &Path) -> Vec<Pantalla> {
    let config = configuradas(home);
    let out = match Command::new("hyprctl")
        .args(["monitors", "all", "-j"])
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    let v: Value = match serde_json::from_slice(&out.stdout) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let Some(arr) = v.as_array() else {
        return Vec::new();
    };

    let mut res = Vec::new();
    for m in arr {
        if m.get("disabled").and_then(Value::as_bool).unwrap_or(false) {
            continue;
        }
        let Some(name) = m.get("name").and_then(Value::as_str) else {
            continue;
        };
        let width = m.get("width").and_then(Value::as_u64).unwrap_or(0);
        let height = m.get("height").and_then(Value::as_u64).unwrap_or(0);
        if width == 0 || height == 0 {
            continue;
        }
        let (ancho, alto) = config
            .get(name)
            .copied()
            .unwrap_or((width as u32, height as u32));
        let girado = m.get("transform").and_then(Value::as_u64).unwrap_or(0) % 2 == 1;
        let (ancho, alto) = orientar(ancho, alto, girado);
        res.push(Pantalla {
            name: name.to_string(),
            ancho,
            alto,
        });
    }
    res
}

/// Un monitor en vertical informa sus medidas sin girar.
fn orientar(ancho: u32, alto: u32, girado: bool) -> (u32, u32) {
    if girado {
        (alto, ancho)
    } else {
        (ancho, alto)
    }
}

/// Resoluciones personalizadas guardadas por el instalador.
pub fn configuradas(home: &Path) -> HashMap<String, (u32, u32)> {
    let mut out = HashMap::new();
    if let Ok(texto) = fs::read_to_string(home.join(".config/hypr/equipo.lua")) {
        for (name, modo) in parse_lua(&texto) {
            if let Some((w, h)) = parse_wxh(&modo) {
                out.insert(name, (w, h));
            }
        }
    }
    if let Ok(texto) = fs::read_to_string(home.join(".config/hypr/equipo.conf")) {
        for (name, modo) in parse_conf(&texto) {
            if let Some((w, h)) = parse_wxh(&modo) {
                out.entry(name).or_insert((w, h));
            }
        }
    }
    out
}

fn parse_wxh(modo: &str) -> Option<(u32, u32)> {
    let base = modo.trim().split('@').next()?.trim();
    let (w, h) = base.split_once('x')?;
    let w = w.trim().parse::<u32>().ok()?;
    let h = h.trim().parse::<u32>().ok()?;
    if w == 0 || h == 0 {
        return None;
    }
    Some((w, h))
}

fn quoted_after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let start = line.find(key)? + key.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn parse_lua(texto: &str) -> Vec<(String, String)> {
    let mut res = Vec::new();
    for line in texto.lines() {
        let line = line.trim();
        if !line.starts_with("hl.monitor") {
            continue;
        }
        let Some(name) = quoted_after(line, "output = \"") else {
            continue;
        };
        let Some(modo) = quoted_after(line, "mode = \"") else {
            continue;
        };
        if !name.is_empty() && !modo.is_empty() {
            res.push((name.to_string(), modo.to_string()));
        }
    }
    res
}

fn parse_conf(texto: &str) -> Vec<(String, String)> {
    let mut res = Vec::new();
    for line in texto.lines() {
        let Some(rest) = line.trim().strip_prefix("monitor =") else {
            continue;
        };
        let mut partes = rest.split(',');
        let Some(name) = partes.next().map(str::trim) else {
            continue;
        };
        let Some(modo) = partes.next().map(str::trim) else {
            continue;
        };
        if !name.is_empty() && !modo.is_empty() && modo != "preferred" {
            res.push((name.to_string(), modo.to_string()));
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::{orientar, parse_conf, parse_lua, parse_wxh};

    #[test]
    fn gira_las_medidas_en_vertical() {
        assert_eq!(orientar(1920, 1080, false), (1920, 1080));
        assert_eq!(orientar(1920, 1080, true), (1080, 1920));
    }

    #[test]
    fn lee_wxh_con_hz() {
        assert_eq!(parse_wxh("1920x1080@60"), Some((1920, 1080)));
        assert_eq!(parse_wxh("3440x1440@99.98"), Some((3440, 1440)));
        assert_eq!(parse_wxh("preferred"), None);
        assert_eq!(parse_wxh("0x1080"), None);
    }

    #[test]
    fn lee_lua_del_instalador() {
        let t = r#"
-- comentario
hl.monitor({ output = "eDP-1", mode = "2560x1600@120", position = "auto", scale = 1.25 })
hl.monitor({ output = "HDMI-A-1", mode = "1920x1080@60", position = "auto", scale = 1 })
"#;
        let v = parse_lua(t);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], ("eDP-1".into(), "2560x1600@120".into()));
        assert_eq!(v[1].0, "HDMI-A-1");
    }

    #[test]
    fn lee_conf_y_ignora_env() {
        let t = r#"
monitor = DP-1, 3440x1440@144, auto, 1
monitor = HDMI-A-1, preferred, auto, 1
env = LIBVA_DRIVER_NAME,nvidia
"#;
        let v = parse_conf(t);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0], ("DP-1".into(), "3440x1440@144".into()));
    }
}
