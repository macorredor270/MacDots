//! Cards for the slash commands the engine answers by itself: bars for usage and context,
//! the rest as markdown.

use serde_json::Value;

use super::status::tok;
use super::text::{limpio, markdown};
use super::ui::{
    AMBER, BASE, CARD, CORAL, DIM, GREY, TENUE, VERDE, WHITE, barra, cortar, falta, nivel,
};

/// `m` is the assistant message carrying `local_command_run`; `texto` its plain answer.
pub fn tarjeta(m: &Value, texto: &str, n: usize) -> Vec<String> {
    let nombre = limpio(m["local_command_run"]["command"].as_str().unwrap_or("?"));
    let dentro = n.saturating_sub(2);
    let cuerpo = if m["usage_report"].is_object() {
        uso(&m["usage_report"], texto, dentro)
    } else if m["context_usage"]["categories"].is_array() {
        contexto(&m["context_usage"], dentro)
    } else {
        vista(texto, dentro)
    };
    let mut out = vec![format!("{CORAL}╭─ \x1b[1m/{nombre}\x1b[22m")];
    out.extend(cuerpo.into_iter().map(|l| format!("{CORAL}│ {WHITE}{l}")));
    out.push(format!("{CORAL}╰─"));
    out
}

/// Seconds since 1970 of a UTC timestamp like `2026-12-22T03:40:00+00:00`.
pub(super) fn epoch(t: &str) -> Option<i64> {
    if !(t.ends_with('Z') || t.ends_with("+00:00")) {
        return None;
    }
    let v: Vec<i64> = t
        .get(..19)?
        .split(['-', 'T', ':'])
        .map(|x| x.parse().ok())
        .collect::<Option<_>>()?;
    let [a, m, d, h, min, s] = v[..] else {
        return None;
    };
    // days from civil date, with the year starting in March
    let a = if m < 3 { a - 1 } else { a };
    let dia = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let dias = a * 365 + a / 4 - a / 100 + a / 400 + dia - 719_468;
    Some(dias * 86400 + h * 3600 + min * 60 + s)
}

/// `name  ━━━───  42%` with the name padded to `col`.
fn fila(nombre: &str, p: i64, col: usize, n: usize, cola: &str) -> String {
    let largo = n.saturating_sub(col + 8 + cola.chars().count()).min(30);
    format!(
        "{GREY}{:<col$} {} {}{p:>3}% {DIM}{cola}",
        cortar(nombre, col),
        barra(p, largo),
        nivel(p)
    )
}

fn uso(datos: &Value, texto: &str, n: usize) -> Vec<String> {
    let mut out = vec![];
    for l in datos["rate_limits"]["limits"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let tipo = l["kind"].as_str().unwrap_or("?");
        let nombre = match tipo {
            "session" => "sesión 5h".to_string(),
            "weekly_all" => "semana".to_string(),
            otro => limpio(&otro.replace('_', " ")),
        };
        let cola = l["resets_at"]
            .as_str()
            .and_then(epoch)
            .map_or_else(String::new, |t| format!("reinicia en {}", falta(t)));
        let p = l["percent"].as_f64().unwrap_or(0.0).round() as i64;
        out.push(fila(&nombre, p, 10, n, &cola));
    }
    // the engine sometimes sends no limits, only the sentences that state them
    let sin_datos = out.is_empty();
    for l in texto.lines().filter(|_| sin_datos) {
        if let Some((nombre, resto)) = l.strip_prefix("Current ").and_then(|l| l.split_once(": "))
            && let Some((p, resto)) = resto.split_once("% used")
            && let Ok(p) = p.parse::<i64>()
        {
            let nombre = match nombre {
                "session" => "sesión 5h",
                "week (all models)" => "semana",
                otro => otro,
            };
            let cola = resto.split_once("resets ").map_or_else(String::new, |r| {
                let cuando = r.1.split(" (").next().unwrap_or("");
                format!("reinicia {cuando}")
            });
            out.push(fila(nombre, p, 10, n, &cola));
        }
    }
    // the advice below the limits only comes as text
    for l in texto.lines().map(str::trim) {
        if l.starts_with("Last ") {
            out.push(String::new());
            out.push(format!("{WHITE}{}", cortar(l, n)));
        } else if let Some(skills) = l.strip_prefix("Top skills: ") {
            for s in skills.split(", ") {
                if let Some((s, p)) = s.rsplit_once(' ') {
                    let p = p.trim_end_matches('%').parse().unwrap_or(0);
                    out.push(fila(s, p, 28.min(n / 2), n, ""));
                }
            }
        } else if let Some((p, consejo)) = l.split_once("%  ")
            && let Ok(p) = p.parse::<i64>()
        {
            let ancho = n.saturating_sub(16);
            out.push(format!(
                "{} {}{p:>3}% {GREY}{}",
                barra(p, 8),
                nivel(p),
                cortar(consejo, ancho)
            ));
        }
    }
    out
}

