//! Fondos ajustados a los píxeles de una pantalla.
//!
//! Se guarda una copia PNG en caché. Si la imagen de origen cambia, el hash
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
    let out = dir.join(format!("{clave}.png"));
    if out.is_file() {
        return Ok(out);
    }

    let tmp = dir.join(format!(".{clave}.tmp.{}.png", std::process::id()));
    let mut src = img.as_os_str().to_os_string();
    src.push("[0]");
    let mut cmd = Command::new("magick");
    cmd.arg(src).arg("-auto-orient");
    match mode {
        Mode::Fill => {
            cmd.args(["-resize", &format!("{}x{}^", pantalla.ancho, pantalla.alto)]);
            cmd.args(["-gravity", "center"]);
            cmd.args(["-extent", &pantalla.resolucion()]);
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
    cmd.args(["-strip"]);
    cmd.args(["-define", "png:compression-level=9"]);
    cmd.arg(format!("png:{}", tmp.display()));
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
    pantalla.ancho.hash(&mut h);
    pantalla.alto.hash(&mut h);
    format!("{:016x}", h.finish())
}

#[cfg(test)]
mod tests {
    use super::clave;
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
