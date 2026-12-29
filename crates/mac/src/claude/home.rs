//! Start screen: choose an agent, write to it, or go back to a session of any of them.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use serde_json::Value;

use super::agents::{self, Agente, Origen};
use super::chat::{self, Inicio, modo_inicial, nombre_modo, siguiente_modo};
use super::detect;
use super::edit::{Editor, filas, posiciones};
use super::list::{Lista, Paso};
use super::logos::{self, Logos};
use super::prefs;
use super::sessions::{self, Sesion};
use super::status::git;
use super::text::{envolver, limpio};
use super::ui::{
    ACENTO, BASE, CARD, DIM, GREY, LINEA, Pantalla, ROJO, Raton, TENUE, WHITE, at, barra, caja,
    cortar, elegir, emitir, encajar, extremos, falta, fila_sesion, nivel, pastillas, tam, uso,
};

const CAP: usize = 6; // visible prompt lines
const SESIONES: usize = 12;
const LOGO: usize = 6; // rows of the big one

#[derive(Clone, Copy, PartialEq)]
enum Filtro {
    Todas,
    Agente,
    Carpeta,
    Vivas,
}

const FILTROS: [Filtro; 4] = [
    Filtro::Todas,
    Filtro::Agente,
    Filtro::Carpeta,
    Filtro::Vivas,
];

#[derive(Clone)]
enum Accion {
    Agente(usize),
    /// the user agreed to install the chosen one
    Instalar,
}

/// What a click does.
#[derive(Clone, Copy)]
enum Zona {
    Agente(usize),
    Mas,
    Filtro(Filtro),
    Sesion(usize),
}

struct Hogar {
    agentes: Vec<Agente>,
    sel: usize,
    ed: Editor,
    modo: String,
    sesiones: Vec<Sesion>,
    vivas: HashSet<String>,
    vinculos: HashMap<String, bool>,
    filtro: Filtro,
    /// 0 is the prompt; from 1 on, the sessions
    foco: usize,
    lista: Option<Lista<Accion>>,
    /// sources still being read
    buscando: usize,
    aviso: String,
    cwd: String,
    /// folder and branch
    proyecto: (String, String),
    sucios: usize,
    /// (label, percent used, reset timestamp) of Claude's plan
    uso: Vec<(String, i64, i64)>,
    /// Claude's model and effort
    modelo: String,
    logos: Logos,
    /// (row, first column, end column, action) as last drawn
    zonas: Vec<(usize, usize, usize, Zona)>,
}