const TONOS: [&str; 6] = [
    CORAL,
    VERDE,
    "\x1b[38;2;229;192;123m",
    "\x1b[38;2;130;170;220m",
    "\x1b[38;2;190;150;220m",
    "\x1b[38;2;224;108;117m",
];

fn contexto(datos: &Value, n: usize) -> Vec<String> {
    let total = datos["raw_max_tokens"].as_u64().unwrap_or(0).max(1);
    let usados = datos["total_tokens"].as_u64().unwrap_or(0);
    let mut out = vec![format!(
        "{WHITE}{}  {GREY}{} de {}  ({}%)",
        limpio(datos["model"].as_str().unwrap_or("")),
        tok(usados),
        tok(total),
        datos["percentage"].as_u64().unwrap_or(0)
    )];
    let categorias: Vec<(String, u64, &str)> = datos["categories"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| {
            (
                limpio(c["name"].as_str().unwrap_or("?")),
                c["tokens"].as_u64().unwrap_or(0),
                c["kind"].as_str().unwrap_or(""),
            )
        })
        .collect();
    // one stacked bar; every used category gets at least one cell so it can be seen
    let largo = n.min(60);
    let (mut pila, mut puestas) = (String::new(), 0);
    let usadas = categorias.iter().filter(|c| c.2 == "used");
    for (i, (_, t, _)) in usadas.clone().enumerate() {
        let celdas = ((*t as usize * largo).div_ceil(total as usize)).min(largo - puestas);
        pila += &format!("{}{}", TONOS[i % TONOS.len()], "█".repeat(celdas));
        puestas += celdas;
    }
    out.push(format!("{pila}{TENUE}{}", "░".repeat(largo - puestas)));
    let mut i = 0;
    for (nombre, t, tipo) in &categorias {
        let tono = if *tipo == "used" {
            i += 1;
            TONOS[(i - 1) % TONOS.len()]
        } else {
            DIM
        };
        out.push(format!(
            "{tono}■ {GREY}{:<26} {WHITE}{:>6}  {DIM}{:>4.1}%",
            cortar(nombre, 26),
            tok(*t),
            *t as f64 * 100.0 / total as f64
        ));
    }
    for (clave, campo, titulo) in [
        ("memory_files", "path", "memoria"),
        ("skills", "name", "skills"),
        ("agents", "agent_type", "agentes"),
        ("mcp_tools", "name", "mcp"),
    ] {
        let mut lista: Vec<(String, u64)> = datos[clave]
            .as_array()
            .into_iter()
            .flatten()
            .map(|x| {
                (
                    limpio(x[campo].as_str().unwrap_or("?")),
                    x["tokens"].as_u64().unwrap_or(0),
                )
            })
            .collect();
        if lista.is_empty() {
            continue;
        }
        lista.sort_by_key(|x| std::cmp::Reverse(x.1));
        let suma: u64 = lista.iter().map(|x| x.1).sum();
        out.push(String::new());
        out.push(format!(
            "{WHITE}{titulo} {DIM}{} · {}",
            lista.len(),
            tok(suma)
        ));
        let mayor = lista[0].1.max(1);
        for (nombre, t) in lista.iter().take(5) {
            let largo = ((*t * 16).div_ceil(mayor) as usize).min(16);
            out.push(format!(
                "{GREY}{:<30} {CORAL}{:<16} {DIM}{:>5}",
                cortar(nombre, 30),
                "▪".repeat(largo),
                tok(*t)
            ));
        }
    }
    out
}

