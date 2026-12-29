//! Idioma elegido y frases del instalador y del menú de arranque.

use std::collections::HashMap;
use std::env;
use std::fmt::{self, Display};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

/// Mismo orden que las columnas de `i18n/grub.jsonl` y `i18n/install.jsonl`.
pub const IDIOMAS: [&str; 12] = [
    "es", "en", "pt", "fr", "de", "it", "ru", "pl", "tr", "zh", "ja", "ko",
];

pub fn conocido(s: &str) -> Option<&'static str> {
    IDIOMAS.into_iter().find(|i| *i == s)
}

/// Las frases del instalador en el idioma elegido, por su texto en español.
static FRASES: OnceLock<HashMap<String, String>> = OnceLock::new();

/// La consola de texto no tiene letras para estos: ahí se escribe en inglés.
const SIN_LETRAS: [&str; 4] = ["ru", "zh", "ja", "ko"];

/// Una frase del instalador: en español la reconoce el diagnóstico, `vista` es la que se lee.
#[derive(Clone, Debug)]
pub struct Frase {
    pub es: String,
    pub vista: String,
}

impl Frase {
    /// Pone los `{nombre}` después de traducir: cada idioma los ordena a su manera.
    pub fn con(plantilla: &str, valores: &[(&str, &dyn Display)]) -> Self {
        let poner = |texto: String| {
            valores.iter().fold(texto, |texto, (nombre, valor)| {
                texto.replace(&format!("{{{nombre}}}"), &valor.to_string())
            })
        };
        Self {
            es: poner(plantilla.to_string()),
            vista: poner(tr(plantilla)),
        }
    }
}

impl From<&str> for Frase {
    fn from(texto: &str) -> Self {
        Self::con(texto, &[])
    }
}

impl Display for Frase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.vista)
    }
}

/// `frase!("faltan {n} paquetes", n = lista.len())`. `cargo xtask i18n` comprueba que está
/// en `i18n/install.jsonl`.
#[macro_export]
macro_rules! frase {
    ($texto:literal $(, $nombre:ident $(= $valor:expr)?)* $(,)?) => {
        $crate::language::Frase::con($texto, &[$($crate::frase!(@ $nombre $(= $valor)?)),*])
    };
    (@ $nombre:ident = $valor:expr) => {
        (stringify!($nombre), &$valor as &dyn std::fmt::Display)
    };
    (@ $nombre:ident) => {
        (stringify!($nombre), &$nombre as &dyn std::fmt::Display)
    };
}

/// Carga las frases del idioma elegido. Sin llamarla, todo sale en español.
pub fn cargar(repo: &Path, idioma: &str) {
    let consola = env::var("TERM").is_ok_and(|t| t == "linux");
    let idioma = if consola && SIN_LETRAS.contains(&idioma) {
        "en"
    } else {
        idioma
    };
    if idioma == IDIOMAS[0] {
        return;
    }
    let frases = textos(repo, "i18n/install.jsonl", idioma)
        .into_iter()
        .map(|(es, propia)| {
            (
                es,
                if consola {
                    con_letras_de_consola(&propia)
                } else {
                    propia
                },
            )
        })
        .collect();
    // Solo se carga una vez, al empezar.
    let _ = FRASES.set(frases);
}

/// Una frase fija en el idioma elegido. Lo que la rodea (sangría, saltos) se conserva.
pub fn tr(texto: &str) -> String {
    let clave = texto.trim();
    match FRASES.get().and_then(|f| f.get(clave)) {
        Some(propia) => texto.replacen(clave, propia, 1),
        None => texto.to_string(),
    }
}

/// La letra de la consola solo trae los acentos del español, el francés y el alemán.
fn con_letras_de_consola(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'ã' | 'ą' => 'a',
            'Ã' | 'À' | 'Á' | 'Â' => 'A',
            'õ' => 'o',
            'Ó' | 'Õ' | 'Ô' => 'O',
            'ć' => 'c',
            'ę' => 'e',
            'È' | 'Ê' => 'E',
            'ğ' => 'g',
            'ı' => 'i',
            'İ' | 'Í' => 'I',
            'ł' => 'l',
            'Ł' => 'L',
            'ń' => 'n',
            'ś' | 'ş' => 's',
            'Ś' | 'Ş' => 'S',
            'ź' | 'ż' => 'z',
            'Ź' | 'Ż' => 'Z',
            'Ú' => 'U',
            '’' => '\'',
            '„' | '“' | '”' => '"',
            '–' | '—' => '-',
            c => c,
        })
        .collect()
}

/// Celdas que ocupa en una terminal: las letras chinas, japonesas y coreanas valen dos.
pub fn ancho(texto: &str) -> usize {
    texto
        .chars()
        .map(|c| match u32::from(c) {
            0x1100..=0x115F
            | 0x2E80..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE6F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6 => 2,
            _ => 1,
        })
        .sum()
}

/// Sí o no en cualquiera de los idiomas; `None` si no se entiende.
pub fn dice_si(respuesta: &str) -> Option<bool> {
    const SI: [&str; 19] = [
        "s", "si", "sí", "sì", "sim", "y", "yes", "o", "oui", "j", "ja", "д", "да", "t", "tak",
        "e", "evet", "是", "はい",
    ];
    const NO: [&str; 11] = [
        "n", "no", "non", "nao", "não", "nein", "н", "нет", "nie", "h", "hayır",
    ];
    let respuesta = respuesta.trim().to_lowercase();
    let es = |lista: &[&str]| lista.contains(&respuesta.as_str());
    if es(&SI) {
        Some(true)
    } else {
        es(&NO).then_some(false)
    }
}

/// `~/.config/macdots/language`; si no, el idioma del sistema; si no, inglés.
pub fn elegido(home: &Path) -> &'static str {
    let guardado = fs::read_to_string(home.join(".config/macdots/language")).unwrap_or_default();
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
    fs::write(dir.join("language"), format!("{idioma}\n"))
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

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn pone_los_valores_y_guarda_el_espanol() {
        let n = 3;
        let frase = crate::frase!("  faltan {n} de {total}", n, total = 2 + 3);
        assert_eq!(frase.es, "  faltan 3 de 5");
        assert_eq!(frase.to_string(), frase.es);
    }

    #[test]
    fn mide_en_celdas() {
        assert_eq!(ancho("señal"), 5);
        assert_eq!(ancho("完成 ok"), 7);
        assert_eq!(ancho("완료"), 4);
    }

    #[test]
    fn la_consola_no_pide_letras_que_no_tiene() {
        assert_eq!(con_letras_de_consola("não się şu İ"), "nao sie su I");
        assert_eq!(con_letras_de_consola("año für ça"), "año für ça");
    }

    #[test]
    fn entiende_el_si_de_cada_idioma() {
        for si in ["s", "Sí", "OUI", "j", "Д", "tak", "evet\n"] {
            assert_eq!(dice_si(si), Some(true), "{si}");
        }
        assert_eq!(dice_si("Нет"), Some(false));
        assert_eq!(dice_si(""), None);
    }
}
