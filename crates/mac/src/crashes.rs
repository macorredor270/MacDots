//! `mac fallos enviar`: manda al servidor de MacDots los errores nuevos de la
//! shell, sin datos personales. Se apaga escribiendo "no" en
//! ~/.config/macdots/informes (Ajustes → Diagnóstico).

use std::collections::HashSet;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::util::{home, output_trim};

const MAXIMO_POR_RONDA: usize = 5;

pub struct Fallo {
    pub mensaje: String,
    pub pila: String,
}

pub fn activado(home: &Path) -> bool {
    fs::read_to_string(home.join(".config/macdots/informes")).map_or(true, |t| t.trim() != "no")
}

/// Errores de QML (`@modules/x.qml[12:3]: TypeError: …`) y pánicos de `macd`, sin repetir.
pub fn extraer(log: &str) -> Vec<Fallo> {
    let mut fallos: Vec<Fallo> = Vec::new();
    let mut vistos = HashSet::new();
    let mut lineas = log.lines().map(sin_color).peekable();
    while let Some(l) = lineas.next() {
        let (mensaje, pila) = if let Some((donde, error)) = error_qml(&l) {
            (error, donde)
        } else if l.contains("panicked at ") {
            (lineas.peek().cloned().unwrap_or_default(), l)
        } else {
            continue;
        };
        if vistos.insert((mensaje.clone(), pila.clone())) {
            fallos.push(Fallo { mensaje, pila });
        }
    }
    fallos
}

fn error_qml(linea: &str) -> Option<(String, String)> {
    let (antes, error) = linea.split_once("]: ")?;
    let tipo = error.split(':').next()?;
    let donde = antes.split_whitespace().last()?;
    (donde.contains(".qml[") && tipo.ends_with("Error"))
        .then(|| (format!("{donde}]"), error.trim().to_string()))
}

/// Quickshell colorea su registro.
fn sin_color(linea: &str) -> String {
    let mut partes = linea.split('\x1b');
    let mut limpia = partes.next().unwrap_or_default().to_string();
    for parte in partes {
        limpia.push_str(parte.split_once('m').map_or("", |(_, texto)| texto));
    }
    limpia
}

/// Quita lo que identifica a la persona: carpeta personal, usuario y nombre del equipo.
pub fn anonimizar(texto: &str, home: &str, usuario: &str, equipo: &str) -> String {
    let mut t = texto.replace(home, "~");
    // El equipo antes que el usuario: "portatil-ana" no debe quedar a medias.
    for (dato, cambio) in [(equipo, "<equipo>"), (usuario, "<usuario>")] {
        if dato.len() >= 3 {
            t = t.replace(dato, cambio);
        }
    }
    t
}

fn servidor(home: &Path) -> Option<String> {
    let repo = crate::shell::project().ok()?;
    [
        home.join(".config/macdots/comunidad.url"),
        repo.join("config/comunidad.url"),
    ]
    .iter()
    .filter_map(|p| fs::read_to_string(p).ok())
    .flat_map(|t| {
        t.lines()
            .map(str::trim)
            .map(String::from)
            .collect::<Vec<_>>()
    })
    .find(|l| {
        (l.starts_with("https://") || l.starts_with("http://")) && !l.contains(char::is_whitespace)
    })
    .map(|l| l.trim_end_matches('/').to_string())
}

/// Identificador anónimo y estable: resumen de /etc/machine-id con sal propia.
pub fn id_equipo() -> String {
    let id = fs::read_to_string("/etc/machine-id").unwrap_or_default();
    resumen(&format!("macdots-informes:{}", id.trim()))
}

fn resumen(texto: &str) -> String {
    let Ok(mut hijo) = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    else {
        return String::new();
    };
    if let Some(mut entrada) = hijo.stdin.take() {
        let _ = entrada.write_all(texto.as_bytes());
    }
    hijo.wait_with_output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.split_whitespace().next().map(String::from))
        .unwrap_or_default()
}

fn sistema() -> serde_json::Value {
    let distro = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|t| {
            t.lines().find_map(|l| {
                l.strip_prefix("PRETTY_NAME=")
                    .map(|v| v.trim_matches('"').to_string())
            })
        })
        .unwrap_or_default();
    let kernel = output_trim("uname", &["-r"]).unwrap_or_default();
    let hyprland = output_trim("hyprctl", &["version", "-j"])
        .and_then(|j| serde_json::from_str::<serde_json::Value>(&j).ok())
        .and_then(|v| v["tag"].as_str().map(String::from))
        .unwrap_or_default();
    serde_json::json!({ "distro": distro, "kernel": kernel, "hyprland": hyprland })
}

