//! Native terminal screen shared by the start screen and the session picker.
//! Draws on stderr so `$(claude-sessions --pick)` can still capture stdout.

use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::cursor;
use crossterm::event::{
    DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEventKind, KeyModifiers,
    MouseButton, MouseEventKind,
};
use crossterm::execute;
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};

use super::logos::Logos;
use super::sessions::{self, Linea, Sesion};
use super::text::{ancho, caben};

// The palette of the shell (`quickshell/theme/Colors.qml`): greys, and a colour only to warn.
pub const GREY: &str = "\x1b[38;2;161;161;166m";
pub const DIM: &str = "\x1b[38;2;125;125;130m";
pub const WHITE: &str = "\x1b[38;2;237;237;237m";
/// One unit away from WHITE, so a theme can repaint one without the other.
pub const ACENTO: &str = "\x1b[38;2;237;237;236m";
pub const AMBER: &str = "\x1b[38;2;245;166;35m";
pub const VERDE: &str = "\x1b[38;2;70;167;88m";
pub const ROJO: &str = "\x1b[38;2;255;97;102m";
pub const BASE: &str = "\x1b[48;2;14;14;15m";
pub const CARD: &str = "\x1b[48;2;33;33;34m";
pub const OFF: &str = "\x1b[0m";

pub const TENUE: &str = "\x1b[38;2;52;52;56m";
/// Border of what has the focus; TENUE is the one of the rest.
pub const LINEA: &str = "\x1b[38;2;92;92;96m";