/// Options as little boxes, wrapped to `n` columns and indented by `sangria`.
fn fichas(opciones: &[&str], n: usize, sangria: usize) -> Vec<String> {
    let (mut out, mut linea, mut ancho) = (vec![], String::new(), sangria);
    for o in opciones {
        let o = cortar(o, n.saturating_sub(sangria + 2));
        let largo = o.chars().count() + 3;
        if ancho + largo > n + 1 && !linea.is_empty() {
            out.push(std::mem::take(&mut linea));
            ancho = sangria;
        }
        linea += &format!("{CARD}{WHITE} {o} {BASE} ");
        ancho += largo;
    }
    out.push(linea);
    let hueco = " ".repeat(sangria);
    out.into_iter().map(|l| format!("{hueco}{l}")).collect()
}

/// The shapes the engine's answers come in: choices, lists, sessions, counts and tables.
fn forma(l: &str, n: usize) -> Option<Vec<String>> {
    let t = l.trim();
    let columnas: Vec<&str> = t.split_whitespace().collect();
    // skill table: name, source, context tokens, 7d tokens, uses, last used
    if let [nombre, _, contexto, _, usos, ultimo @ ..] = columnas.as_slice()
        && usos.ends_with('×')
    {
        let tokens: u64 = contexto.trim_start_matches('~').parse().unwrap_or(0);
        let largo = (tokens.div_ceil(20) as usize).min(14);
        return Some(vec![format!(
            "{GREY}{:<32} {CORAL}{:<14} {DIM}{contexto:>5} {WHITE}{usos:>4}  {DIM}{}",
            cortar(nombre, 32),
            "▪".repeat(largo),
            ultimo.join(" ")
        )]);
    }
    if let Some((_, uso)) = t.split_once("Usage: ") {
        let uso = uso.trim_matches(['`', '.']);
        let (orden, resto) = uso.split_once(' ')?;
        let dentro = resto.strip_prefix(['<', '['])?.split(['>', ']']).next()?;
        let mut out = vec![format!("{DIM}{orden}")];
        out.extend(fichas(&dentro.split('|').collect::<Vec<_>>(), n, 2));
        return Some(out);
    }
    if let Some((clave, valores)) = t.split_once('=')
        && !clave.contains(' ')
        && !valores.contains(' ')
    {
        let col = 26.min(n / 2);
        let opciones: Vec<&str> = valores.split('|').collect();
        let mut out = fichas(&opciones, n, col + 1);
        out[0].replace_range(..col + 1, &format!("{GREY}{:<col$} ", cortar(clave, col)));
        return Some(out);
    }
    if let Some(punto) = t.strip_prefix("- ") {
        let (nombre, detalle) = punto.split_once(": ").unwrap_or((punto, ""));
        let (marca, nombre) = match nombre.strip_suffix(" (current)") {
            Some(x) => (format!("{VERDE}●"), x),
            None => (format!("{DIM}○"), nombre),
        };
        let resto = n.saturating_sub(17);
        return Some(vec![format!(
            "{marca} {WHITE}{:<14} {DIM}{}",
            cortar(nombre, 14),
            cortar(detalle, resto)
        )]);
    }
    for (estado, color) in [("[busy]", AMBER), ("[idle]", VERDE)] {
        if let Some(resto) = t.strip_prefix(estado) {
            let mut partes = resto.split('·').map(str::trim).filter(|p| !p.is_empty());
            let nombre = partes.next().unwrap_or("");
            return Some(vec![
                format!("{color}● {WHITE}{}", cortar(nombre, n.saturating_sub(2))),
                format!(
                    "{DIM}  {}",
                    cortar(&partes.collect::<Vec<_>>().join(" · "), n.saturating_sub(2))
                ),
            ]);
        }
    }
    if let Some(cuentas) = t.strip_prefix("Reloaded: ") {
        let pares: Vec<(i64, &str)> = cuentas
            .split(" · ")
            .filter_map(|c| c.split_once(' '))
            .filter_map(|(k, v)| Some((k.parse().ok()?, v)))
            .collect();
        let mayor = pares.iter().map(|p| p.0).max().unwrap_or(1).max(1);
        return Some(
            pares
                .iter()
                .map(|(k, v)| {
                    let largo = (*k * 20 / mayor).max(1) as usize;
                    format!(
                        "{GREY}{:<20} {CORAL}{:<20} {WHITE}{k:>3}",
                        cortar(v, 20),
                        "▪".repeat(largo)
                    )
                })
                .collect(),
        );
    }
    // `Name: value`, only when the value is short enough to fit in a box
    let (clave, valor) = t.split_once(": ")?;
    if clave.len() > 30 || valor.len() > 24 {
        return None;
    }
    Some(vec![format!("{GREY}{clave}  {CARD}{CORAL} {valor} {BASE}")])
}

