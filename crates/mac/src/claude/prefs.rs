//! What the chat keeps between runs: colour theme, vim keys, last agent and approved ones.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

use super::ui::{ACENTO, DIM, GREY, WHITE};
use crate::util;

/// (name, accent, grey, dim, white); the first one is what the code paints with.
pub const TEMAS: [(&str, &str, &str, &str, &str); 5] = [
    ("mac", ACENTO, GREY, DIM, WHITE),
    ("oceano", "\x1b[38;2;110;168;254m", GREY, DIM, WHITE),
    ("bosque", "\x1b[38;2;134;190;110m", GREY, DIM, WHITE),
    ("uva", "\x1b[38;2;187;154;247m", GREY, DIM, WHITE),
    (
        "contraste",
        "\x1b[38;2;255;255;254m",
        "\x1b[38;2;200;200;204m",
        "\x1b[38;2;160;160;165m",
        "\x1b[38;2;255;255;255m",
    ),
];

static TEMA: AtomicUsize = AtomicUsize::new(0);

pub fn tema() -> usize {
    TEMA.load(Ordering::Relaxed)
}

/// Repaints a finished frame with the chosen theme.
pub fn tenir(frame: &str, i: usize) -> String {
    let (_, acento, gris, tenue, blanco) = TEMAS[i];
    let mut out = frame.to_string();
    if i != 0 {
        for (de, a) in [
            (ACENTO, acento),
            (GREY, gris),
            (DIM, tenue),
            (WHITE, blanco),
        ] {
            out = out.replace(de, a);
        }
    }
    out
}

fn ruta() -> Option<PathBuf> {
    Some(util::home().ok()?.join(".config/mac/claude-chat.json"))
}

fn guardadas() -> Value {
    ruta()
        .and_then(|r| std::fs::read_to_string(r).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Applies the saved theme and says whether vim keys are on.
pub fn cargar() -> bool {
    let v = guardadas();
    if let Some(i) = TEMAS.iter().position(|t| v["tema"] == t.0) {
        TEMA.store(i, Ordering::Relaxed);
    }
    v["vim"] == true
}

pub fn guardar(tema: Option<usize>, vim: bool) -> std::io::Result<()> {
    if let Some(i) = tema {
        TEMA.store(i, Ordering::Relaxed);
    }
    cambiar(|v| {
        v["tema"] = json!(TEMAS[self::tema()].0);
        v["vim"] = json!(vim);
    })
}

/// Changes some settings and leaves the others as they are.
fn cambiar(f: impl FnOnce(&mut Value)) -> std::io::Result<()> {
    ruta().map_or(Ok(()), |r| cambiar_en(&r, f))
}

/// Several chats write here at once: one at a time, and nobody reads half a file.
fn cambiar_en(ruta: &Path, f: impl FnOnce(&mut Value)) -> std::io::Result<()> {
    let dir = ruta.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    let turno = std::fs::File::open(dir)?;
    turno.lock()?;
    let mut v = match std::fs::read_to_string(ruta) {
        Ok(t) => serde_json::from_str(&t)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Value::Null,
        Err(e) => return Err(e),
    };
    f(&mut v);
    let tmp = ruta.with_extension("tmp");
    std::fs::write(&tmp, v.to_string())?;
    std::fs::rename(&tmp, ruta)
}

/// The agent used last.
pub fn ultimo() -> Option<String> {
    guardadas()["agente"].as_str().map(String::from)
}

pub fn usar(agente: &str) -> std::io::Result<()> {
    cambiar(|v| v["agente"] = json!(agente))
}

/// Whether the user agreed to run an agent that is downloaded each time it changes.
pub fn aprobado(agente: &str) -> bool {
    guardadas()["aprobados"][agente] == true
}

pub fn aprobar(agente: &str) -> std::io::Result<()> {
    cambiar(|v| v["aprobados"][agente] = json!(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chats_that_save_at_once_lose_nothing() {
        let dir = std::env::temp_dir().join(format!("mac-prefs-{}", std::process::id()));
        let ruta = dir.join("p.json");
        std::thread::scope(|s| {
            for i in 0..16 {
                let ruta = &ruta;
                s.spawn(move || cambiar_en(ruta, |v| v[format!("k{i}")] = json!(i)).unwrap());
            }
        });
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&ruta).unwrap()).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 16);
        // a broken file is reported, not replaced by an empty one
        std::fs::write(&ruta, "{").unwrap();
        assert!(cambiar_en(&ruta, |v| v["a"] = json!(1)).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn themes_only_swap_colours() {
        let f = format!("{ACENTO}a{GREY}b");
        assert_eq!(tenir(&f, 0), f);
        assert_eq!(tenir(&f, 1), format!("{}a{GREY}b", TEMAS[1].1));
    }
}