/// Claude's default model and effort, from its settings.
fn modelo_claude() -> String {
    let s: Value = std::fs::read_to_string(sessions::base().join("settings.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let esfuerzo = s["effortLevel"].as_str().unwrap_or("");
    let modelo = s["model"].as_str().unwrap_or("");
    limpio(&format!("{modelo} {esfuerzo}")).trim().to_string()
}

fn medidas() -> (usize, usize) {
    let w = tam().0.saturating_sub(4).clamp(20, 100);
    (w, tam().0.saturating_sub(w) / 2 + 1)
}

/// Rows for the sessions, or none if they do not fit under a prompt of `ph` rows, and whether
/// they go over it: what is being used has to be seen.
fn reparto(rows: usize, ph: usize, en_uso: bool) -> (Option<usize>, bool) {
    if rows >= ph + 9 {
        return (Some((rows - ph - 9).clamp(1, SESIONES)), false);
    }
    let filas = rows.saturating_sub(6).clamp(1, SESIONES);
    (en_uso.then_some(filas), en_uso)
}

/// The first items of a help line that fit in `w` cells.
fn enteras(ayuda: &str, w: usize) -> String {
    let mut out = String::new();
    for t in ayuda.split_inclusive(" · ") {
        if out.chars().count() + t.trim_end_matches(" · ").chars().count() > w {
            break;
        }
        out.push_str(t);
    }
    out.trim_end_matches(" · ").into()
}

impl Hogar {
    fn nuevo(agente: &str) -> Self {
        let cwd = std::env::current_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let (rama, sucios) = git(&cwd);
        let mut h = Hogar {
            agentes: agents::todos(),
            sel: 0,
            ed: Editor::con_vim(prefs::cargar()),
            modo: modo_inicial(),
            sesiones: vec![],
            vivas: HashSet::new(),
            vinculos: HashMap::new(),
            filtro: Filtro::Todas,
            foco: 0,
            lista: None,
            buscando: 0,
            aviso: String::new(),
            proyecto: (limpio(&sessions::casa(&cwd)), limpio(&rama)),
            cwd,
            sucios,
            uso: uso(),
            modelo: modelo_claude(),
            logos: Logos::nuevos(),
            zonas: vec![],
        };
        for hallazgo in detect::guardado() {
            h.anotar(hallazgo);
        }
        h.usar(agente);
        h
    }

    fn agente(&self) -> &Agente {
        &self.agentes[self.sel]
    }

    fn usar(&mut self, id: &str) {
        self.elegir_agente(self.agentes.iter().position(|a| a.id == id).unwrap_or(0));
    }

    fn elegir_agente(&mut self, i: usize) {
        self.sel = i;
        self.aviso.clear();
        self.foco = 0;
    }

    /// Replaces what was known of an agent's sessions.
    fn anotar(&mut self, h: detect::Hallazgo) {
        if let Some(v) = h.vinculado {
            self.vinculos.insert(h.agente.clone(), v);
        }
        self.sesiones.retain(|s| s.agente != h.agente);
        self.juntar(h.sesiones);
    }

    fn juntar(&mut self, nuevas: Vec<Sesion>) {
        self.sesiones.extend(nuevas);
        detect::ordenar(&mut self.sesiones);
        self.vivas = detect::vivas(&self.sesiones);
    }

    fn visibles(&self) -> Vec<&Sesion> {
        self.filtradas(self.filtro)
    }

    fn filtradas(&self, f: Filtro) -> Vec<&Sesion> {
        let entra = |s: &&Sesion| match f {
            Filtro::Todas => true,
            Filtro::Agente => s.agente == self.agente().id,
            Filtro::Carpeta => s.cwd == self.cwd,
            Filtro::Vivas => self.vivas.contains(&s.id),
        };
        self.sesiones.iter().filter(entra).collect()
    }

    /// Agents on the main row: installed or well known, and the chosen one.
    fn pestanas(&self) -> Vec<usize> {
        let cabe = |i: &usize| {
            let a = &self.agentes[*i];
            *i == self.sel || detect::a_mano(a) || agents::destacado(&a.id).is_some_and(|d| d < 7)
        };
        (0..self.agentes.len()).filter(cabe).collect()
    }

    fn mover_agente(&mut self, paso: isize) {
        let p = self.pestanas();
        let i = p.iter().position(|i| *i == self.sel).unwrap_or(0) as isize;
        self.elegir_agente(p[(i + paso).rem_euclid(p.len() as isize) as usize]);
    }

    /// (text, colour) that says how an agent stands.
    fn estado(&self, a: &Agente) -> (String, &'static str) {
        match (&a.origen, self.vinculos.get(&a.id)) {
            (Origen::Falta(e), _) => (e.clone(), ROJO),
            (Origen::Archivo(..), _) => ("sin instalar · ↵ lo descarga".into(), DIM),
            (Origen::Paquete(_), _) if !a.listo() => ("sin instalar · ↵ lo prepara".into(), DIM),
            (_, Some(false)) => ("sin vincular · ↵ para elegir cuenta".into(), GREY),
            (_, Some(true)) => ("cuenta vinculada".into(), GREY),
            _ => ("instalado".into(), GREY),
        }
    }

    fn todos_los_agentes(&mut self) {
        let items = self
            .agentes
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let estado = self.estado(a).0;
                (format!("   {:<22} {estado}", a.nombre), Accion::Agente(i))
            })
            .collect();
        self.lista = Some(Lista::nueva("Todos los agentes", items));
    }

    /// Opens the chosen agent, or asks before bringing it to this machine.
    fn abrir(&mut self, entrar: bool) -> Option<Inicio> {
        let a = self.agente();
        let de = match &a.origen {
            Origen::Falta(e) => {
                self.aviso = format!("{}: {e}", a.nombre);
                return None;
            }
            _ if a.listo() => {
                return Some(Inicio {
                    agente: a.id.clone(),
                    entrar,
                    texto: self.ed.texto(),
                    modo: self.modo.clone(),
                    resumir: None,
                });
            }
            Origen::Paquete(p) => format!("Sí, ejecutar {p} (se descarga solo)"),
            Origen::Archivo(url, suma) => {
                let aviso = if suma.is_none() {
                    " (sin suma de comprobación)"
                } else {
                    ""
                };
                format!("Sí, descargar {url}{aviso}")
            }
            Origen::Listo => return None,
        };
        let titulo = format!("¿Instalar {}?", a.nombre);
        self.lista = Some(Lista::nueva(&titulo, vec![(de, Accion::Instalar)]));
        None
    }

    fn retomar(&mut self, agente: &str, id: &str, cwd: &str) -> Option<Inicio> {
        if !Path::new(cwd).is_dir() {
            self.aviso = format!("esa carpeta ya no existe: {cwd}");
            return None;
        }
        if let Err(e) = std::env::set_current_dir(cwd) {
            self.aviso = format!("{cwd}: {e}");
            return None;
        }
        if id == "NEW" {
            return self.abrir(false);
        }
        Some(Inicio {
            agente: agente.into(),
            entrar: false,
            texto: String::new(),
            modo: self.modo.clone(),
            resumir: Some(id.into()),
        })
    }

    fn retomar_foco(&mut self) -> Option<Inicio> {
        let s = *self.visibles().get(self.foco.checked_sub(1)?)?;
        let (agente, id, cwd) = (s.agente.clone(), s.id.clone(), s.cwd.clone());
        self.retomar(&agente, &id, &cwd)
    }

    // ---- drawing

    fn dibujar(&mut self) -> String {
        let (cols, rows) = tam();
        let (w, x) = medidas();
        self.zonas.clear();
        let mut out = format!("\x1b[?25l{BASE}\x1b[2J");
        let (lineas, fila_cursor, col_cursor) = filas(&self.ed.t, self.ed.cur, w - 6);
        let cap = rows.saturating_sub(8).clamp(1, CAP);
        let primera = fila_cursor.saturating_sub(cap - 1);
        let visibles = &lineas[primera..(primera + cap).min(lineas.len())];
        // the text, a blank line and the boxes
        let ph = visibles.len() + 4;
        let n_sesiones = self.visibles().len();
        let encima = self.foco > 0 || self.lista.is_some();
        let (filas_sesion, tapa) = reparto(rows, ph, encima);
        // agents, blank, prompt, state, blank, sessions with their frame, help
        let alto = match filas_sesion {
            Some(f) if !tapa => ph + 7 + f,
            _ => ph + 3,
        };
        let id = self.agente().id.clone();
        let logo = (rows > alto + LOGO + 1)
            .then(|| self.logos.lineas(&id, agents::tinte(&id), LOGO))
            .flatten()
            .unwrap_or_default();
        let alto_logo = if logo.is_empty() { 0 } else { LOGO + 1 };
        let r0 = (rows.saturating_sub(alto + alto_logo) / 2).max(1);
        for (i, l) in logo.iter().enumerate() {
            at(&mut out, r0 + i, cols.saturating_sub(LOGO * 2) / 2 + 1, l);
        }
        let r0 = r0 + alto_logo;

        self.fila_agentes(&mut out, r0, x, w);

        let arriba = r0 + 2;
        let a = self.agente().clone();
        let borde = if self.foco == 0 { LINEA } else { TENUE };
        caja(&mut out, arriba, x, w, ph, "", "", borde);
        self.etiquetas(&mut out, arriba + ph - 2, x + 2, w - 4, &a);
        if self.ed.t.is_empty() {
            let t = format!("Pregunta a {} lo que quieras…", a.nombre);
            at(
                &mut out,
                arriba + 1,
                x + 2,
                &format!("{ACENTO}❯ {GREY}{}", encajar(&t, w - 6)),
            );
        }
        for (i, l) in visibles
            .iter()
            .enumerate()
            .filter(|_| !self.ed.t.is_empty())
        {
            let marca = if i + primera == 0 { "❯ " } else { "  " };
            at(
                &mut out,
                arriba + 1 + i,
                x + 2,
                &format!("{ACENTO}{marca}{WHITE}{l}"),
            );
        }
        self.fila_estado(&mut out, arriba + ph, x, w, &a);

        let abajo = match filas_sesion {
            Some(f) if tapa => rows.saturating_sub(f + 3).max(1),
            Some(_) => arriba + ph + 2,
            None => arriba + ph + 1,
        };
        if tapa {
            out.push_str(&format!("\x1b[{abajo};1H{BASE}\x1b[J"));
        }
        let fila_ayuda = abajo + filas_sesion.map_or(0, |f| f + 3);
        let filas_sesion = filas_sesion.unwrap_or(0);
        if let Some(l) = &self.lista {
            let ayuda = "↑↓ elegir · ↵ confirmar · esc cerrar";
            caja(
                &mut out,
                abajo,
                x,
                w,
                filas_sesion + 3,
                &l.titulo,
                ayuda,
                LINEA,
            );
            for (i, l) in l.lineas(filas_sesion, w - 4).iter().enumerate() {
                at(&mut out, abajo + 1 + i, x + 2, l);
            }
            for (i, accion) in l.acciones(filas_sesion).iter().enumerate() {
                if let Accion::Agente(a) = accion {
                    let id = &self.agentes[*a].id;
                    let logo = self.logos.marca(id, true);
                    at(&mut out, abajo + 2 + i, x + 4, &logo);
                }
            }
        } else if filas_sesion > 0 {
            self.caja_sesiones(&mut out, abajo, x, w, filas_sesion, n_sesiones);
        }

        let ayuda = if self.foco > 0 {
            "↵ retomar · ↑↓ mover · ←→ filtrar · alt+s buscar · esc volver"
        } else if a.es_claude() {
            "↵ abrir · ←→ agente · ↓ sesiones · tab modo · alt+l cuenta · ctrl+c salir"
        } else {
            "↵ abrir · ←→ agente · ↓ sesiones · alt+a todos · alt+l cuenta · ctrl+c salir"
        };
        if fila_ayuda <= rows {
            let ayuda = enteras(ayuda, w);
            let col = x + w.saturating_sub(ayuda.chars().count()) / 2;
            at(&mut out, fila_ayuda, col, &format!("{DIM}{ayuda}"));
        }
        if self.foco == 0 && self.lista.is_none() {
            let col = (x + 4 + col_cursor).min(cols);
            let fila = arriba + 1 + fila_cursor - primera;
            out.push_str(&format!("\x1b[{fila};{col}H\x1b[?25h"));
        }
        // the pictures first: the cells of this frame already show them
        self.logos.enviar() + &out
    }

    fn fila_agentes(&mut self, out: &mut String, fila: usize, x: usize, w: usize) {
        let pestanas = self.pestanas();
        let ancho = |i: &usize| self.agentes[*i].nombre.chars().count() + 5;
        let hueco = w.saturating_sub(7);
        // from the first one that lets the chosen one fit
        let elegida = pestanas.iter().position(|i| *i == self.sel).unwrap_or(0);
        let desde = (0..=elegida)
            .find(|d| pestanas[*d..=elegida].iter().map(ancho).sum::<usize>() <= hueco)
            .unwrap_or(elegida);
        let mut col = x;
        for i in &pestanas[desde..] {
            let n = ancho(i);
            if col + n > x + hueco {
                break;
            }
            let a = &self.agentes[*i];
            let vinculado = a.listo() && self.vinculos.get(&a.id) != Some(&false);
            let logo = self.logos.marca(&a.id, vinculado);
            let (fondo, color) = if *i == self.sel {
                (CARD, WHITE)
            } else {
                (BASE, GREY)
            };
            let nombre = &a.nombre;
            let (izq, der) = extremos(*i == self.sel);
            let t = format!("{izq}{fondo}{logo}{fondo} {color}{nombre}{der}");
            at(out, fila, col, &t);
            self.zonas.push((fila, col, col + n, Zona::Agente(*i)));
            col += n;
        }
        at(out, fila, col + 1, &format!("{DIM}+ más"));
        self.zonas.push((fila, col, col + 7, Zona::Mas));
    }

    /// Agent, model, mode and project, in boxes like the one of the shell prompt.
    fn etiquetas(&mut self, out: &mut String, fila: usize, x: usize, w: usize, a: &Agente) {
        let encendido = a.listo() && self.vinculos.get(&a.id) != Some(&false);
        let logo = self.logos.marca(&a.id, encendido);
        let mut textos = vec![(
            format!("{logo}{CARD} {WHITE}{}", a.nombre),
            a.nombre.chars().count() + 3,
        )];
        if a.es_claude() {
            let (modo, color) = nombre_modo(&self.modo);
            let n = self.modelo.chars().count();
            textos.push((format!("{GREY}{}", self.modelo), n));
            textos.push((format!("{color}{modo}"), modo.chars().count()));
        }
        let (carpeta, rama) = &self.proyecto;
        let rama = match (rama.is_empty(), self.sucios) {
            (true, _) => String::new(),
            (_, 0) => format!("  {rama}"),
            (_, n) => format!("  {rama} ●{n}"),
        };
        textos.push((
            format!("\x1b[1m{WHITE}{carpeta}\x1b[22m{GREY}{rama}"),
            carpeta.chars().count() + rama.chars().count(),
        ));
        pastillas(out, fila, x, w, &textos);
    }

    /// Under the prompt: how the agent stands.
    fn fila_estado(&self, out: &mut String, fila: usize, x: usize, w: usize, a: &Agente) {
        if !self.aviso.is_empty() {
            let t = envolver(&limpio(&self.aviso), w - 4).swap_remove(0);
            return at(out, fila, x + 2, &format!("{WHITE}{t}"));
        }
        if a.es_claude() && !self.uso.is_empty() {
            let mut planes = String::new();
            let mut ancho = 0;
            for (label, p, reset) in &self.uso {
                let resto = falta(*reset);
                // " " + 8 bar + " 100% " and three blanks
                ancho += label.chars().count() + resto.chars().count() + 18;
                // the last blanks may go over the margin
                if ancho > w {
                    break;
                }
                planes.push_str(&format!(
                    "{DIM}{label} {} {}{p:>3}% {DIM}{resto}   ",
                    barra(*p, 8),
                    nivel(*p)
                ));
            }
            at(out, fila, x + 2, &planes);
        } else {
            let (texto, color) = self.estado(a);
            let texto = cortar(&texto, w - 4);
            at(out, fila, x + 2, &format!("{color}{texto}"));
        }
    }

    fn caja_sesiones(
        &mut self,
        out: &mut String,
        fila: usize,
        x: usize,
        w: usize,
        alto: usize,
        total: usize,
    ) {
        let borde = if self.foco > 0 { LINEA } else { TENUE };
        let pie = if self.buscando > 0 {
            "buscando sesiones…".to_string()
        } else {
            String::new()
        };
        caja(out, fila, x, w, alto + 3, "", &pie, borde);
        // the filters sit on the top border
        let mut col = x + 2;
        for f in FILTROS {
            let nombre = match f {
                Filtro::Todas => "todas",
                Filtro::Agente => self.agente().nombre.as_str(),
                Filtro::Carpeta => "esta carpeta",
                Filtro::Vivas => "abiertas",
            };
            let t = format!("{nombre} {}", self.filtradas(f).len());
            let n = t.chars().count() + 2;
            if col + n + 2 > x + w {
                break;
            }
            let color = if f == self.filtro {
                format!("{CARD}{WHITE}")
            } else {
                GREY.to_string()
            };
            let (izq, der) = extremos(f == self.filtro);
            at(out, fila, col, &format!("{izq}{color}{t}{der}"));
            self.zonas.push((fila, col, col + n, Zona::Filtro(f)));
            col += n + 1;
        }
        if total == 0 {
            let t = if self.buscando > 0 {
                "buscando…"
            } else {
                "ninguna sesión"
            };
            return at(out, fila + 2, x + 3, &format!("{DIM}{t}"));
        }
        let desde = self.foco.saturating_sub(alto);
        let mut zonas = vec![];
        let de = |s: &&Sesion| s.agente.clone();
        let duenos: Vec<String> = self
            .visibles()
            .iter()
            .skip(desde)
            .take(alto)
            .map(de)
            .collect();
        let logos: Vec<String> = duenos.iter().map(|id| self.logos.marca(id, true)).collect();
        for (k, (s, logo)) in self.visibles().iter().skip(desde).zip(&logos).enumerate() {
            let i = desde + k + 1;
            let viva = self.vivas.contains(&s.id);
            let t = fila_sesion(logo, s, viva, self.foco == i, w - 2);
            at(out, fila + 1 + k, x + 1, &t);
            zonas.push((fila + 1 + k, x + 1, x + w - 1, Zona::Sesion(i)));
        }
        self.zonas.extend(zonas);
    }

    // ---- keys

    /// Some(None) quits, Some(Some(..)) opens a chat.
    fn tecla(&mut self, k: KeyEvent) -> Option<Option<Inicio>> {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let alt = k.modifiers.contains(KeyModifiers::ALT);
        if ctrl && k.code == KeyCode::Char('c') {
            return Some(None);
        }
        if let Some(l) = &mut self.lista {
            match l.tecla(k) {
                Paso::Sigue => {}
                Paso::Cierra => self.lista = None,
                Paso::Elige(a) => {
                    self.lista = None;
                    match a {
                        Accion::Agente(i) => self.elegir_agente(i),
                        Accion::Instalar => return self.instalar().map(Some),
                    }
                }
            }
            return None;
        }
        self.aviso.clear();
        let tw = medidas().0 - 6;
        let vacio = self.ed.t.is_empty();
        let escribe = matches!(
            k.code,
            KeyCode::Char(_) | KeyCode::Backspace | KeyCode::Delete
        );
        if self.foco > 0 && escribe && !ctrl && !alt {
            self.foco = 0;
        }
        match k.code {
            KeyCode::Enter if self.foco > 0 => return self.retomar_foco().map(Some),
            KeyCode::Enter if !alt && !k.modifiers.contains(KeyModifiers::SHIFT) => {
                return self.abrir(false).map(Some);
            }
            KeyCode::Tab | KeyCode::BackTab if self.agente().es_claude() => {
                self.modo = siguiente_modo(&self.modo).into();
            }
            KeyCode::Tab | KeyCode::BackTab => {}
            KeyCode::Char('a') if alt => self.todos_los_agentes(),
            KeyCode::Char('l') if alt => return self.abrir(true).map(Some),
            KeyCode::Char('s') if alt => {
                let elegida = elegir(&self.sesiones, &self.cwd);
                // the picker leaves the mouse off
                std::mem::forget(Raton::activar());
                if let Some((agente, id, cwd)) = elegida {
                    return self.retomar(&agente, &id, &cwd).map(Some);
                }
            }
            KeyCode::Char('d') if ctrl && vacio => return Some(None),
            KeyCode::Left | KeyCode::Right if self.foco > 0 => {
                let i = FILTROS.iter().position(|f| *f == self.filtro).unwrap_or(0);
                let paso = if k.code == KeyCode::Right { 1 } else { 3 };
                self.filtro = FILTROS[(i + paso) % FILTROS.len()];
                self.foco = 1;
            }
            KeyCode::Left if vacio => self.mover_agente(-1),
            KeyCode::Right if vacio => self.mover_agente(1),
            KeyCode::Esc if self.foco > 0 => self.foco = 0,
            // vim: esc leaves insert mode instead of clearing
            KeyCode::Esc if self.ed.vim && !self.ed.normal => {
                self.ed.tecla(k, tw);
            }
            KeyCode::Esc => self.ed.limpiar(),
            KeyCode::Up if self.foco > 0 => self.foco -= 1,
            KeyCode::Down if self.foco > 0 => {
                self.foco = (self.foco + 1).min(self.visibles().len().max(1));
            }
            KeyCode::Down
                if {
                    let p = posiciones(&self.ed.t, tw);
                    p[self.ed.cur].0 == p[self.ed.t.len()].0
                } =>
            {
                self.foco = 1;
            }
            _ => {
                self.ed.tecla(k, tw);
            }
        }
        None
    }

    fn instalar(&mut self) -> Option<Inicio> {
        let a = self.agente();
        // a package is approved here; an archive is downloaded once the screen is free
        if matches!(a.origen, Origen::Paquete(_))
            && let Err(e) = prefs::aprobar(&a.id)
        {
            self.aviso = format!("no se pudo guardar el permiso: {e}");
            return None;
        }
        Some(Inicio {
            agente: a.id.clone(),
            entrar: false,
            texto: self.ed.texto(),
            modo: self.modo.clone(),
            resumir: None,
        })
    }

    fn clic(&mut self, fila: usize, col: usize) -> Option<Inicio> {
        let dentro = |z: &&(usize, usize, usize, Zona)| z.0 == fila && (z.1..z.2).contains(&col);
        match self.zonas.iter().find(dentro)?.3 {
            Zona::Agente(i) => self.elegir_agente(i),
            Zona::Mas => self.todos_los_agentes(),
            Zona::Filtro(f) => (self.filtro, self.foco) = (f, 0),
            Zona::Sesion(i) if self.foco == i => return self.retomar_foco(),
            Zona::Sesion(i) => self.foco = i,
        }
        None
    }
}

