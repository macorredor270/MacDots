//! Si una ejecución se corta a medias (se cierra la ventana, se va la luz, falla
//! la red), al repetirla se sigue por donde iba en vez de empezar de cero.
//!
//! El archivo guarda una clave (versión del proyecto y opciones) y las secciones
//! ya terminadas. Se borra cuando todo sale bien.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Secciones largas que no dejan datos que otra necesite: se pueden saltar.
pub const REANUDABLES: &[&str] = &[
    "paquetes",
    "shell",
    "servicios",
    "tema",
    "sistema",
    "estabilidad",
    "seguridad",
    "arranque",
    "login",
];

/// Pasado un día, el equipo puede haber cambiado: se repasa todo.
const CADUCA: Duration = Duration::from_secs(24 * 3600);

pub fn ruta(home: &Path) -> PathBuf {
    home.join(".local/state/macdots/progress")
}

/// Lo ya hecho con esta misma clave. Con otra versión u otras opciones, nada.
pub fn hechas(archivo: &Path, clave: &str) -> Vec<String> {
    let reciente = fs::metadata(archivo)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|edad| edad < CADUCA);
    if !reciente {
        return Vec::new();
    }
    let texto = fs::read_to_string(archivo).unwrap_or_default();
    let mut lineas = texto.lines();
    if lineas.next() != Some(clave) {
        return Vec::new();
    }
    lineas.map(str::to_string).collect()
}

/// Deja constancia de que hay una ejecución en marcha, conservando lo ya hecho.
pub fn empezar(archivo: &Path, clave: &str) {
    let previas = hechas(archivo, clave);
    if let Some(dir) = archivo.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let mut texto = format!("{clave}\n");
    for seccion in previas {
        texto.push_str(&seccion);
        texto.push('\n');
    }
    let temporal = archivo.with_extension("nuevo");
    if fs::write(&temporal, texto).is_ok() {
        let _ = fs::rename(&temporal, archivo);
    }
}

pub fn apuntar(archivo: &Path, seccion: &str) {
    if let Ok(mut f) = fs::OpenOptions::new().append(true).open(archivo) {
        let _ = writeln!(f, "{seccion}");
    }
}

pub fn olvidar(archivo: &Path) {
    let _ = fs::remove_file(archivo);
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn temporal(nombre: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("progreso-{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("progress")
    }

    #[test]
    fn sigue_por_donde_iba_solo_con_la_misma_clave() {
        let f = temporal("clave");
        empezar(&f, "v1 P1");
        apuntar(&f, "paquetes");
        apuntar(&f, "tema");
        assert_eq!(hechas(&f, "v1 P1"), ["paquetes", "tema"]);
        assert!(hechas(&f, "v2 P1").is_empty());
        // Volver a empezar la misma no pierde lo hecho; otra, sí.
        empezar(&f, "v1 P1");
        assert_eq!(hechas(&f, "v1 P1").len(), 2);
        empezar(&f, "v2 P1");
        assert!(hechas(&f, "v2 P1").is_empty());
        olvidar(&f);
        assert!(!f.exists());
    }

    #[test]
    fn lo_de_hace_mas_de_un_dia_se_repasa() {
        let f = temporal("vieja");
        empezar(&f, "v1");
        apuntar(&f, "paquetes");
        let antes = SystemTime::now() - CADUCA - Duration::from_secs(60);
        fs::File::options()
            .write(true)
            .open(&f)
            .unwrap()
            .set_modified(antes)
            .unwrap();
        assert!(hechas(&f, "v1").is_empty());
    }
}
