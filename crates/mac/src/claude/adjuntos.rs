//! Pictures named in a message travel with it as image blocks.

use std::{env, path::PathBuf, process::Command};

use serde_json::{Value, json};

/// The API takes 5 MB of base64, which is this much file.
const MAXIMO: u64 = 3_700_000;

fn tipo(ruta: &str) -> Option<&'static str> {
    match ruta.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// Image files named in `texto`, as a whole line or as a word.
pub fn rutas(texto: &str) -> Vec<(PathBuf, &'static str)> {
    let mut out: Vec<(PathBuf, &str)> = vec![];
    for l in texto.lines() {
        for c in std::iter::once(l).chain(l.split_whitespace()) {
            let c = c
                .trim()
                .trim_matches(['\'', '"', '`', '(', ')', ',', ':', '*']);
            let Some(media) = tipo(c) else { continue };
            let ruta = match c.strip_prefix("~/") {
                Some(r) => PathBuf::from(env::var("HOME").unwrap_or_default()).join(r),
                None => PathBuf::from(c),
            };
            if ruta.is_absolute() && ruta.is_file() && out.iter().all(|o| o.0 != ruta) {
                out.push((ruta, media));
            }
        }
    }
    out
}

/// Content of a user message: plain text, or text plus its images. Also returns
/// the files that had to stay out.
pub fn contenido(texto: &str) -> (Value, Vec<String>) {
    let (mut imagenes, mut fuera) = (vec![], vec![]);
    for (ruta, media) in rutas(texto) {
        let cabe = std::fs::metadata(&ruta).is_ok_and(|m| m.len() <= MAXIMO);
        let datos = cabe
            .then(|| Command::new("base64").arg("-w0").arg(&ruta).output().ok())
            .flatten()
            .filter(|o| o.status.success());
        match datos {
            Some(o) => imagenes.push(json!({"type": "image", "source": {"type": "base64",
                "media_type": media, "data": String::from_utf8_lossy(&o.stdout)}})),
            None => fuera.push(ruta.display().to_string()),
        }
    }
    if imagenes.is_empty() {
        return (json!(texto), fuera);
    }
    imagenes.insert(0, json!({"type": "text", "text": texto}));
    (Value::Array(imagenes), fuera)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attaches_only_existing_pictures() {
        let f = env::temp_dir().join(format!("mac adjunto {}.png", std::process::id()));
        std::fs::write(&f, b"abc").unwrap();
        let (c, fuera) = contenido(&format!("{}\n/no/existe.png nota.png", f.display()));
        std::fs::remove_file(&f).unwrap();
        assert!(fuera.is_empty());
        assert_eq!(c.as_array().unwrap().len(), 2);
        assert_eq!(c[1]["source"]["data"], "YWJj");
        assert_eq!(contenido("hola").0, "hola");
    }
}