fn vista(texto: &str, n: usize) -> Vec<String> {
    let (mut out, mut prosa) = (vec![], String::new());
    for l in texto.lines() {
        match forma(l, n) {
            Some(dibujo) => {
                if !prosa.is_empty() {
                    out.extend(markdown(prosa.trim_end(), n));
                    prosa.clear();
                }
                out.extend(dibujo);
            }
            None => {
                prosa += l;
                prosa.push('\n');
            }
        }
    }
    if !prosa.is_empty() {
        out.extend(markdown(prosa.trim_end(), n));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn draws_usage_context_and_plain_commands() {
        assert_eq!(epoch("1970-01-01T00:00:00+00:00"), Some(0));
        assert_eq!(epoch("2026-12-22T03:40:00Z"), Some(1_797_910_800));
        assert_eq!(epoch("mañana"), None);
        let u = json!({"local_command_run": {"command": "usage"}, "usage_report": {
            "rate_limits": {"limits": [{"kind": "session", "percent": 17}]}}});
        let t = "Last 24h · 3 requests\n  79%  Start fresh\n  Top skills: /web 7%";
        let salida = tarjeta(&u, t, 60).join("\n");
        for s in ["sesión 5h", "17%", "Start fresh", "/web", "7%"] {
            assert!(salida.contains(s), "{s}");
        }
        let c = json!({"local_command_run": {"command": "context"}, "context_usage": {
            "raw_max_tokens": 100, "categories": [{"name": "Messages", "tokens": 500, "kind": "used"}],
            "skills": [{"name": "web", "tokens": 3}]}});
        assert!(tarjeta(&c, "", 10).join("\n").contains("skills"));
        let p = json!({"local_command_run": {"command": "effort"}});
        assert!(tarjeta(&p, "Usage: /effort", 60)[1].contains("Usage"));
        let sin = json!({"local_command_run": {"command": "usage"},
            "usage_report": {"rate_limits": {"limits": null}}});
        let t = "Current session: 83% used · 2h · resets Dec 22, 12:20pm (Europe/Madrid)";
        let salida = tarjeta(&sin, t, 70).join("\n");
        for s in ["sesión 5h", "83%", "reinicia Dec 22, 12:20pm"] {
            assert!(salida.contains(s), "{s}");
        }
        for (linea, pieza) in [
            ("Usage: /effort <low|max>", " max "),
            ("  autoScroll=true|false", " false "),
            ("- default (current)", "●"),
            ("  [busy]  ·  a  ·  /tmp", "● "),
            ("Reloaded: 4 plugins · 8 skills", "▪"),
            ("  unity   userSettings   ~30   -   0×  never", "▪▪"),
            ("Advisor: off", " off "),
        ] {
            assert!(vista(linea, 60).join("\n").contains(pieza), "{linea}");
            vista(linea, 5);
        }
    }
}