fn ahora() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Plan windows from the usage cache: (label, percent used, reset timestamp).
pub fn uso() -> Vec<(String, i64, i64)> {
    let cache: serde_json::Value =
        std::fs::read_to_string(sessions::base().join("state/usage-cache.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
    [("5h", "five_hour"), ("7d", "seven_day")]
        .into_iter()
        .filter_map(|(label, key)| {
            let w = cache["rate_limits"].get(key).filter(|w| w.is_object())?;
            let reset = w["resets_at"].as_f64().unwrap_or(0.0) as i64;
            let p = if reset > ahora() {
                w["used_percentage"].as_f64().unwrap_or(0.0) as i64
            } else {
                0
            };
            Some((label.to_string(), p, reset))
        })
        .collect()
}

/// When the plan limit comes back, if a window is used up or a request was just rejected.
pub fn agotado(uso: &[(String, i64, i64)], rechazado: i64) -> Option<i64> {
    uso.iter()
        .filter(|u| u.1 >= 100)
        .map(|u| u.2)
        .chain([rechazado])
        .filter(|&fin| fin > ahora())
        .max()
}

/// Time left until `ts`.
pub fn falta(ts: i64) -> String {
    let s = (ts - ahora()).max(0);
    let (d, h, m) = (s / 86400, s % 86400 / 3600, s % 3600 / 60);
    if d > 0 {
        format!("{d}d {h}h")
    } else if h > 0 {
        format!("{h}h {m:02}m")
    } else {
        format!("{m}m")
    }
}

pub fn nivel(p: i64) -> &'static str {
    // the limits the bar has for the processor
    if p < 80 {
        GREY
    } else if p < 95 {
        AMBER
    } else {
        ROJO
    }
}

pub fn barra(p: i64, n: usize) -> String {
    let llenas = ((p.max(0) as usize) * n).div_ceil(100).min(n);
    format!(
        "{}{}{TENUE}{}",
        nivel(p),
        "━".repeat(llenas),
        "─".repeat(n - llenas)
    )
}

/// Alternate screen + raw mode; restored on drop, also on panic.
pub struct Pantalla;

impl Pantalla {
    pub fn abrir(titulo: &str) -> Result<Self, String> {
        terminal::enable_raw_mode().map_err(|e| e.to_string())?;
        let p = Pantalla;
        let mut e = io::stderr();
        let _ = write!(e, "\x1b]2;{titulo}\x07");
        execute!(e, EnterAlternateScreen, EnableBracketedPaste, cursor::Hide)
            .map_err(|e| e.to_string())?;
        Ok(p)
    }
}

impl Drop for Pantalla {
    fn drop(&mut self) {
        let mut e = io::stderr();
        let _ = execute!(e, cursor::Show, DisableBracketedPaste, LeaveAlternateScreen);
        let _ = write!(e, "{OFF}");
        let _ = terminal::disable_raw_mode();
    }
}

/// One frame in a single write, wrapped in synchronized output so it does not flicker.
pub fn emitir(frame: &str) {
    let mut e = io::stderr().lock();
    let frame = super::prefs::tenir(frame, super::prefs::tema());
    let _ = write!(e, "\x1b[?2026h{frame}\x1b[?2026l");
    let _ = e.flush();
}

/// Click and wheel only (1000 + SGR); crossterm's capture also asks for every mouse move.
pub struct Raton;

impl Raton {
    pub fn activar() -> Self {
        eprint!("\x1b[?1000h\x1b[?1006h");
        Raton
    }
}

impl Raton {
    /// Also reports movement, for previews under the pointer.
    pub fn seguir(&self) {
        eprint!("\x1b[?1003h");
    }
}

impl Drop for Raton {
    fn drop(&mut self) {
        eprint!("\x1b[?1003l\x1b[?1006l\x1b[?1000l");
    }
}

pub fn at(out: &mut String, row: usize, col: usize, s: &str) {
    out.push_str(&format!("\x1b[{row};{col}H{BASE}{s}{OFF}{BASE}"));
}

/// Rounded panel with a title in the top border and an optional footer in the bottom one.
#[allow(clippy::too_many_arguments)]
pub fn caja(
    out: &mut String,
    row: usize,
    col: usize,
    w: usize,
    h: usize,
    titulo: &str,
    pie: &str,
    color: &str,
) {
    if w < 6 || h < 2 {
        return;
    }
    let borde = |izq: char, der: char, txt: &str, tc: &str| {
        if txt.is_empty() {
            return format!("{color}{izq}{}{der}", "─".repeat(w - 2));
        }
        let t = cortar(txt, w - 6);
        format!(
            "{color}{izq}─ {tc}{t}{color} {}{der}",
            "─".repeat(w - 5 - ancho(&t))
        )
    };
    at(out, row, col, &borde('╭', '╮', titulo, WHITE));
    for r in 1..h - 1 {
        at(out, row + r, col, &format!("{color}│"));
        at(out, row + r, col + w - 1, &format!("{color}│"));
    }
    at(out, row + h - 1, col, &borde('╰', '╯', pie, GREY));
}

/// The two ends of a box like the one of the shell prompt (`config/starship.toml`), or blanks.
pub fn extremos(marcada: bool) -> (String, String) {
    if !marcada {
        return (" ".into(), " ".into());
    }
    let punta = |g: char| format!("{BASE}\x1b[38;2;33;33;34m{g}{BASE}");
    (punta('\u{f8f0}'), punta('\u{f8f1}'))
}

/// A row of those boxes from (text, its width): the ones that fit on the left, the last at the end.
pub fn pastillas(out: &mut String, fila: usize, x: usize, w: usize, textos: &[(String, usize)]) {
    let Some(((ultima, n), otras)) = textos.split_last() else {
        return;
    };
    let (izq, der) = extremos(true);
    let mut col = x;
    for (t, n) in otras.iter().filter(|t| t.1 > 0) {
        if col + n + 2 > x + w {
            return;
        }
        at(out, fila, col, &format!("{izq}{CARD}{t}{der}"));
        col += n + 3;
    }
    if col + n + 2 <= x + w {
        let col = x + w - n - 2;
        at(out, fila, col, &format!("{izq}{CARD}{ultima}{der}"));
    }
}

/// The start of `s` that fits in `n` cells.
pub fn cortar(s: &str, n: usize) -> String {
    s.chars().take(caben(s.chars(), n)).collect()
}

/// `s` in exactly `n` cells: cut with an ellipsis or filled with blanks.
pub fn encajar(s: &str, n: usize) -> String {
    let mut t = cortar(s, n);
    if t.len() < s.len() && n > 0 {
        t = cortar(s, n - 1) + "…";
    }
    let hueco = n.saturating_sub(ancho(&t));
    t + &" ".repeat(hueco)
}

/// A row of a session list, `w` cells wide; the start screen and the picker share it.
pub fn fila_sesion(logo: &str, s: &Sesion, viva: bool, elegida: bool, w: usize) -> String {
    let (fondo, color) = if elegida { (CARD, WHITE) } else { (BASE, GREY) };
    let (izq, der) = extremos(elegida);
    let viva = if viva { "●" } else { " " };
    // the narrower, the less besides the title: the logo already says the agent
    let nombre = match w {
        52.. => encajar(super::agents::nombre(&s.agente), 11) + " ",
        _ => String::new(),
    };
    let en = if w >= 78 { 20 } else { 0 };
    let cuando = match w {
        32.. => format!("{:>13}", sessions::hace(s.mtime)),
        _ => String::new(),
    };
    let titulo = encajar(
        &s.title,
        w.saturating_sub(7 + ancho(&nombre) + en + ancho(&cuando)),
    );
    let carpeta = cortar(s.cwd.rsplit('/').next().unwrap_or(""), en);
    let hueco = " ".repeat(en - ancho(&carpeta));
    format!(
        "{izq}{fondo}{ACENTO}{viva} {logo}{fondo} {color}{nombre}{titulo}{DIM}{hueco}{carpeta}{cuando}{der}"
    )
}

pub fn tam() -> (usize, usize) {
    terminal::size().map_or((80, 24), |(c, r)| (c as usize, r as usize))
}

struct Item {
    agente: String,
    id: String,
    cwd: String,
    titulo: String,
    hay: String,
    sesion: Option<usize>,
}

fn envolver(t: &str, n: usize) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    for w in t.split_whitespace() {
        if !cur.is_empty() && ancho(&cur) + 1 + ancho(w) > n {
            out.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(w);
    }
    out.push(cur);
    out
}

fn lineas_preview(it: &Item, sesiones: &[Sesion], n: usize) -> Vec<String> {
    let Some(s) = it.sesion else {
        return vec![
            format!("\x1b[1m{ACENTO}✦ Nueva sesión"),
            format!("{GREY}Empieza en la carpeta actual."),
        ];
    };
    let mut out = vec![];
    for l in sessions::preview(&sesiones[s]) {
        match l {
            Linea::Titulo(t) => out.push(format!("\x1b[1m{ACENTO}{}", cortar(&t, n))),
            Linea::Meta(t) => out.push(format!("{GREY}{}", cortar(&t, n))),
            Linea::Quien(u) => {
                out.push(String::new());
                out.push(if u {
                    format!("\x1b[1m{WHITE}Tú")
                } else {
                    format!("\x1b[1m{ACENTO}Claude")
                });
            }
            Linea::Texto(t) => {
                out.extend(envolver(&t, n).into_iter().map(|x| format!("{WHITE}{x}")))
            }
        }
    }
    out
}

/// Session picker inside an already open `Pantalla`: `(agent, id, cwd)`, id is `NEW` for a new
/// session.
pub fn elegir(sesiones: &[Sesion], cwd: &str) -> Option<(String, String, String)> {
    let _raton = Raton::activar();
    let mut items = vec![Item {
        agente: String::new(),
        id: "NEW".into(),
        cwd: cwd.into(),
        titulo: "+ Nueva sesión".into(),
        hay: "nueva sesión new".into(),
        sesion: None,
    }];
    for (i, s) in sesiones.iter().take(300).enumerate() {
        items.push(Item {
            agente: s.agente.clone(),
            id: s.id.clone(),
            cwd: s.cwd.clone(),
            titulo: s.title.clone(),
            hay: format!(
                "{} {} {}",
                s.title,
                super::agents::nombre(&s.agente),
                sessions::casa(&s.cwd)
            )
            .to_lowercase(),
            sesion: Some(i),
        });
    }
    let mut logos = Logos::nuevos();
    let (mut filtro, mut sel, mut top, mut vista) = (String::new(), 0usize, 0usize, false);
    let mut previa: (usize, Vec<String>) = (usize::MAX, vec![]);

    loop {
        let q = filtro.to_lowercase();
        let vis: Vec<usize> = (0..items.len())
            .filter(|&i| q.split_whitespace().all(|w| items[i].hay.contains(w)))
            .collect();
        sel = sel.min(vis.len().saturating_sub(1));
        let (cols, rows) = tam();
        let mx = cols / 12;
        let w = cols.saturating_sub(2 * mx).max(10);
        let pv = if vista { rows * 45 / 100 } else { 0 };
        let list_top = 6;
        let list_end = rows.saturating_sub(pv).max(list_top + 1);
        let list_h = list_end - list_top;
        if sel < top {
            top = sel;
        }
        if sel >= top + list_h {
            top = sel + 1 - list_h;
        }

        let mut out = format!("{BASE}\x1b[2J");
        at(
            &mut out,
            2,
            mx + 1,
            &format!(
                "\x1b[1m{WHITE}Sesiones{OFF}{BASE}  {DIM}{}/{}",
                vis.len(),
                items.len()
            ),
        );
        at(&mut out, 4, mx + 1, &format!("{ACENTO}❯ {WHITE}{filtro}"));
        for k in 0..list_h {
            let Some(&i) = vis.get(top + k) else { break };
            let marcada = top + k == sel;
            let fila = if let Some(s) = items[i].sesion.map(|s| &sesiones[s]) {
                let logo = logos.marca(&s.agente, true);
                fila_sesion(&logo, s, false, marcada, w)
            } else {
                let (izq, der) = extremos(marcada);
                let fondo = if marcada { CARD } else { BASE };
                let t = encajar(&items[i].titulo, w.saturating_sub(4));
                format!("{izq}{fondo}  {ACENTO}{t}{der}")
            };
            at(&mut out, list_top + k, mx + 1, &fila);
        }
        if vista {
            at(
                &mut out,
                list_end,
                mx + 1,
                &format!("{DIM}{}", "─".repeat(w)),
            );
            if let Some(&i) = vis.get(sel) {
                if previa.0 != i {
                    previa = (i, lineas_preview(&items[i], sesiones, w.saturating_sub(2)));
                }
                for (k, l) in previa
                    .1
                    .iter()
                    .take(rows.saturating_sub(list_end + 2))
                    .enumerate()
                {
                    at(&mut out, list_end + 1 + k, mx + 2, l);
                }
            }
        }
        at(
            &mut out,
            rows,
            mx + 1,
            &format!("{DIM}↑↓ mover  ·  enter abrir  ·  ctrl+p vista previa  ·  esc cerrar"),
        );
        out.push_str(&format!("\x1b[4;{}H\x1b[?25h", mx + 3 + ancho(&filtro)));
        emitir(&(logos.enviar() + &out));

        let abrir = |sel: usize| {
            vis.get(sel)
                .map(|&i| &items[i])
                .map(|it| (it.agente.clone(), it.id.clone(), it.cwd.clone()))
        };
        match crossterm::event::read().ok()? {
            Event::Key(k) if k.kind == KeyEventKind::Press => {
                let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
                match k.code {
                    KeyCode::Esc => return None,
                    KeyCode::Char('c') if ctrl => return None,
                    KeyCode::Enter => {
                        if let Some(r) = abrir(sel) {
                            return Some(r);
                        }
                    }
                    KeyCode::Up => sel = sel.saturating_sub(1),
                    KeyCode::Down => sel += 1,
                    KeyCode::PageUp => sel = sel.saturating_sub(list_h),
                    KeyCode::PageDown => sel += list_h,
                    KeyCode::Home => sel = 0,
                    KeyCode::End => sel = usize::MAX,
                    KeyCode::Char('p') if ctrl => {
                        vista = !vista;
                        previa.0 = usize::MAX;
                    }
                    KeyCode::Char('u') if ctrl => filtro.clear(),
                    KeyCode::Backspace => {
                        filtro.pop();
                    }
                    KeyCode::Char(ch) if !ctrl && !k.modifiers.contains(KeyModifiers::ALT) => {
                        filtro.push(ch);
                        sel = 0;
                        top = 0;
                    }
                    _ => {}
                }
            }
            Event::Mouse(m) => match m.kind {
                MouseEventKind::ScrollDown => sel += 3,
                MouseEventKind::ScrollUp => sel = sel.saturating_sub(3),
                MouseEventKind::Down(MouseButton::Left) => {
                    let fila = m.row as usize + 1;
                    if (list_top..list_end).contains(&fila) && top + fila - list_top < vis.len() {
                        let n = top + fila - list_top;
                        if n == sel {
                            return abrir(n);
                        }
                        sel = n;
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
}

/// `claude-sessions --pick`: full-screen picker.
#[allow(clippy::type_complexity)]
pub fn pick(sesiones: &[Sesion], cwd: &str) -> Result<Option<(String, String, String)>, String> {
    let _p = Pantalla::abrir("sesiones")?;
    Ok(elegir(sesiones, cwd))
}

#[cfg(test)]
mod tests {
    use super::{envolver, pastillas};

    #[test]
    fn boxes_that_do_not_fit_are_left_out() {
        let t = |s: &str| (s.to_string(), s.len());
        let textos = [t("agente"), t(""), t("modelo"), t("carpeta")];
        for (w, ve) in [
            (40, "agente modelo carpeta"),
            (17, "agente modelo"),
            (9, "agente"),
            (5, ""),
        ] {
            let mut out = String::new();
            pastillas(&mut out, 1, 1, w, &textos);
            let vistos: Vec<&str> = textos
                .iter()
                .map(|t| t.0.as_str())
                .filter(|t| !t.is_empty() && out.contains(t))
                .collect();
            assert_eq!(vistos.join(" "), ve, "{w}");
        }
    }

    #[test]
    fn wraps_on_word_boundaries() {
        assert_eq!(envolver("aa bb cc", 5), ["aa bb", "cc"]);
        assert_eq!(envolver("", 5), [""]);
    }
}
