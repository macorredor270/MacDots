//! Rutas e imágenes: expandir `~`, normalizar, validar y recorrer carpetas.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];
const MAX_DEPTH: usize = 32;

pub fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            let e = e.to_ascii_lowercase();
            EXTENSIONS.contains(&e.as_str())
        })
        .unwrap_or(false)
}

/// Expande `~`, resuelve una ruta relativa contra el directorio actual y quita
/// `.` y `..` sin tocar enlaces simbólicos (la carpeta puede no existir).
pub fn expand(raw: &str, home: &Path) -> PathBuf {
    let t = raw.trim();
    let p = if t == "~" {
        home.to_path_buf()
    } else if let Some(rest) = t.strip_prefix("~/") {
        home.join(rest)
    } else {
        PathBuf::from(t)
    };
    let p = if p.is_absolute() {
        p
    } else {
        env::current_dir().map(|c| c.join(&p)).unwrap_or(p)
    };
    normalize(&p)
}

fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::RootDir | Component::Prefix(_) | Component::Normal(_) => {
                out.push(c.as_os_str())
            }
        }
    }
    out
}

/// Ruta absoluta real. Falla con un mensaje útil si no existe.
pub fn canonical(raw: &str, home: &Path) -> Result<PathBuf, String> {
    let p = expand(raw, home);
    fs::canonicalize(&p).map_err(|_| format!("no existe: {}", p.display()))
}

/// La foto de usuario del bloqueo: nunca se ofrece ni se pone como fondo.
pub fn es_avatar(path: &Path) -> bool {
    path.file_stem()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.to_ascii_lowercase().starts_with("avatar"))
}

/// Imágenes de las carpetas, las más nuevas primero y sin repetir.
/// Ignora archivos y carpetas ocultos y no sigue bucles de enlaces.
pub fn scan(folders: &[String], recursive: bool) -> Vec<PathBuf> {
    let mut found: Vec<(PathBuf, SystemTime)> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut visited_dirs: HashSet<PathBuf> = HashSet::new();

    for folder in folders {
        let root = Path::new(folder);
        match fs::metadata(root) {
            Ok(m) if m.is_dir() => {}
            _ => continue,
        }
        let mut stack = vec![(root.to_path_buf(), 0usize)];
        while let Some((dir, depth)) = stack.pop() {
            if let Ok(real) = fs::canonicalize(&dir) {
                if !visited_dirs.insert(real) {
                    continue;
                }
            }
            let entries = match fs::read_dir(&dir) {
                Ok(r) => r,
                Err(_) => continue,
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                if name.to_string_lossy().starts_with('.') {
                    continue;
                }
                let path = entry.path();
                let meta = match fs::metadata(&path) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                if meta.is_dir() {
                    if recursive && depth < MAX_DEPTH {
                        stack.push((path, depth + 1));
                    }
                } else if meta.is_file() && is_image(&path) && !es_avatar(&path) {
                    let key = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                    if seen.insert(key) {
                        let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
                        found.push((path, mtime));
                    }
                }
            }
        }
    }

    found.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    found.into_iter().map(|(p, _)| p).collect()
}

/// Texto seguro para el protocolo de líneas que lee TypeTest.
pub fn to_line(path: &Path) -> Option<String> {
    path.to_str()
        .filter(|s| !s.contains('\n') && !s.contains('\r'))
        .map(str::to_string)
}