/// POST con curl; el cuerpo va por la entrada estándar, nunca en la línea de órdenes.
pub fn enviar_json(url: &str, cuerpo: &serde_json::Value) -> bool {
    let Ok(mut hijo) = Command::new("curl")
        .args([
            "-sf",
            "--max-time",
            "15",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut entrada) = hijo.stdin.take() {
        let _ = entrada.write_all(cuerpo.to_string().as_bytes());
    }
    hijo.wait().is_ok_and(|s| s.success())
}

fn estado_dir(home: &Path) -> PathBuf {
    home.join(".local/state/macdots")
}

pub fn run(args: &[String]) -> Result<(), String> {
    let home = home()?;
    let simular = args.iter().any(|a| a == "--simular");
    match args.first().map(String::as_str) {
        Some("enviar") => {}
        Some("estado") | None => {
            println!(
                "{}",
                if activado(&home) {
                    "activado"
                } else {
                    "desactivado"
                }
            );
            return Ok(());
        }
        Some(otra) => return Err(format!("orden desconocida: {otra} (enviar | estado)")),
    }
    if !activado(&home) {
        return Ok(());
    }
    let log = crate::shell::log_file()?;
    let Ok(texto) = fs::read(&log) else {
        return Ok(());
    };
    // Solo lo nuevo desde la última vez; si el registro se vació, desde el principio.
    let marca = estado_dir(&home).join("fallos.pos");
    let antes: usize = fs::read_to_string(&marca)
        .ok()
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0);
    let desde = if antes > texto.len() { 0 } else { antes };
    let nuevo = String::from_utf8_lossy(&texto[desde..]);
    let fallos = extraer(&nuevo);
    let guardar_marca = || {
        let _ = fs::create_dir_all(estado_dir(&home));
        let _ = fs::write(&marca, texto.len().to_string());
    };
    if fallos.is_empty() {
        guardar_marca();
        return Ok(());
    }
    let Some(url) = servidor(&home) else {
        guardar_marca();
        return Ok(());
    };
    let h = home.to_string_lossy().to_string();
    let usuario = std::env::var("USER").unwrap_or_default();
    let equipo = fs::read_to_string("/etc/hostname")
        .unwrap_or_default()
        .trim()
        .to_string();
    let base = serde_json::json!({
        "origen": "shell",
        "version": env!("CARGO_PKG_VERSION"),
        "equipo": id_equipo(),
        "sistema": sistema(),
    });
    let mut enviados = 0;
    for f in fallos.iter().take(MAXIMO_POR_RONDA) {
        let mut cuerpo = base.clone();
        cuerpo["mensaje"] = anonimizar(&f.mensaje, &h, &usuario, &equipo).into();
        cuerpo["pila"] = anonimizar(&f.pila, &h, &usuario, &equipo).into();
        if simular {
            println!(
                "{}",
                serde_json::to_string_pretty(&cuerpo).unwrap_or_default()
            );
            continue;
        }
        if enviar_json(&format!("{url}/fallos"), &cuerpo) {
            enviados += 1;
        } else {
            // Sin servidor: se reintenta en la próxima ronda.
            return Ok(());
        }
    }
    if !simular {
        guardar_marca();
        if enviados > 0 {
            println!("{enviados} fallos enviados");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\x1b[33m  WARN\x1b[0m scene: @modules/bar/Bar.qml[12:-1]: TypeError: Cannot read property 'x' of null\n\
  WARN scene: @modules/bar/Bar.qml[12:-1]: TypeError: Cannot read property 'x' of null\n\
  WARN scene: @modules/bar/Bar.qml[3:1]: QML Row: Binding loop detected\n\
 ERROR qml: macd: no such screen: DP-1\n\
thread 'main' (7) panicked at crates/macd/src/main.rs:3:5:\n\
index out of bounds\n";

    #[test]
    fn solo_errores_sin_tratar_y_sin_repetir() {
        let f = extraer(LOG);
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].mensaje, "TypeError: Cannot read property 'x' of null");
        assert_eq!(f[0].pila, "@modules/bar/Bar.qml[12:-1]");
        assert_eq!(f[1].mensaje, "index out of bounds");
        assert!(f[1].pila.contains("main.rs:3:5"));
    }

    #[test]
    fn quita_carpeta_usuario_y_equipo() {
        let t = anonimizar(
            "/home/ana/x ana en portatil-ana",
            "/home/ana",
            "ana",
            "portatil-ana",
        );
        assert!(!t.contains("ana") && !t.contains("portatil"), "{t}");
        assert!(t.starts_with("~/x"));
    }
}