/// None quits.
fn bucle(h: &mut Hogar) -> Result<Option<Inicio>, String> {
    let _raton = Raton::activar();
    let (tx, rx) = mpsc::channel();
    let (tx_registro, registro) = mpsc::channel();
    let (tx_local, local) = mpsc::channel();
    let (tx_logos, llegan) = mpsc::channel();
    let faltaba = !agents::hay_registro();
    std::thread::spawn(move || {
        // the start screen may already be closed
        let _ = tx_registro.send(agents::refrescar());
        // without them there are dots, so a failed download is not reported
        let _ = tx_logos.send(logos::bajar(agents::iconos()).unwrap_or(false));
    });
    std::thread::spawn(move || {
        let mut s = sessions::todas();
        s.extend(detect::freebuff());
        let _ = tx_local.send(s);
    });
    h.buscando += 1;
    if !faltaba {
        h.buscando += detect::preguntar(&h.agentes, &tx);
    }
    let mut redibujar = true;
    loop {
        if redibujar {
            emitir(&h.dibujar());
        }
        redibujar = false;
        if let Ok(r) = registro.try_recv() {
            redibujar = true;
            match r {
                Ok(()) => {
                    let id = h.agente().id.clone();
                    h.agentes = agents::todos();
                    h.sel = h.agentes.iter().position(|a| a.id == id).unwrap_or(0);
                    if faltaba {
                        h.buscando += detect::preguntar(&h.agentes, &tx);
                    }
                }
                Err(e) if faltaba => h.aviso = e,
                // yesterday's list still works
                Err(_) => {}
            }
        }
        if llegan.try_recv() == Ok(true) {
            h.logos = Logos::nuevos();
            redibujar = true;
        }
        if let Ok(s) = local.try_recv() {
            h.buscando -= 1;
            h.juntar(s);
            redibujar = true;
        }
        for r in rx.try_iter() {
            h.buscando -= 1;
            if let Some((id, v)) = r {
                h.anotar(detect::recordar(&id, &v));
            }
            redibujar = true;
        }
        if redibujar || !event::poll(Duration::from_millis(100)).map_err(|e| e.to_string())? {
            continue;
        }
        redibujar = true;
        match event::read().map_err(|e| e.to_string())? {
            Event::Paste(p) if h.lista.is_none() => {
                h.foco = 0;
                h.ed.pegar(&p);
            }
            Event::Key(k) if k.kind == KeyEventKind::Press => {
                if let Some(salida) = h.tecla(k) {
                    return Ok(salida);
                }
            }
            Event::Mouse(m) => match m.kind {
                MouseEventKind::Down(MouseButton::Left) if h.lista.is_none() => {
                    if let Some(i) = h.clic(m.row as usize + 1, m.column as usize + 1) {
                        return Ok(Some(i));
                    }
                }
                MouseEventKind::ScrollDown => h.foco = (h.foco + 1).min(h.visibles().len()),
                MouseEventKind::ScrollUp => h.foco = h.foco.saturating_sub(1),
                _ => redibujar = false,
            },
            Event::Resize(..) => h.logos = Logos::nuevos(),
            _ => {}
        }
    }
}

