//! Turns model and tool data into terminal lines. Everything from outside goes through `limpio`.

use serde_json::Value;

use super::ui::{CORAL, DIM, GREY, ROJO, VERDE, WHITE, cortar};

const CODIGO: &str = "\x1b[38;2;126;198;200m";

/// Model and tool output is untrusted: no escape sequences or bidi overrides reach the terminal.
pub fn limpio(s: &str) -> String {
    s.replace('\t', "    ")
        .chars()
        .filter(|&c| c == '\n' || !(c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')))
        .collect()
}

/// Hard wrap that prefers to break at spaces and keeps indentation.
pub fn envolver(s: &str, n: usize) -> Vec<String> {
    let n = n.max(8);
    let mut out = vec![];
    for linea in s.split('\n') {
        let mut c: Vec<char> = linea.chars().collect();
        while c.len() > n {
            let corte = c[..n]
                .iter()
                .rposition(|&x| x == ' ')
                .filter(|&i| i > n / 2)
                .map_or(n, |i| i + 1);
            out.push(c.drain(..corte).collect());
        }
        out.push(c.into_iter().collect());
    }
    out
}

/// Aligned columns for a markdown table, wrapping cells that are too wide;
/// None when there is no room even so.
fn tabla(filas: &[&str], n: usize) -> Option<Vec<String>> {
    let celdas: Vec<Vec<String>> = filas
        .iter()
        .map(|f| {
            f.trim()
                .trim_matches('|')
                .split('|')
                .map(|c| c.trim().replace("**", "").replace('`', ""))
                .collect::<Vec<_>>()
        })
        .filter(|f| {
            !f.iter()
                .all(|c| !c.is_empty() && c.chars().all(|x| matches!(x, '-' | ':')))
        })
        .collect();
    let columnas = celdas.iter().map(Vec::len).max()?;
    let mut anchos: Vec<usize> = (0..columnas)
        .map(|i| {
            celdas
                .iter()
                .filter_map(|f| f.get(i))
                .map(|c| c.chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    // narrow the widest column until the row fits
    let mut partida = false;
    while anchos.iter().sum::<usize>() + 3 * columnas > n {
        let a = anchos.iter_mut().max()?;
        if *a <= 6 {
            return None;
        }
        *a -= 1;
        partida = true;
    }
    let mut out = vec![];
    for (i, f) in celdas.iter().enumerate() {
        let estilo = if i == 0 {
            format!("\x1b[1m{WHITE}")
        } else {
            format!("\x1b[22m{GREY}")
        };
        let trozos: Vec<Vec<String>> = anchos
            .iter()
            .enumerate()
            .map(|(j, &a)| envolver(f.get(j).map_or("", String::as_str), a))
            .collect();
        // wrapped rows need a rule to tell them apart
        if partida && i > 0 {
            let raya: Vec<String> = anchos.iter().map(|&a| "─".repeat(a)).collect();
            out.push(format!("{DIM}{}", raya.join("─┼─")));
        }
        for k in 0..trozos.iter().map(Vec::len).max().unwrap_or(1) {
            let cuerpo: Vec<String> = anchos
                .iter()
                .zip(&trozos)
                .map(|(&a, t)| format!("{:<a$}", t.get(k).map_or("", String::as_str)))
                .collect();
            out.push(format!("{estilo}{}\x1b[22m", cuerpo.join(" │ ")));
        }
    }
    Some(out)
}

/// Assistant markdown: code fences, headings, bullets and tables.
pub fn markdown(texto: &str, n: usize) -> Vec<String> {
    let lineas: Vec<&str> = texto.split('\n').collect();
    let mut out = vec![];
    let (mut i, mut codigo) = (0, false);
    while i < lineas.len() {
        let l = lineas[i];
        if l.trim_start().starts_with("```") {
            codigo = !codigo;
        } else if codigo {
            out.extend(envolver(l, n).into_iter().map(|x| format!("{CODIGO}{x}")));
        } else if l.trim_start().starts_with('|') {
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
        } else if l.starts_with('#') {
            let t = l
                .trim_start_matches('#')
                .trim()
                .replace("**", "")
                .replace('`', "");
            out.extend(
                envolver(&t, n)
                    .into_iter()
                    .map(|x| format!("\x1b[1m{CORAL}{x}\x1b[22m")),
            );
        } else {
            let sangria = l.len() - l.trim_start().len();
            let t = match l
                .trim_start()
                .strip_prefix("- ")
                .or_else(|| l.trim_start().strip_prefix("* "))
            {
                Some(resto) => format!("{}• {resto}", " ".repeat(sangria)),
                None => l.to_string(),
            };
            out.extend(
                envolver(&t.replace("**", "").replace('`', ""), n)
                    .into_iter()
                    .map(|x| format!("{WHITE}{x}")),
            );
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

    #[test]
    fn aligns_tables() {
        let t = tabla(&["| a | bb |", "|---|---|", "| ccc | d |"], 40).unwrap();
        assert_eq!(t.len(), 2);
        assert!(t[1].contains("ccc │ d "));
        let ancha = tabla(&["| a | b |", "| uno dos tres | cuatro cinco |"], 20).unwrap();
        assert!(ancha.len() > 3);
        assert!(tabla(&["| muy largo muy largo |"], 8).is_none());
    }
}
