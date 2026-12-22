//! Start screen: prompt, plan usage, project state and recent sessions in rounded panels.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use serde_json::Value;

use super::art::{arte, cuadro};
use super::chat::{self, Inicio, modo_inicial, nombre_modo, siguiente_modo};
use super::edit::{Editor, filas, posiciones};
use super::prefs;
use super::sessions;
use super::status::git;
use super::ui::{
    AMBER, BASE, CARD, CORAL, DIM, GREY, Pantalla, VERDE, WHITE, agotado, at, barra, caja, cortar,
    elegir, emitir, falta, nivel, tam, uso,
};
use crate::util;

const VIOL: &str = "\x1b[38;2;199;146;234m";
const CAP: usize = 4; // visible prompt lines
const RECIENTES: usize = 5;

enum Salida {
    Prompt(String, String),
    Sesion(String, String),
}

struct Reciente {
    id: String,
    cwd: String,
    titulo: String,
    cuando: String,
}

struct Info {
    modelo: String,
    esfuerzo: String,
    cwd: String,
    carpeta: String,
    rama: String,
    sucios: usize,
    /// (label, percent used, reset timestamp)
    uso: Vec<(&'static str, i64, i64)>,
    recientes: Vec<Reciente>,
}

impl Info {
    fn leer() -> Self {
        let home = util::home().unwrap_or_default();
        let base = sessions::base();
        let json = |p: PathBuf| -> Value {
            std::fs::read_to_string(p)
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_default()
        };
        let s = json(base.join("settings.json"));
        let modelo = match s["model"].as_str().unwrap_or("default") {
            "opusplan" => "Opus Plan",
            "opus" => "Opus",
            "sonnet" => "Sonnet",
            "haiku" => "Haiku",
            otro => otro,
        }
        .to_string();
        let esfuerzo = s["modelSettings"]["claude-sonnet-5-6"]["effortLevel"]
            .as_str()
            .or(s["effortLevel"].as_str())
            .unwrap_or("")
            .to_string();
        let cwd = std::env::current_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let carpeta = if cwd == home.to_string_lossy() {
            "~".to_string()
        } else {
            cwd.rsplit('/').next().unwrap_or("").to_string()
        };
        let (rama, sucios) = git(&cwd);

        let uso = uso();

        let recientes = sessions::recientes(RECIENTES)
            .into_iter()
            .map(|s| Reciente {
                cuando: sessions::hace(s.mtime),
                id: s.id,
                cwd: s.cwd,
                titulo: s.title,
            })
            .collect();
        Info {
            modelo,
            esfuerzo,
            cwd,
            carpeta,
            rama,
            sucios,
            uso,
            recientes,
        }
    }
}

/// (total width, left x, left panel width, right panel width); the right column needs a wide terminal.
fn medidas() -> (usize, usize, usize, usize) {
    let (cols, _) = tam();
    // even width, so both columns match and everything centres on the same axis
    let w = cols.saturating_sub(2).clamp(20, 104) & !1;
    let x = cols.saturating_sub(w) / 2 + 1;
    let lw = if w >= 84 { (w - 2) / 2 } else { w };
    (w, x, lw, w.saturating_sub(lw + 2))
}

/// The frame plus how many recent sessions fit on screen.
fn dibujar(
    t: &[char],
    cursor: usize,
    modo: &str,
    foco: usize,
    info: &Info,
    piedra: f32,
) -> (String, usize) {
    let (cols, rows) = tam();
    let (w, x, lw, rw) = medidas();
    let ancho = rw > 0;
    let tw = lw - 6;
    let (lineas, fila_cursor, col_cursor) = filas(t, cursor, tw);
    let first = fila_cursor
        .saturating_sub(CAP - 1)
        .min(lineas.len().saturating_sub(CAP));
    let shown = &lineas[first..(first + CAP).min(lineas.len())];
    let n = if t.is_empty() { 2 } else { shown.len().max(2) };
    let ph = n + 2;
    let (modo, acento) = nombre_modo(modo);
    // vertical budget: art, prompt, recents, footer
    let fin = agotado(&info.uso, 0);
    let piedra = if fin.is_some() { piedra } else { 0.0 };
    let dibujo = arte(rows.saturating_sub(ph + 12), cols, 1.0, piedra);
    let cab = if !dibujo.is_empty() {
        dibujo.len() + 1
    } else if rows >= ph + 8 {
        2
    } else {
        0
    };
    let hueco = rows.saturating_sub(cab + ph + 1 + 2 + 1 + 1);
    let con_rec = hueco >= 1 && lw >= 24;
    let items = if info.recientes.is_empty() {
        1
    } else {
        info.recientes.len().min(hueco).max(1)
    };
    let rh = items + 2;
    let alto = cab + ph + 1 + if con_rec { rh + 1 } else { 0 };
    let r0 = (rows.saturating_sub(alto) / 2).max(1);
    let mut out = format!("\x1b[?25l{BASE}\x1b[2J");

    if !dibujo.is_empty() {
        for (i, (ancho, linea)) in dibujo.iter().enumerate() {
            at(&mut out, r0 + i, cols.saturating_sub(*ancho) / 2 + 1, linea);
        }
    } else if cab == 2 {
        let col = x + w.saturating_sub(3) / 2;
        at(&mut out, r0, col, &format!("\x1b[1m{CORAL}MAC\x1b[22m"));
    }
    let arriba = r0 + cab;

    // prompt panel
    let pie = format!("{modo} · {} {}", info.modelo, info.esfuerzo);
    let pie = pie.trim_end();
    let borde = if foco == 0 { acento } else { DIM };
    caja(
        &mut out,
        arriba,
        x,
        lw,
        ph,
        "nueva sesión",
        &cortar(pie, lw - 6),
        borde,
    );
    if t.is_empty() {
        at(
            &mut out,
            arriba + 1,
            x + 2,
            &format!("{acento}❯ {GREY}{}", cortar("Pregunta lo que quieras…", tw)),
        );
        if !info.recientes.is_empty() {
            let pista = cortar("↓ para retomar una sesión reciente", tw);
            at(&mut out, arriba + 2, x + 2, &format!("  {DIM}{pista}"));
        }
    } else {
        for (i, l) in shown.iter().enumerate() {
            let marca = if i == 0 {
                format!("{acento}❯ ")
            } else {
                "  ".into()
            };
            at(
                &mut out,
                arriba + 1 + i,
                x + 2,
                &format!("{marca}{WHITE}{l}"),
            );
        }
    }

    if ancho {
        let ix = x + lw + 2;
        let iw = rw - 4;
        caja(&mut out, arriba, ix, rw, ph, "plan", "", DIM);
        if info.uso.is_empty() {
            at(
                &mut out,
                arriba + 1,
                ix + 2,
                &format!("{GREY}sin datos todavía"),
            );
        }
        let n_barra = iw
            .saturating_sub(if iw >= 32 { 18 } else { 9 })
            .clamp(3, 12);
        for (i, (label, p, reset)) in info.uso.iter().take(ph - 2).enumerate() {
            let resto = if iw >= 32 {
                format!("  {DIM}{}", falta(*reset))
            } else {
                String::new()
            };
            let fila = format!(
                "{GREY}{label} {} {}{p:>3}%{resto}",
                barra(*p, n_barra),
                nivel(*p)
            );
            at(&mut out, arriba + 1 + i, ix + 2, &fila);
        }
    }

    // recents panel
    let mut visibles = 0;
    if con_rec {
        let abajo = arriba + ph + 1;
        let borde = if foco > 0 { acento } else { DIM };
        let pie = if lw >= 44 {
            "↓ elegir · alt+s todas"
        } else {
            ""
        };
        caja(&mut out, abajo, x, lw, rh, "✻ recientes", pie, borde);
        if info.recientes.is_empty() {
            at(
                &mut out,
                abajo + 1,
                x + 2,
                &format!("{DIM}Aún no hay sesiones"),
            );
        }
        let tit = lw - 16;
        for (i, r) in info.recientes.iter().take(items).enumerate() {
            visibles += 1;
            let mut titulo = cortar(&r.titulo, tit);
            if r.titulo.chars().count() > tit {
                titulo.pop();
                titulo.push('…');
            }
            let fila = if foco == i + 1 {
                format!(
                    "{acento}▌{CARD}{WHITE} {titulo:<tit$}{DIM}{:>11} ",
                    r.cuando
                )
            } else {
                format!(" {GREY} {titulo:<tit$}{DIM}{:>11} ", r.cuando)
            };
            at(&mut out, abajo + 1 + i, x + 1, &fila);
        }
        if ancho {
            let ix = x + lw + 2;
            let iw = rw - 4;
            caja(&mut out, abajo, ix, rw, rh, "✻ proyecto", "", DIM);
            let estado = if info.rama.is_empty() {
                format!("{DIM}sin git")
            } else if info.sucios > 0 {
                let rama = cortar(&info.rama, iw.saturating_sub(8));
                format!("{VIOL}⎇ {rama}  {AMBER}●{}", info.sucios)
            } else {
                let rama = cortar(&info.rama, iw.saturating_sub(6));
                format!("{VIOL}⎇ {rama}  {VERDE}✓")
            };
            let home = util::home()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let lineas = [
                format!("\x1b[1m{WHITE}{}", cortar(&info.carpeta, iw)),
                estado,
                format!("{DIM}{}", cortar(&info.cwd.replacen(&home, "~", 1), iw)),
            ];
            for (i, l) in lineas.iter().take(rh - 2).enumerate() {
                at(&mut out, abajo + 1 + i, ix + 2, l);
            }
        }
    }

    let ayuda = match fin {
        Some(t) => format!("fosilizado: sin límite de uso  ·  revive en {}", falta(t)),
        None if foco == 0 => {
            if cols >= 64 {
                "↵ enviar  ·  tab modo  ·  shift+↵ salto de línea  ·  ctrl+c salir".into()
            } else {
                "↵ enviar  ·  tab modo  ·  ctrl+c salir".into()
            }
        }
        None => "↵ retomar  ·  ↑↓ mover  ·  esc volver al prompt".into(),
    };
    at(
        &mut out,
        (r0 + alto).min(rows),
        x + w.saturating_sub(ayuda.chars().count()) / 2,
        &format!("{DIM}{}", cortar(&ayuda, w)),
    );

    if foco == 0 {
        let fila = fila_cursor.saturating_sub(first);
        let col = (x + 4 + col_cursor).min(cols);
        out.push_str(&format!(
            "\x1b[{};{col}H\x1b[?25h",
            arriba + 1 + fila.min(n - 1)
        ));
    }
    (out, visibles)
}

/// None quits. Enter sends the prompt or resumes the focused recent session.
fn bucle(info: &Info) -> Result<Option<Salida>, String> {
    let mut ed = Editor::con_vim(prefs::cargar());
    let (mut modo, mut foco) = (modo_inicial(), 0usize);
    let inicio = Instant::now();
    loop {
        let piedra = (inicio.elapsed().as_secs_f32() / 3.0).clamp(0.02, 1.0);
        let (frame, visibles) = dibujar(&ed.t, ed.cur, &modo, foco, info, piedra);
        emitir(&frame);
        // wake up for the next animation frame
        let dibujado = cuadro();
        while !event::poll(Duration::from_millis(100)).map_err(|e| e.to_string())?
            && cuadro() == dibujado
        {}
        if !event::poll(Duration::ZERO).map_err(|e| e.to_string())? {
            continue;
        }
        match event::read().map_err(|e| e.to_string())? {
            Event::Paste(p) => {
                foco = 0;
                ed.pegar(&p);
            }
            Event::Key(k) if k.kind == KeyEventKind::Press => {
                let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
                let alt = k.modifiers.contains(KeyModifiers::ALT);
                let tw = medidas().2 - 6;
                let edita = matches!(
                    k.code,
                    KeyCode::Char(_) | KeyCode::Backspace | KeyCode::Delete
                );
                if foco > 0 && edita && !ctrl && !alt {
                    foco = 0;
                }
                match k.code {
                    KeyCode::Enter if foco > 0 => {
                        let r = &info.recientes[foco - 1];
                        return Ok(Some(Salida::Sesion(r.id.clone(), r.cwd.clone())));
                    }
                    KeyCode::Enter if !alt && !k.modifiers.contains(KeyModifiers::SHIFT) => {
                        return Ok(Some(Salida::Prompt(ed.texto(), modo)));
                    }
                    KeyCode::Tab | KeyCode::BackTab => modo = siguiente_modo(&modo).into(),
                    KeyCode::Esc if foco > 0 => foco = 0,
                    // vim: esc leaves insert mode instead of clearing
                    KeyCode::Esc if ed.vim && !ed.normal => {
                        ed.tecla(k, tw);
                    }
                    KeyCode::Esc => ed.limpiar(),
                    KeyCode::Char('c') if ctrl => return Ok(None),
                    KeyCode::Char('d') if ctrl && ed.t.is_empty() => return Ok(None),
                    KeyCode::Char('s') if alt => {
                        if let Some((id, dir)) = elegir(&sessions::todas(), &info.cwd) {
                            return Ok(Some(Salida::Sesion(id, dir)));
                        }
                    }
                    KeyCode::Up if foco > 0 => foco -= 1,
                    KeyCode::Down if foco > 0 => foco = (foco + 1).min(visibles),
                    KeyCode::Down
                        if visibles > 0 && {
                            let p = posiciones(&ed.t, tw);
                            p[ed.cur].0 == p[ed.t.len()].0
                        } =>
                    {
                        foco = 1
                    }
                    _ => {
                        ed.tecla(k, tw);
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn run() -> Result<(), String> {
    let info = Info::leer();
    let salida = {
        let _p = Pantalla::abrir("nueva sesión")?;
        bucle(&info)?
    };
    let mut inicio = Inicio {
        texto: String::new(),
        modo: modo_inicial(),
        resumir: None,
    };
    match salida {
        None => return Ok(()),
        Some(Salida::Prompt(texto, modo)) => {
            inicio.texto = texto;
            inicio.modo = modo;
        }
        Some(Salida::Sesion(id, dir)) => {
            std::env::set_current_dir(&dir).map_err(|e| format!("{dir}: {e}"))?;
            inicio.resumir = (id != "NEW").then_some(id);
        }
    }
    chat::abrir(inicio)
}
