//! Turns model and tool data into terminal lines. Everything from outside goes through `limpio`.

use serde_json::Value;

use super::ui::{ACENTO, DIM, GREY, ROJO, VERDE, WHITE, cortar};

const CODIGO: &str = "\x1b[38;2;200;200;206m";

/// Model and tool output is untrusted: no escape sequences or bidi overrides reach the terminal.
pub fn limpio(s: &str) -> String {
    s.replace('\t', "    ")
        .chars()
        .filter(|&c| c == '\n' || !(c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')))
        .collect()
}

/// Cells a character takes on screen.
// shortcut: the wide blocks people write in, not the whole Unicode table; unicode-width if one is missing
fn celdas(c: char) -> usize {
    match c {
        '\u{300}'..='\u{36f}' | '\u{200b}'..='\u{200f}' | '\u{fe00}'..='\u{fe0f}' => 0,
        '\u{1100}'..='\u{115f}'
        | '\u{2e80}'..='\u{303e}'
        | '\u{3041}'..='\u{a4cf}'
        | '\u{ac00}'..='\u{d7a3}'
        | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{fe6f}'
        | '\u{ff00}'..='\u{ff60}'
        | '\u{ffe0}'..='\u{ffe6}'
        | '\u{1f300}'..='\u{1f64f}'
        | '\u{1f680}'..='\u{1f6ff}'
        | '\u{1f900}'..='\u{1f9ff}'
        | '\u{20000}'..='\u{3fffd}' => 2,
        _ => 1,
    }
}

pub fn ancho(s: &str) -> usize {
    s.chars().map(celdas).sum()
}

/// How many of these characters fit in `n` cells.
pub fn caben(c: impl Iterator<Item = char>, n: usize) -> usize {
    let mut usado = 0;
    c.take_while(|&c| {
        usado += celdas(c);
        usado <= n
    })
    .count()
}

/// Hard wrap that prefers to break at spaces and keeps indentation.
pub fn envolver(s: &str, n: usize) -> Vec<String> {
    let n = n.max(8);
    let mut out = vec![];
    for linea in s.split('\n') {
        let mut c: Vec<char> = linea.chars().collect();
        loop {
            let m = caben(c.iter().copied(), n);
            if m == c.len() {
                break;
            }
            let corte = c[..m]
                .iter()
                .rposition(|&x| x == ' ')
                .filter(|&i| i > m / 2)
                .map_or(m, |i| i + 1);
            out.push(c.drain(..corte).collect());
        }
        out.push(c.into_iter().collect());
    }
    out
}

const NEGRITA: u16 = 1;
const CURSIVA: u16 = 2;
const LITERAL: u16 = 4;
const TACHADO: u16 = 8;
const ENLACE: u16 = 16;
const APAGADO: u16 = 32;
const PALABRA: u16 = 64;
const CADENA: u16 = 128;
const NUMERO: u16 = 256;
/// Bold, italic, underline and strike off; the background is left alone.
const FIN: &str = "\x1b[22;23;24;29m";

/// A character and its style.
type Letra = (char, u16);

/// Where the run of exactly `marca` that closes the one opened before `desde` starts.
fn cierre(c: &[char], desde: usize, marca: &[char]) -> Option<usize> {
    let (m, n) = (marca[0], marca.len());
    let codigo = m == '`';
    let mut i = desde;
    while i + n <= c.len() {
        if c[i] != m {
            // a marker inside inline code closes nothing
            if !codigo && c[i] == '`' {
                i = cierre(c, i + 1, &['`']).map_or(i + 1, |f| f + 1);
                continue;
            }
            i += 1;
            continue;
        }
        let largo = c[i..].iter().take_while(|&&x| x == m).count();
        let pegado = codigo || (i > desde && !c[i - 1].is_whitespace());
        // snake_case is not emphasis
        let suelto = m != '_' || !c.get(i + largo).is_some_and(|x| x.is_alphanumeric());
        if largo == n && pegado && suelto {
            return Some(i);
        }
        i += largo;
    }
    None
}

/// `[label](url)` starting at `i`: (label, url, where it ends).
fn enlace(c: &[char], i: usize) -> Option<(&[char], &[char], usize)> {
    let medio = i + c[i..].iter().position(|&x| x == ']')?;
    if c.get(medio + 1) != Some(&'(') {
        return None;
    }
    let fin = medio + c[medio..].iter().position(|&x| x == ')')?;
    Some((&c[i + 1..medio], &c[medio + 2..fin], fin + 1))
}

/// Resolves inline markdown into styled characters.
fn en_linea(c: &[char], estilo: u16, out: &mut Vec<Letra>) {
    let mut i = 0;
    while i < c.len() {
        let x = c[i];
        if x == '\\' && c.get(i + 1).is_some_and(|y| y.is_ascii_punctuation()) {
            out.push((c[i + 1], estilo));
            i += 2;
            continue;
        }
        if x == '['
            && let Some((texto, url, fin)) = enlace(c, i)
        {
            en_linea(texto, estilo | ENLACE, out);
            // the address stays visible: a label can say anything
            if texto != url {
                out.push((' ', estilo));
                out.push(('(', estilo | APAGADO));
                out.extend(url.iter().map(|&u| (u, estilo | APAGADO)));
                out.push((')', estilo | APAGADO));
            }
            i = fin;
            continue;
        }
        if matches!(x, '`' | '*' | '_' | '~') {
            let n = c[i..].iter().take_while(|&&y| y == x).count();
            let abre = x == '`'
                || (c.get(i + n).is_some_and(|y| !y.is_whitespace())
                    && (x != '_' || i == 0 || !c[i - 1].is_alphanumeric())
                    && (x != '~' || n == 2)
                    && n <= 3);
            if abre && let Some(f) = cierre(c, i + n, &c[i..i + n]) {
                let dentro = &c[i + n..f];
                match (x, n) {
                    ('`', _) => out.extend(dentro.iter().map(|&y| (y, estilo | LITERAL))),
                    ('~', _) => en_linea(dentro, estilo | TACHADO, out),
                    (_, 1) => en_linea(dentro, estilo | CURSIVA, out),
                    (_, 2) => en_linea(dentro, estilo | NEGRITA, out),
                    _ => en_linea(dentro, estilo | NEGRITA | CURSIVA, out),
                }
                i = f + n;
                continue;
            }
            out.extend(std::iter::repeat_n((x, estilo), n));
            i += n;
            continue;
        }
        out.push((x, estilo));
        i += 1;
    }
}

fn letras(s: &str, estilo: u16) -> Vec<Letra> {
    let c: Vec<char> = s.chars().collect();
    let mut out = vec![];
    en_linea(&c, estilo, &mut out);
    out
}

fn columnas_de(v: &[Letra]) -> usize {
    v.iter().map(|x| celdas(x.0)).sum()
}

/// `envolver` for styled text.
fn partir(mut v: &[Letra], n: usize) -> Vec<&[Letra]> {
    let n = n.max(8);
    let mut out = vec![];
    loop {
        let m = caben(v.iter().map(|x| x.0), n);
        if m == v.len() {
            break;
        }
        let corte = v[..m]
            .iter()
            .rposition(|x| x.0 == ' ')
            .filter(|&i| i > m / 2)
            .map_or(m, |i| i + 1);
        out.push(&v[..corte]);
        v = &v[corte..];
    }
    out.push(v);
    out
}

/// The escape codes for a run of styled characters over the colour `base`.
fn pintar(v: &[Letra], base: &str) -> String {
    let mut out = String::from(base);
    let mut actual = 0;
    for &(c, e) in v {
        if e != actual {
            out += FIN;
            out += if e & LITERAL != 0 {
                CODIGO
            } else if e & PALABRA != 0 {
                ACENTO
            } else if e & CADENA != 0 {
                VERDE
            } else if e & NUMERO != 0 {
                WHITE
            } else if e & APAGADO != 0 {
                DIM
            } else {
                base
            };
            for (bit, codigo) in [
                (NEGRITA, "\x1b[1m"),
                (CURSIVA, "\x1b[3m"),
                (ENLACE, "\x1b[4m"),
                (TACHADO, "\x1b[9m"),
            ] {
                if e & bit != 0 {
                    out += codigo;
                }
            }
            actual = e;
        }
        out.push(c);
    }
    if actual != 0 {
        out += FIN;
    }
    out
}

const PALABRAS: &str = "as async await break case catch class const continue def del do elif else \
enum esac except export extends false fi finally fn for from func function if impl import in \
interface is let local loop match mod mut new nil none not null of or and pass pub return self \
static struct super switch then this throw trait true try type typeof use var void where while \
with yield None True False Self Some Ok Err SELECT FROM WHERE INSERT UPDATE DELETE JOIN";

/// The comment mark of a language, or None when it is not one to colour.
fn comentario(lenguaje: &str) -> Option<&'static str> {
    Some(match lenguaje.to_lowercase().as_str() {
        "sh" | "bash" | "zsh" | "shell" | "fish" | "py" | "python" | "toml" | "yaml" | "yml"
        | "rb" | "ruby" | "dockerfile" | "conf" | "ini" | "make" => "#",
        "rust" | "rs" | "js" | "javascript" | "ts" | "typescript" | "jsx" | "tsx" | "c" | "h"
        | "cpp" | "c++" | "java" | "go" | "css" | "scss" | "kotlin" | "swift" | "cs" | "qml"
        | "json" | "jsonc" | "php" => "//",
        "sql" | "lua" | "hs" | "haskell" => "--",
        _ => return None,
    })
}

/// Keywords, strings, numbers and line comments of one line of code.
// shortcut: line by line, so block comments and multiline strings stay plain
fn resaltar(linea: &str, marca: &str) -> Vec<Letra> {
    let c: Vec<char> = linea.chars().collect();
    let marca: Vec<char> = marca.chars().collect();
    let mut out = Vec::with_capacity(c.len());
    let mut i = 0;
    while i < c.len() {
        let x = c[i];
        // `#` inside `$#` or `a#b` opens no comment
        if c[i..].starts_with(&marca) && (marca != ['#'] || i == 0 || c[i - 1].is_whitespace()) {
            out.extend(c[i..].iter().map(|&y| (y, APAGADO)));
            break;
        }
        let mut fin = i + 1;
        let mut estilo = 0;
        if matches!(x, '"' | '\'' | '`') {
            let mut j = i + 1;
            while j < c.len() && c[j] != x {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            // without its pair it is an apostrophe or a lifetime
            let largo = x == '\'' && marca == ['/', '/'] && j.saturating_sub(i) > 3;
            if j < c.len() && !largo {
                (fin, estilo) = (j + 1, CADENA);
            }
        } else if x.is_alphanumeric() || x == '_' {
            while fin < c.len() && (c[fin].is_alphanumeric() || c[fin] == '_') {
                fin += 1;
            }
            let palabra: String = c[i..fin].iter().collect();
            if x.is_ascii_digit() {
                estilo = NUMERO;
            } else if PALABRAS.split(' ').any(|p| p == palabra) {
                estilo = PALABRA;
            }
        }
        out.extend(c[i..fin].iter().map(|&y| (y, estilo)));
        i = fin;
    }
    out
}

/// Aligned columns for a markdown table, wrapping cells that are too wide;
/// None when there is no room even so.
fn tabla(filas: &[&str], n: usize) -> Option<Vec<String>> {
    let celdas: Vec<Vec<Vec<Letra>>> = filas
        .iter()
        .map(|f| {
            f.trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect::<Vec<_>>()
        })
        .filter(|f| {
            !f.iter()
                .all(|c| !c.is_empty() && c.chars().all(|x| matches!(x, '-' | ':')))
        })
        .enumerate()
        .map(|(i, f)| {
            let estilo = if i == 0 { NEGRITA } else { 0 };
            f.into_iter().map(|c| letras(c, estilo)).collect()
        })
        .collect();
    let columnas = celdas.iter().map(Vec::len).max()?;
    let mut anchos: Vec<usize> = (0..columnas)
        .map(|i| {
            celdas
                .iter()
                .filter_map(|f| f.get(i))
                .map(|c| columnas_de(c))
                .max()
                .unwrap_or(0)
        })
        .collect();
    // narrow the widest column until the row fits
    let mut partida = false;
    while anchos.iter().sum::<usize>() + 3 * columnas > n {
        let a = anchos.iter_mut().max()?;
        if *a <= 8 {
            return None;
        }
        *a -= 1;
        partida = true;
    }
    let raya: Vec<String> = anchos.iter().map(|&a| "─".repeat(a)).collect();
    let raya = format!("{DIM}{}", raya.join("─┼─"));
    let mut out = vec![];
    for (i, f) in celdas.iter().enumerate() {
        let color = if i == 0 { WHITE } else { GREY };
        let trozos: Vec<Vec<&[Letra]>> = anchos
            .iter()
            .enumerate()
            .map(|(j, &a)| partir(f.get(j).map_or(&[][..], Vec::as_slice), a))
            .collect();
        // under the header, and between rows once they wrap
        if i == 1 || (partida && i > 1) {
            out.push(raya.clone());
        }
        for k in 0..trozos.iter().map(Vec::len).max().unwrap_or(1) {
            let cuerpo: Vec<String> = anchos
                .iter()
                .zip(&trozos)
                .map(|(&a, t)| {
                    let v = t.get(k).copied().unwrap_or(&[]);
                    let hueco = " ".repeat(a.saturating_sub(columnas_de(v)));
                    format!("{}{hueco}", pintar(v, color))
                })
                .collect();
            out.push(cuerpo.join(&format!("{DIM} │ ")));
        }
    }
    Some(out)
}

/// The marker of a list item and what follows it.
fn punto(t: &str) -> Option<(String, &str)> {
    if let Some(r) = ["- ", "* ", "+ "].iter().find_map(|m| t.strip_prefix(m)) {
        return Some(if let Some(r) = r.strip_prefix("[ ] ") {
            ("☐ ".into(), r)
        } else if let Some(r) = r.strip_prefix("[x] ").or_else(|| r.strip_prefix("[X] ")) {
            ("☑ ".into(), r)
        } else {
            ("• ".into(), r)
        });
    }
    let cifras = t.chars().take_while(char::is_ascii_digit).count();
    let resto = t[cifras..]
        .strip_prefix(". ")
        .or_else(|| t[cifras..].strip_prefix(") "))?;
    (1..=9)
        .contains(&cifras)
        .then(|| (format!("{}. ", &t[..cifras]), resto))
}

/// Assistant markdown drawn for the terminal.
pub fn markdown(texto: &str, n: usize) -> Vec<String> {
    let lineas: Vec<&str> = texto.split('\n').collect();
    let mut out = vec![];
    // the fence that opened the code block we are in
    let (mut i, mut valla) = (0, None::<&str>);
    let mut lenguaje = "";
    while i < lineas.len() {
        let l = lineas[i];
        let t = l.trim_start();
        if let Some(v) = valla {
            if t.starts_with(v) && t.trim_end().chars().all(|c| v.starts_with(c)) {
                valla = None;
            } else {
                // no side bar, so selecting with the mouse copies clean code
                let ancho = n.saturating_sub(2);
                if let Some(marca) = comentario(lenguaje) {
                    let v = resaltar(l, marca);
                    out.extend(
                        partir(&v, ancho)
                            .into_iter()
                            .map(|x| format!("  {}", pintar(x, WHITE))),
                    );
                } else {
                    out.extend(envolver(l, ancho).into_iter().map(|x| {
                        let color = match x.chars().next() {
                            Some('+') if lenguaje == "diff" => VERDE,
                            Some('-') if lenguaje == "diff" => ROJO,
                            _ => CODIGO,
                        };
                        format!("  {color}{x}")
                    }));
                }
            }
        } else if t.starts_with("```") || t.starts_with("~~~") {
            let marca = t.chars().next().unwrap_or('`');
            let largo = t.chars().take_while(|&c| c == marca).count();
            valla = Some(&t[..largo]);
            lenguaje = t[largo..].trim();
            if !lenguaje.is_empty() {
                out.push(format!("{DIM}  {}", cortar(lenguaje, n.saturating_sub(2))));
            }
        } else if t.starts_with('|') {
            let fin = i + lineas[i..]
                .iter()
                .take_while(|x| x.trim_start().starts_with('|'))
                .count();
            match tabla(&lineas[i..fin], n) {
                Some(t) => out.extend(t),
                None => out.extend(
                    lineas[i..fin]
                        .iter()
                        .flat_map(|x| envolver(x, n))
                        .map(|x| format!("{WHITE}{x}")),
                ),
            }
            i = fin;
            continue;
        } else if t.starts_with('#') && t.trim_start_matches('#').starts_with(' ') {
            let nivel = t.chars().take_while(|&c| c == '#').count();
            let subrayado = if nivel == 1 { ENLACE } else { 0 };
            let v = letras(t[nivel..].trim(), NEGRITA | subrayado);
            out.extend(partir(&v, n).into_iter().map(|x| pintar(x, ACENTO)));
        } else if t.len() >= 3
            && ['-', '*', '_']
                .iter()
                .any(|&m| t.trim_end().chars().all(|c| c == m))
        {
            out.push(format!("{DIM}{}", "─".repeat(n)));
        } else if t.starts_with('>') {
            let cita = t.trim_start_matches(['>', ' ']);
            let hondo = t[..t.len() - cita.len()].matches('>').count();
            let barras = "▎".repeat(hondo);
            let ancho = barras.chars().count() + 1;
            let v = letras(cita, CURSIVA);
            out.extend(
                partir(&v, n.saturating_sub(ancho))
                    .into_iter()
                    .map(|x| format!("{DIM}{barras} {}", pintar(x, GREY))),
            );
        } else {
            let sangria = l.len() - t.len();
            let (marca, resto) = punto(t).unwrap_or((String::new(), t));
            let margen = sangria + marca.chars().count();
            let v = letras(resto, 0);
            for (k, x) in partir(&v, n.saturating_sub(margen)).into_iter().enumerate() {
                // wrapped lines of an item line up with its text
                let inicio = if k == 0 {
                    format!("{}{ACENTO}{marca}", " ".repeat(sangria))
                } else {
                    " ".repeat(margen)
                };
                out.push(format!("{inicio}{}", pintar(x, WHITE)));
            }
        }
        i += 1;
    }
    out
}

/// What the user is asked to approve, complete: nothing is hidden, only scrolled.
pub fn detalle(herramienta: &str, entrada: &Value) -> String {
    let campo = |k: &str| entrada[k].as_str();
    let marcar = |signo: char, t: &str| {
        t.split('\n')
            .map(|l| format!("{signo} {l}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let t = match herramienta {
        "Bash" => campo("command").map(String::from),
        "ExitPlanMode" => campo("plan").map(String::from),
        "Write" => campo("file_path")
            .zip(campo("content"))
            .map(|(f, c)| format!("{f}\n{}", marcar('+', c))),
        "Edit" if campo("patch").is_some() => campo("patch").map(String::from),
        "Edit" => campo("file_path")
            .zip(campo("old_string"))
            .zip(campo("new_string"))
            .map(|((f, a), b)| {
                let todas = if entrada["replace_all"] == true {
                    "  (todas las apariciones)"
                } else {
                    ""
                };
                format!("{f}{todas}\n{}\n{}", marcar('-', a), marcar('+', b))
            }),
        _ => None,
    };
    limpio(&t.unwrap_or_else(|| serde_json::to_string_pretty(entrada).unwrap_or_default()))
}

/// The approval text wrapped, with diff colours that survive the wrap.
pub fn colorear(herramienta: &str, texto: &str, n: usize) -> Vec<String> {
    let diff = matches!(herramienta, "Edit" | "Write");
    texto
        .split('\n')
        .flat_map(|l| {
            let color = match l.chars().next() {
                Some('+') if diff => VERDE,
                Some('-') if diff => ROJO,
                _ => WHITE,
            };
            envolver(l, n)
                .into_iter()
                .map(move |x| format!("{color}{x}"))
        })
        .collect()
}

pub fn resumen(herramienta: &str, entrada: &Value) -> String {
    let v = [
        "command",
        "file_path",
        "pattern",
        "url",
        "query",
        "description",
        "skill",
    ]
    .iter()
    .find_map(|k| entrada[*k].as_str())
    .unwrap_or("");
    limpio(&format!(
        "{herramienta}  {}",
        v.lines().next().unwrap_or("")
    ))
}

/// Tool output lines under its title.
pub fn salida(s: &str, ok: bool, abierto: bool, n: usize) -> Vec<String> {
    let todas: Vec<&str> = s.lines().collect();
    let ver = if abierto {
        200
    } else if ok {
        0
    } else {
        3
    };
    let mut out: Vec<String> = todas
        .iter()
        .take(ver)
        .map(|l| format!("    {DIM}{}", cortar(l, n)))
        .collect();
    if ver > 0 && todas.len() > ver {
        out.push(format!("    {DIM}… {} líneas más", todas.len() - ver));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_letters_take_two_cells() {
        assert_eq!(ancho("搜索ab"), 6);
        assert_eq!(caben("搜索ab".chars(), 3), 1);
        for l in envolver(&"搜索".repeat(20), 11) {
            assert!(ancho(&l) <= 11);
        }
        assert_eq!(super::super::ui::encajar("搜索搜索", 6), "搜索… ");
        assert_eq!(super::super::ui::encajar("ab", 4), "ab  ");
    }

    #[test]
    fn strips_terminal_escapes_and_bidi() {
        assert_eq!(limpio("a\x1b[2Jb\u{202e}c\rd"), "a[2Jbcd");
    }

    #[test]
    fn approval_text_keeps_everything() {
        let cmd = "true\nrm -rf x";
        assert_eq!(detalle("Bash", &serde_json::json!({ "command": cmd })), cmd);
        let edit = serde_json::json!({"file_path": "f", "old_string": "a\nb", "new_string": "c"});
        assert_eq!(detalle("Edit", &edit), "f\n- a\n- b\n+ c");
        assert_eq!(envolver("abcdefghij", 8).concat(), "abcdefghij");
    }

    /// What is seen on screen, without the escape codes.
    fn visto(lineas: &[String]) -> Vec<String> {
        lineas
            .iter()
            .map(|l| {
                let mut escape = false;
                l.chars()
                    .filter(|&c| {
                        let fuera = !escape && c != '\x1b';
                        escape = c == '\x1b' || (escape && c != 'm');
                        fuera
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn highlights_code_by_language() {
        let l = markdown(
            "```rust\nlet a = \"x\"; // 1\nfn f<'a>(s: &'a str)\n```",
            60,
        );
        for pieza in [
            format!("{ACENTO}let"),
            format!("{VERDE}\"x\""),
            format!("{DIM}// 1"),
        ] {
            assert!(l[1].contains(&pieza), "{pieza:?}");
        }
        assert!(!l[2].contains(VERDE));
        assert_eq!(visto(&l)[1], "  let a = \"x\"; // 1");
    }

    #[test]
    fn aligns_tables() {
        let t = tabla(&["| a | **bb** |", "|---|---|", "| `ccc` | d |"], 40).unwrap();
        assert_eq!(visto(&t), ["a   │ bb", "────┼───", "ccc │ d "]);
        let ancha = tabla(&["| a | b |", "| uno dos tres | cuatro cinco |"], 22).unwrap();
        assert!(ancha.len() > 3);
        assert!(tabla(&["| muy largo muy largo |"], 8).is_none());
    }

    #[test]
    fn renders_markdown() {
        let md = "## Uno\n**a** *b* `c_d` ~~e~~ [f](http://g)\nsnake_case_x y 2 * 3 * 4 ctrl+_ \\*h\\*\n\
                  - [x] hecho\n12. doce\n> cita\n> > honda\n---\n```sh\nls **no**\n```";
        let pintado = markdown(md, 60);
        let linea = "─".repeat(60);
        assert_eq!(
            visto(&pintado),
            [
                "Uno",
                "a b c_d e f (http://g)",
                "snake_case_x y 2 * 3 * 4 ctrl+_ *h*",
                "☑ hecho",
                "12. doce",
                "▎ cita",
                "▎▎ honda",
                linea.as_str(),
                "  sh",
                "  ls **no**",
            ]
        );
        for codigo in ["\x1b[1ma", "\x1b[3mb", "\x1b[9me", "\x1b[4mf"] {
            assert!(pintado[1].contains(codigo), "{codigo:?}");
        }
        assert_eq!(
            visto(&markdown("- uno dos tres cuatro", 14)),
            ["• uno dos ", "  tres cuatro"]
        );
    }
}
