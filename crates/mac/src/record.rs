//! Grabar la pantalla, cuentagotas y capturas anotadas.
//! Uso: `mac grabar` (empieza o termina), `mac color`, `mac anotar`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::util::{self, notify as avisar};

const GRABADOR: &str = "gpu-screen-recorder";

/// Si falta el programa lo dice en pantalla: con un atajo no hay terminal.
fn exigir(programa: &str) -> Result<(), String> {
    if util::has(programa) {
        return Ok(());
    }
    avisar(
        &format!("Falta {programa}"),
        "Escribe «actualizar» en una terminal para instalarlo.",
    );
    Err(format!("falta {programa}: escribe «actualizar»"))
}

fn marca() -> String {
    util::output_trim("date", &["+%F_%H-%M-%S"]).unwrap_or_else(|| "captura".to_string())
}

fn carpeta(relativa: &str) -> Result<PathBuf, String> {
    let dir = util::home()?.join(relativa);
    fs::create_dir_all(&dir).map_err(|e| format!("no pude crear {}: {e}", dir.display()))?;
    Ok(dir)
}

fn ficha_grabacion() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join("macdots-recording")
}

/// PID de la grabación en curso, comprobando que sigue siendo el grabador
/// (el núcleo recorta el nombre del proceso a 15 letras).
fn grabando(ficha: &Path, proc: &Path) -> Option<u32> {
    let pid: u32 = fs::read_to_string(ficha).ok()?.trim().parse().ok()?;
    let nombre = fs::read_to_string(proc.join(pid.to_string()).join("comm")).ok()?;
    GRABADOR.starts_with(nombre.trim()).then_some(pid)
}

/// Monitor con el foco según `hyprctl monitors -j`.
fn monitor_activo(json: &str) -> Option<String> {
    let lista: serde_json::Value = serde_json::from_str(json).ok()?;
    lista
        .as_array()?
        .iter()
        .find(|m| m["focused"] == true)
        .and_then(|m| m["name"].as_str())
        .map(str::to_string)
}

pub fn grabar() -> Result<(), String> {
    let ficha = ficha_grabacion();
    if let Some(pid) = grabando(&ficha, Path::new("/proc")) {
        // SIGINT: el grabador cierra bien el archivo antes de salir.
        let ok = Command::new("kill")
            .args(["-INT", &pid.to_string()])
            .status()
            .is_ok_and(|s| s.success());
        let _ = fs::remove_file(&ficha);
        if !ok {
            return Err("no pude detener la grabación".to_string());
        }
        avisar("Grabación guardada", "En ~/Videos/Grabaciones");
        return Ok(());
    }
    exigir(GRABADOR)?;
    let destino = carpeta("Videos/Grabaciones")?.join(format!("{}.mp4", marca()));
    let pantalla = util::output_trim("hyprctl", &["monitors", "-j"])
        .and_then(|j| monitor_activo(&j))
        .unwrap_or_else(|| "screen".to_string());
    let mut hijo = Command::new(GRABADOR)
        .args(["-w", &pantalla, "-f", "60", "-a", "default_output", "-o"])
        .arg(&destino)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("no pude empezar a grabar: {e}"))?;
    // Without a usable screen or encoder it closes at once.
    std::thread::sleep(Duration::from_secs(1));
    if let Ok(Some(salida)) = hijo.try_wait() {
        avisar(
            "No se pudo grabar",
            "gpu-screen-recorder se cerró al empezar.",
        );
        return Err(format!("{GRABADOR} se cerró al empezar ({salida})"));
    }
    fs::write(&ficha, hijo.id().to_string()).map_err(|e| format!("no pude anotar el PID: {e}"))?;
    avisar("Grabando", "Pulsa el mismo atajo para terminar.");
    Ok(())
}

pub fn color() -> Result<(), String> {
    exigir("hyprpicker")?;
    let out = util::output("hyprpicker", &["-a"])?;
    let valor = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && !valor.is_empty() {
        avisar("Color copiado", &valor);
    }
    Ok(())
}

pub fn anotar() -> Result<(), String> {
    for programa in ["grim", "slurp", "satty"] {
        exigir(programa)?;
    }
    let Some(zona) = util::output_trim("slurp", &[]).filter(|z| !z.is_empty()) else {
        return Ok(()); // cancelado con Esc
    };
    std::thread::sleep(Duration::from_millis(60));
    let destino = carpeta("Pictures/Screenshots")?.join(format!("anotada-{}.png", marca()));
    let mut grim = Command::new("grim")
        .args(["-g", &zona, "-"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("no pude capturar: {e}"))?;
    let entrada = grim.stdout.take().ok_or("grim no entregó la imagen")?;
    let ok = Command::new("satty")
        .args(["--filename", "-", "--copy-command", "wl-copy"])
        .arg("--output-filename")
        .arg(&destino)
        .stdin(entrada)
        .status()
        .is_ok_and(|s| s.success());
    let _ = grim.wait();
    ok.then_some(())
        .ok_or_else(|| "no pude abrir el editor de capturas".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_reconoce_su_propia_grabacion() {
        let t = std::env::temp_dir().join(format!("mac-grabar-{}", std::process::id()));
        fs::create_dir_all(t.join("proc/42")).unwrap();
        fs::create_dir_all(t.join("proc/43")).unwrap();
        fs::write(t.join("proc/42/comm"), "gpu-screen-reco\n").unwrap();
        fs::write(t.join("proc/43/comm"), "firefox\n").unwrap();
        let ficha = t.join("ficha");
        fs::write(&ficha, "42").unwrap();
        assert_eq!(grabando(&ficha, &t.join("proc")), Some(42));
        fs::write(&ficha, "43").unwrap();
        assert_eq!(grabando(&ficha, &t.join("proc")), None);
        fs::write(&ficha, "basura").unwrap();
        assert_eq!(grabando(&ficha, &t.join("proc")), None);
        fs::remove_dir_all(t).unwrap();
    }

    #[test]
    fn elige_el_monitor_con_foco() {
        let j = r#"[{"name":"A","focused":false},{"name":"B","focused":true}]"#;
        assert_eq!(monitor_activo(j).as_deref(), Some("B"));
        assert_eq!(monitor_activo("no es json"), None);
    }
}
