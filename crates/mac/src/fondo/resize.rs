//! Fondos ajustados a los píxeles de una pantalla.
//!
//! Se guarda una copia JPEG en caché (cuatro veces menos CPU que el PNG). Si la imagen de origen cambia, el hash
//! cambia y se genera otra. Nunca se toca el archivo original.

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::pantallas::Pantalla;
use super::state::{Mode, State};

pub fn preparar(
    state: &State,
    img: &Path,
    mode: Mode,
    pantalla: &Pantalla,
) -> Result<PathBuf, String> {
    if !super::wallpaper::has("magick") {
        return Ok(img.to_path_buf());
    }

    let dir = state.dir.join("ajustes").join(pantalla.resolucion());
    fs::create_dir_all(&dir).map_err(|e| format!("no pude crear {}: {e}", dir.display()))?;
    let clave = clave(img, mode, pantalla);
    let out = dir.join(format!("{clave}.jpg"));
    if out.is_file() {
        return Ok(out);
    }
    // Ya mide lo que la pantalla: nada que recalcular.
    if medidas(img) == Some((pantalla.ancho, pantalla.alto)) {
        return Ok(img.to_path_buf());
    }

    let tmp = dir.join(format!(".{clave}.tmp.{}.jpg", std::process::id()));
    let mut src = img.as_os_str().to_os_string();
    src.push("[0]");
    let mut cmd = suave();
    // Los JPEG grandes se decodifican ya reducidos.
    if mode != Mode::Center {
        cmd.args(["-define", &format!("jpeg:size={}", pantalla.resolucion())]);
    }
    cmd.arg(src)
        .arg("-auto-orient")
        .args(["-filter", "Triangle"]);
    match mode {
        Mode::Fill => {
            cmd.args(["-resize", &format!("{}x{}^", pantalla.ancho, pantalla.alto)]);
            cmd.args(["-gravity", "center"]);
            let x = foco(img).zip(medidas(img)).map_or(0, |(f, src)| {
                desplazamiento(src, (pantalla.ancho, pantalla.alto), f)
            });
            cmd.args(["-extent", &format!("{}{x:+}+0", pantalla.resolucion())]);
        }
        Mode::Fit => {
            cmd.args(["-resize", &pantalla.resolucion()]);
            cmd.args(["-background", "#101010"]);
            cmd.args(["-gravity", "center"]);
            cmd.args(["-extent", &pantalla.resolucion()]);
        }
        Mode::Center => {
            cmd.args(["-background", "#101010"]);
            cmd.args(["-gravity", "center"]);
            cmd.args(["-extent", &pantalla.resolucion()]);
        }
    }
    cmd.args(["-strip", "-background", "#101010", "-flatten"]);
    cmd.args(["-sampling-factor", "4:4:4", "-quality", "95"]);
    cmd.arg(format!("jpg:{}", tmp.display()));
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let ok = cmd.status().map(|s| s.success()).unwrap_or(false);
    if !ok || !tmp.is_file() {
        let _ = fs::remove_file(&tmp);
        return Err(format!(
            "no pude ajustar {} a {}x{}",
            img.display(),
            pantalla.ancho,
            pantalla.alto
        ));
    }
    if let Err(e) = fs::rename(&tmp, &out) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("no pude guardar {}: {e}", out.display()));
    }
    Ok(out)
}

/// ImageMagick sin acaparar el equipo: dos hilos y prioridad baja, para que
/// un portátil no se caliente al cambiar de fondo.
pub fn suave() -> Command {
    let mut cmd = Command::new(if super::wallpaper::has("nice") {
        "nice"
    } else {
        "magick"
    });
    if cmd.get_program() == "nice" {
        cmd.args(["-n", "10", "magick"]);
    }
    cmd.args(["-limit", "thread", "2"]);
    cmd
}

/// Dónde está la M (de 0 a 1, en horizontal) en las muestras incluidas: al
/// recortar para pantallas que no son 16:9 se encuadra ahí y no en el centro.
fn foco(img: &Path) -> Option<f64> {
    match img.file_name()?.to_str()? {
        "sample-01.jpg" | "sample-02.jpg" | "sample-03.jpg" => Some(0.74),
        "sample-05.jpg" => Some(0.70),
        _ => None,
    }
}

fn medidas(img: &Path) -> Option<(u32, u32)> {
    let mut src = img.as_os_str().to_os_string();
    src.push("[0]");
    let out = Command::new("magick")
        .args(["identify", "-ping", "-format", "%w %h"])
        .arg(src)
        .output()
        .ok()?;
    let texto = String::from_utf8_lossy(&out.stdout);
    let (w, h) = texto.trim().split_once(' ')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

/// Píxeles que hay que mover el recorte desde el centro, sin salirse.
fn desplazamiento(src: (u32, u32), dst: (u32, u32), foco: f64) -> i64 {
    let escala = f64::max(
        f64::from(dst.0) / f64::from(src.0),
        f64::from(dst.1) / f64::from(src.1),
    );
    let sobra = (f64::from(src.0) * escala - f64::from(dst.0)).max(0.0);
    let izquierda = foco * f64::from(src.0) * escala - f64::from(dst.0) / 2.0;
    (izquierda.clamp(0.0, sobra) - sobra / 2.0).round() as i64
}

fn clave(img: &Path, mode: Mode, pantalla: &Pantalla) -> String {
    let mut h = DefaultHasher::new();
    img.to_string_lossy().hash(&mut h);
    if let Ok(meta) = fs::metadata(img) {
        meta.len().hash(&mut h);
        if let Ok(t) = meta.modified() {
            t.hash(&mut h);
        }
    }
    mode.name().hash(&mut h);
    foco(img).map(f64::to_bits).hash(&mut h);
    pantalla.ancho.hash(&mut h);
    pantalla.alto.hash(&mut h);
    format!("{:016x}", h.finish())
}

#[cfg(test)]
mod tests {
    use super::{clave, desplazamiento};

    #[test]
    fn encuadra_sin_salirse_de_la_imagen() {
        // 16:9 en 16:9: no sobra nada.
        assert_eq!(desplazamiento((2000, 1125), (1920, 1080), 0.74), 0);
        // 5:4 y vertical: se va a la derecha, sin pasar del borde.
        assert_eq!(desplazamiento((2000, 1125), (1280, 1024), 0.74), 270);
        assert_eq!(desplazamiento((2000, 1125), (1080, 1920), 0.74), 819);
        assert_eq!(desplazamiento((2000, 1125), (1280, 1024), 0.5), 0);
    }
    use crate::fondo::pantallas::Pantalla;
    use crate::fondo::state::Mode;

    #[test]
    fn la_clave_cambia_con_la_resolucion_y_el_modo() {
        let p = Pantalla {
            name: "DP-1".into(),
            ancho: 1920,
            alto: 1080,
        };
        let a = clave(std::path::Path::new("/tmp/a.png"), Mode::Fill, &p);
        let b = clave(std::path::Path::new("/tmp/a.png"), Mode::Fit, &p);
        assert_ne!(a, b);
        assert_eq!(a.len(), 16);
    }
}