/// The start screen on this agent, or on the one used last.
pub fn run(agente: Option<&str>) -> Result<(), String> {
    if let Some(id) = agente {
        agents::uno(id)?;
    }
    let ultimo = agente.map(String::from).or_else(prefs::ultimo);
    let mut hogar = Hogar::nuevo(ultimo.as_deref().unwrap_or(agents::CLAUDE));
    let salida = {
        let _p = Pantalla::abrir("agentes")?;
        bucle(&mut hogar)?
    };
    let Some(inicio) = salida else {
        return Ok(());
    };
    agents::instalar(&agents::uno(&inicio.agente)?)?;
    chat::abrir(inicio)
}

#[cfg(test)]
mod tests {
    use super::{enteras, reparto};

    #[test]
    fn the_sessions_never_go_below_the_screen() {
        for rows in 8..60 {
            for ph in 5..=10 {
                match reparto(rows, ph, false) {
                    // agents, blank, prompt, state, blank, frame, help
                    (Some(f), false) => assert!(ph + f + 8 <= rows, "{rows} {ph}"),
                    otro => assert_eq!(otro, (None, false)),
                }
                let (filas, _) = reparto(rows, ph, true);
                assert!(filas.is_some_and(|f| f + 4 <= rows), "{rows} {ph}");
            }
        }
    }

    #[test]
    fn the_help_is_cut_by_whole_items() {
        for (w, ve) in [
            (20, "uno · dos · tres"),
            (9, "uno · dos"),
            (8, "uno"),
            (2, ""),
        ] {
            assert_eq!(enteras("uno · dos · tres", w), ve);
        }
    }
}
