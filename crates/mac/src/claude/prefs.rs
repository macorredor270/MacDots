//! The two choices the chat keeps between runs: colour theme and vim keys.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

use super::ui::{CORAL, DIM, GREY, WHITE};
use crate::util;

/// (name, accent, grey, dim, white); the first one is what the code paints with.
pub const TEMAS: [(&str, &str, &str, &str, &str); 5] = [
    ("mac", CORAL, GREY, DIM, WHITE),
    ("oceano", "\x1b[38;2;110;168;254m", GREY, DIM, WHITE),
    ("bosque", "\x1b[38;2;134;190;110m", GREY, DIM, WHITE),
    ("uva", "\x1b[38;2;187;154;247m", GREY, DIM, WHITE),
    (
        "contraste",
        "\x1b[38;2;255;158;100m",
        "\x1b[38;2;200;195;190m",
        "\x1b[38;2;160;152;146m",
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
        for (de, a) in [(CORAL, acento), (GREY, gris), (DIM, tenue), (WHITE, blanco)] {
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
    let Some(ruta) = ruta() else {
        return Ok(());
    };
    if let Some(dir) = ruta.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let v = json!({"tema": TEMAS[self::tema()].0, "vim": vim});
    std::fs::write(ruta, v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_only_swap_colours() {
        let f = format!("{CORAL}a{GREY}b");
        assert_eq!(tenir(&f, 0), f);
        assert_eq!(tenir(&f, 1), format!("{}a{GREY}b", TEMAS[1].1));
    }
}
