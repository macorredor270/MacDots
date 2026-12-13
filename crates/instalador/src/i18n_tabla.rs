//! Guarda de i18n/ui.jsonl: toda frase de la interfaz tiene sus 12 idiomas.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

const IDIOMAS: [&str; 12] = [
    "es", "en", "pt", "fr", "de", "it", "ru", "pl", "tr", "zh", "ja", "ko",
];

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fuentes(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            fuentes(&p, out);
        } else if p.extension().is_some_and(|x| x == "ts" || x == "tsx")
            && !p.ends_with("src/i18n.ts")
        {
            out.push(p);
        }
    }
}

/// Primer argumento de cada `tx(` del código. Tiene que ser un texto literal.
fn claves_de(codigo: &str, origen: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (i, _) in codigo.match_indices("tx(") {
        if codigo[..i]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.')
        {
            continue;
        }
        let resto = codigo[i + 3..].trim_start();
        assert!(
            resto.starts_with('"'),
            "{origen}: tx() sin texto literal: {}",
            &resto[..resto.len().min(40)]
        );
        let literal = serde_json::Deserializer::from_str(resto)
            .into_iter::<String>()
            .next()
            .and_then(Result::ok)
            .unwrap_or_else(|| panic!("{origen}: clave ilegible"));
        out.push(literal);
    }
    out
}

fn huecos(texto: &str) -> BTreeSet<&str> {
    texto
        .match_indices('{')
        .filter_map(|(i, _)| texto.get(i..i + 3).filter(|s| s.ends_with('}')))
        .collect()
}

fn tabla() -> HashMap<String, Vec<String>> {
    let datos = fs::read_to_string(raiz().join("i18n/ui.jsonl")).unwrap();
    let mut filas = HashMap::new();
    for linea in datos.lines() {
        let fila: Vec<String> =
            serde_json::from_str(linea).unwrap_or_else(|e| panic!("{e}: {linea}"));
        assert_eq!(fila.len(), IDIOMAS.len(), "columnas en {linea}");
        assert!(
            filas.insert(fila[0].clone(), fila).is_none(),
            "clave repetida: {linea}"
        );
    }
    filas
}

fn usadas() -> BTreeSet<String> {
    let mut archivos = vec![raiz().join("app.tsx")];
    fuentes(&raiz().join("src"), &mut archivos);
    archivos
        .iter()
        .flat_map(|p| claves_de(&fs::read_to_string(p).unwrap(), &p.display().to_string()))
        .collect()
}

#[test]
fn cada_texto_de_la_interfaz_esta_en_los_doce_idiomas() {
    let tabla = tabla();
    let usadas = usadas();
    assert!(
        usadas.len() > 400,
        "solo se encontraron {} claves",
        usadas.len()
    );
    let faltan: Vec<_> = usadas.iter().filter(|k| !tabla.contains_key(*k)).collect();
    assert!(faltan.is_empty(), "sin traducir: {faltan:#?}");
    let sobran: Vec<_> = tabla.keys().filter(|k| !usadas.contains(*k)).collect();
    assert!(sobran.is_empty(), "ya no se usan: {sobran:#?}");
}

#[test]
fn las_traducciones_conservan_los_huecos_y_no_estan_vacias() {
    for (clave, fila) in tabla() {
        let esperado = huecos(&clave);
        for (idioma, texto) in IDIOMAS.iter().zip(&fila).skip(1) {
            assert!(!texto.trim().is_empty(), "{idioma} vacío: {clave}");
            assert_eq!(huecos(texto), esperado, "{idioma}: {clave} → {texto}");
        }
    }
}

#[test]
fn la_cabecera_del_calendario_tiene_siete_dias() {
    let tabla = tabla();
    for (idioma, texto) in IDIOMAS.iter().zip(&tabla["L M X J V S D"]).skip(1) {
        assert_eq!(texto.split(' ').count(), 7, "{idioma}: {texto}");
    }
}
