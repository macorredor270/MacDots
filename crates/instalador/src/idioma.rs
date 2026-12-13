//! Idioma elegido y textos del menú de arranque.

use std::env;
use std::fs;
use std::path::Path;

/// Mismo orden que las columnas de i18n/*.jsonl y que LANGS en src/i18n.ts.
pub const IDIOMAS: [&str; 12] = [
    "es", "en", "pt", "fr", "de", "it", "ru", "pl", "tr", "zh", "ja", "ko",
];

pub fn conocido(s: &str) -> Option<&'static str> {
    IDIOMAS.into_iter().find(|i| *i == s)
}

/// `~/.config/macdots/idioma`; si no, el idioma del sistema; si no, inglés.
pub fn elegido(home: &Path) -> &'static str {
    let guardado = fs::read_to_string(home.join(".config/macdots/idioma")).unwrap_or_default();
    conocido(guardado.trim()).unwrap_or_else(del_sistema)
}

pub fn del_sistema() -> &'static str {
    let lang = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|v| env::var(v).ok().filter(|s| !s.is_empty()))
        .unwrap_or_default();
    lang.get(..2).and_then(conocido).unwrap_or("en")
}

pub fn guardar(home: &Path, idioma: &str) -> std::io::Result<()> {
    let dir = home.join(".config/macdots");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("idioma"), format!("{idioma}\n"))
}

/// Frases del menú de arranque en ese idioma, por su texto en español.
pub fn textos_grub(repo: &Path, idioma: &str) -> Vec<(String, String)> {
    textos(repo, "i18n/grub.jsonl", idioma)
}

/// Pares (español, idioma) de una tabla de `i18n/`.
pub fn textos(repo: &Path, tabla: &str, idioma: &str) -> Vec<(String, String)> {
    let columna = IDIOMAS.iter().position(|i| *i == idioma).unwrap_or(1);
    fs::read_to_string(repo.join(tabla))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Vec<String>>(l).ok())
        .filter_map(|f| Some((f.first()?.clone(), f.get(columna)?.clone())))
        .collect()
}
