//! Native chat. The installed `claude` is the engine (stream-json over stdio);
//! everything on screen is drawn here. Permissions are asked, never assumed.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use serde_json::{Value, json};

use super::art::{Estado, MASCOTA, arte, cuadro, mascota};
use super::charts::tarjeta;
use super::edit::Editor;
use super::panels::{Pregunta, sugerencias};
use super::sessions;
use super::status::{git, tok};
use super::text::{
    colorear, detalle, envolver, limpio, markdown, resumen, salida as lineas_salida,
};
use super::ui::{
    AMBER, BASE, CORAL, DIM, GREY, Pantalla, ROJO, Raton, VERDE, WHITE, agotado, at, barra, caja,
    cortar, emitir, falta, nivel, tam, uso,
};
use crate::util;

/// Keys pressed right after a permission box appears were meant for the prompt.
const GRACIA: Duration = Duration::from_millis(600);

enum Tipo {
    Usuario,
    Texto,
    Aviso,
    /// answer of a command the engine ran by itself
    Comando(Value),
    Herramienta {
        id: String,
        salida: Option<(bool, String)>,
    },
}

struct Bloque {
    tipo: Tipo,
    texto: String,
    /// Wrapped lines; rebuilt only when the block changes or the width does.
    cache: Vec<String>,
}

impl Bloque {
    fn nuevo(tipo: Tipo, texto: String) -> Self {
        Bloque {
            tipo,
            texto,
            cache: vec![],
        }
    }

    fn pintar(&self, n: usize, abierto: bool) -> Vec<String> {
        let mut out = vec![String::new()];
        match &self.tipo {
            Tipo::Usuario => {
                for (i, l) in envolver(&self.texto, n - 2).into_iter().enumerate() {
                    out.push(format!(
                        "{CORAL}{}{WHITE}{l}",
                        if i == 0 { "❯ " } else { "  " }
                    ));
                }
            }
            Tipo::Texto => out.extend(
                markdown(&self.texto, n - 2)
                    .into_iter()
                    .map(|x| format!("  {x}")),
            ),
            Tipo::Aviso => out.extend(
                envolver(&self.texto, n - 2)
                    .into_iter()
                    .map(|x| format!("  {AMBER}{x}")),
            ),
            Tipo::Comando(m) => out.extend(
                tarjeta(m, &self.texto, n - 2)
                    .into_iter()
                    .map(|x| format!("  {x}")),
            ),
            Tipo::Herramienta { salida, .. } => {
                let (marca, color) = match salida {
                    None => ("○", AMBER),
                    Some((true, _)) => ("●", VERDE),
                    Some((false, _)) => ("✗", ROJO),
                };
                out.push(format!(
                    "  {color}{marca} {GREY}{}",
                    cortar(&self.texto, n - 4)
                ));
                if let Some((ok, s)) = salida {
                    out.extend(lineas_salida(s, *ok, abierto, n - 4));
                }
            }
        }
        out
    }
}

struct Permiso {
    id: String,
    herramienta: String,
    entrada: Value,
    sugerencias: Value,
    desde: Instant,
}

struct Chat {
    hijo: Child,
    entrada: ChildStdin,
    bloques: Vec<Bloque>,
    permisos: VecDeque<Permiso>,
    ed: Editor,
    ocupado: bool,
    interrumpido: bool,
    releyendo: bool,
    vivo: bool,
    modelo: String,
    modo: String,
    sesion: String,
    tokens: u64,
    uso: Vec<(&'static str, i64, i64)>,
    ventana: u64,
    carpeta: String,
    rama: String,
    sucios: usize,
    subir: usize,
    bajar_permiso: usize,
    /// highlighted answer of the permission box
    opcion: usize,
    abierto: bool,
    ancho: usize,
    pedidos: u32,
    comandos: Vec<(String, String)>,
    modelos: Vec<(String, String)>,
    menu: usize,
    menu_cerrado: bool,
    pregunta: Pregunta,
    historia: Vec<String>,
    en_historia: Option<usize>,
    inicio_turno: Instant,
    animando: bool,
    /// until a moment after this the leopard keeps typing
    ultima_tecla: Instant,
    /// when the first message sent the leopard down to the input box
    salto: Option<Instant>,
    /// reset time of a request rejected for lack of plan usage
    rechazado: i64,
    /// since when the leopard has been turning to stone
    fosil: Option<Instant>,
    sin_gato: bool,
    /// screen row, first column and width of the button that hides the leopard
    boton: Option<(usize, usize, usize)>,
}

impl Chat {
    fn enviar(&mut self, v: Value) {
        if writeln!(self.entrada, "{v}")
            .and_then(|_| self.entrada.flush())
            .is_err()
        {
            self.vivo = false;
        }
    }

    fn control(&mut self, request: Value) {
        self.pedidos += 1;
        let id = format!("mac-{}", self.pedidos);
        self.enviar(json!({"type": "control_request", "request_id": id, "request": request}));
    }

    fn decir(&mut self, texto: &str) {
        if self.bloques.is_empty() {
            self.salto = Some(Instant::now());
            let titulo: String = limpio(texto.lines().next().unwrap_or(""))
                .chars()
                .take(40)
                .collect();
            eprint!("\x1b]2;{titulo}\x07");
        }
        self.bloques
            .push(Bloque::nuevo(Tipo::Usuario, limpio(texto)));
        self.enviar(json!({"type": "user", "message": {"role": "user", "content": texto}}));
        if !self.ocupado {
            self.inicio_turno = Instant::now();
        }
        self.ocupado = true;
        self.subir = 0;
    }

    fn aviso(&mut self, t: impl Into<String>) {
        self.bloques
            .push(Bloque::nuevo(Tipo::Aviso, limpio(&t.into())));
    }

    /// Answers the oldest request. `sesion` also applies Claude Code's suggested rules, never to disk.
    fn responder(&mut self, permitir: bool, sesion: bool, entrada: Option<Value>) {
        let Some(p) = self.permisos.pop_front() else {
            return;
        };
        let mut r = if permitir {
            json!({"behavior": "allow", "updatedInput": entrada.unwrap_or(p.entrada)})
        } else {
            json!({"behavior": "deny", "message": "User denied"})
        };
        if permitir && sesion {
            r["updatedPermissions"] = Value::Array(reglas_de_sesion(&p.sugerencias));
        }
        self.enviar(json!({"type": "control_response",
            "response": {"subtype": "success", "request_id": p.id, "response": r}}));
        self.bajar_permiso = 0;
        self.opcion = opcion_inicial(&self.ed);
        self.pregunta = Pregunta::default();
        if let Some(sig) = self.permisos.front_mut() {
            sig.desde = Instant::now();
        }
    }

    fn recibir(&mut self, m: Value) {
        let principal = m["parent_tool_use_id"].is_null();
        match m["type"].as_str().unwrap_or("") {
            "system" if m["subtype"] == "init" => {
                self.modelo = m["model"].as_str().unwrap_or("").replace("claude-", "");
                self.modo = m["permissionMode"].as_str().unwrap_or("").into();
                self.sesion = m["session_id"].as_str().unwrap_or("").into();
            }
            "system" if m["subtype"] == "status" => {
                if let Some(modo) = m["permissionMode"].as_str() {
                    self.modo = modo.into();
                }
            }
            "stream_event" if principal => {
                if matches!(
                    m["event"]["delta"]["type"].as_str(),
                    Some("text_delta" | "input_json_delta")
                ) {
                    self.ultima_tecla = self.ultima_tecla.max(Instant::now());
                }
                let e = &m["event"];
                if e["type"] == "content_block_start" && e["content_block"]["type"] == "text" {
                    self.bloques.push(Bloque::nuevo(Tipo::Texto, String::new()));
                } else if let Some(t) = e["delta"]["text"].as_str()
                    && let Some(b) = self
                        .bloques
                        .iter_mut()
                        .rev()
                        .find(|b| matches!(b.tipo, Tipo::Texto))
                {
                    b.texto.push_str(&limpio(t));
                    b.cache.clear();
                }
            }
            "assistant" => {
                let herramienta = m["message"]["content"]
                    .as_array()
                    .is_some_and(|c| c.iter().any(|b| b["type"] == "tool_use"));
                if herramienta && !self.releyendo {
                    // a command being launched still counts as typing for a moment
                    self.ultima_tecla = Instant::now() + Duration::from_millis(1200);
                }
                let msg = &m["message"];
                let u = &msg["usage"];
                let t: u64 = [
                    "input_tokens",
                    "cache_creation_input_tokens",
                    "cache_read_input_tokens",
                ]
                .iter()
                .filter_map(|k| u[*k].as_u64())
                .sum();
                if t > 0 && principal {
                    self.tokens = t;
                }
                if m["local_command_run"].is_object() {
                    let t: Vec<&str> = msg["content"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|c| c["text"].as_str())
                        .collect();
                    let t = limpio(&t.join("\n"));
                    if !t.is_empty() {
                        self.bloques.push(Bloque::nuevo(Tipo::Comando(m), t));
                    }
                    return;
                }
                // local messages (slash commands, API errors) never come as stream deltas
                let local = self.releyendo || msg["model"] == "<synthetic>";
                for c in msg["content"].as_array().into_iter().flatten() {
                    if c["type"] == "tool_use" {
                        let nombre = c["name"].as_str().unwrap_or("?");
                        let id = c["id"].as_str().unwrap_or("").to_string();
                        let sangria = if principal { "" } else { "↳ " };
                        let texto = format!("{sangria}{}", resumen(nombre, &c["input"]));
                        self.bloques
                            .push(Bloque::nuevo(Tipo::Herramienta { id, salida: None }, texto));
                    } else if local
                        && principal
                        && let Some(t) = c["text"].as_str()
                    {
                        if self.releyendo {
                            self.bloques.push(Bloque::nuevo(Tipo::Texto, limpio(t)));
                        } else {
                            self.aviso(t);
                        }
                    }
                }
            }
            "user" => {
                if let Some(t) = m["message"]["content"].as_str() {
                    // tags and markers are Claude Code bookkeeping, not something the user typed
                    if self.releyendo && !t.starts_with('<') && !t.starts_with("[Request") {
                        self.bloques.push(Bloque::nuevo(Tipo::Usuario, limpio(t)));
                    }
                }
                for c in m["message"]["content"].as_array().into_iter().flatten() {
                    if c["type"] != "tool_result" {
                        continue;
                    }
                    let texto = match &c["content"] {
                        Value::String(s) => s.clone(),
                        Value::Array(a) => a
                            .iter()
                            .filter_map(|x| x["text"].as_str())
                            .collect::<Vec<_>>()
                            .join("\n"),
                        _ => String::new(),
                    };
                    let ok = c["is_error"] != true;
                    for b in self.bloques.iter_mut().rev() {
                        if let Tipo::Herramienta { id, salida } = &mut b.tipo
                            && c["tool_use_id"] == id.as_str()
                        {
                            *salida = Some((ok, limpio(&texto)));
                            b.cache.clear();
                            break;
                        }
                    }
                }
            }
            "control_request" => {
                let id = m["request_id"].as_str().unwrap_or("").to_string();
                let r = &m["request"];
                if r["subtype"] == "can_use_tool" {
                    if self.permisos.is_empty() {
                        self.opcion = opcion_inicial(&self.ed);
                    }
                    self.permisos.push_back(Permiso {
                        id,
                        herramienta: limpio(r["tool_name"].as_str().unwrap_or("?")),
                        entrada: r["input"].clone(),
                        sugerencias: r["permission_suggestions"].clone(),
                        desde: Instant::now(),
                    });
                } else {
                    self.enviar(json!({"type": "control_response",
                        "response": {"subtype": "error", "request_id": id, "error": "unsupported"}}));
                }
            }
            "control_cancel_request" => self.permisos.retain(|p| m["request_id"] != p.id.as_str()),
            "control_response" if m["response"]["subtype"] == "success" => {
                let r = &m["response"]["response"];
                let pares = |lista: &Value, nombre: &str, detalle: &str| -> Vec<(String, String)> {
                    lista
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|c| {
                            Some((
                                limpio(c[nombre].as_str()?),
                                limpio(c[detalle].as_str().unwrap_or("")),
                            ))
                        })
                        .collect()
                };
                if r["commands"].is_array() {
                    self.comandos = pares(&r["commands"], "name", "description");
                    self.modelos = pares(&r["models"], "value", "description");
                }
            }
            "system" if m["subtype"] == "commands_changed" => {
                self.comandos = m["commands"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|c| {
                        Some((
                            limpio(c["name"].as_str()?),
                            limpio(c["description"].as_str().unwrap_or("")),
                        ))
                    })
                    .collect();
            }
            "control_response" if m["response"]["subtype"] == "error" => {
                let e = m["response"]["error"]
                    .as_str()
                    .unwrap_or("error")
                    .to_string();
                self.aviso(e);
            }
            "rate_limit_event" => {
                let info = &m["rate_limit_info"];
                self.rechazado = match info["status"].as_str() {
                    Some("rejected") => info["resetsAt"].as_i64().unwrap_or(0),
                    _ => 0,
                };
                self.guardar_uso(&info["unifiedWindows"]);
            }
            "result" => {
                self.ocupado = false;
                self.mirar_git();
                let ventana = m["modelUsage"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter_map(|(_, u)| u["contextWindow"].as_u64())
                    .max();
                self.ventana = ventana.unwrap_or(self.ventana);
                if std::mem::take(&mut self.interrumpido) {
                    self.aviso("Interrumpido.");
                } else if m["is_error"] == true {
                    let t = m["result"]
                        .as_str()
                        .unwrap_or(m["subtype"].as_str().unwrap_or("error"))
                        .to_string();
                    // an API error already arrived as an assistant message
                    if self.bloques.last().is_none_or(|b| b.texto != limpio(&t)) {
                        self.aviso(t);
                    }
                }
            }
            _ => {}
        }
    }

    fn mirar_git(&mut self) {
        let cwd = std::env::current_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.carpeta = limpio(cwd.rsplit('/').next().unwrap_or(""));
        let (rama, sucios) = git(&cwd);
        (self.rama, self.sucios) = (limpio(&rama), sucios);
    }

    /// Two lines under the input: model and project, then context and plan usage.
    fn pie(&self, out: &mut String, fila: usize, x: usize, w: usize) {
        let nombre = if self.modo == "default" {
            "Build"
        } else {
            self.modo.as_str()
        };
        let (color, nombre) = if self.modo == "plan" {
            (AMBER, "Plan")
        } else {
            (CORAL, nombre)
        };
        let modelo = if self.modelo.is_empty() {
            "claude"
        } else {
            &self.modelo
        };
        at(
            out,
            fila,
            x + 2,
            &format!("{GREY}{modelo}  {color}{nombre}"),
        );
        let sucios = if self.sucios > 0 {
            format!(" ●{}", self.sucios)
        } else {
            String::new()
        };
        let proyecto = format!("{}  {}", self.carpeta, self.rama);
        let n = proyecto.trim_end().chars().count() + sucios.chars().count();
        if w > n + modelo.chars().count() + 14 {
            at(
                out,
                fila,
                x + w - n - 2,
                &format!("{GREY}{}{AMBER}{sucios}", proyecto.trim_end()),
            );
        }

        let ventana = if self.ventana > 0 {
            format!("/{}", tok(self.ventana))
        } else {
            String::new()
        };
        let contexto = format!("contexto {}{ventana}", tok(self.tokens));
        at(out, fila + 1, x + 2, &format!("{DIM}{contexto}"));
        let mut ancho = 0;
        let mut planes = String::new();
        for (label, p, reset) in &self.uso {
            let resto = falta(*reset);
            // "   5h " + 8 bar + " 100%" + " " + time left
            let n = 20 + resto.chars().count();
            if contexto.chars().count() + ancho + n > w.saturating_sub(4) {
                break;
            }
            ancho += n;
            planes.push_str(&format!(
                "   {DIM}{label} {} {}{p:>3}% {DIM}{resto}",
                barra(*p, 8),
                nivel(*p)
            ));
        }
        at(out, fila + 1, x + w - ancho - 2, &planes);
    }

    /// Shows an earlier session by replaying its transcript.
    fn releer(&mut self, id: &str) {
        let Some(s) = sessions::todas().into_iter().find(|s| s.id == id) else {
            return;
        };
        let Ok(texto) = std::fs::read_to_string(&s.path) else {
            return self.aviso("No se pudo leer el historial.");
        };
        self.releyendo = true;
        for m in texto
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        {
            if m["isMeta"] != true
                && m["isSidechain"] != true
                && matches!(m["type"].as_str(), Some("user" | "assistant"))
            {
                if let Some(modelo) = m["message"]["model"]
                    .as_str()
                    .filter(|m| *m != "<synthetic>")
                {
                    self.modelo = modelo.replace("claude-", "");
                }
                self.recibir(m);
            }
        }
        self.releyendo = false;
    }

    /// The status line does not run in this mode, so the usage cache is kept from here.
    fn guardar_uso(&mut self, w: &Value) {
        let mut limites = serde_json::Map::new();
        for k in ["five_hour", "seven_day"] {
            if let (Some(u), Some(r)) = (w[k]["utilization"].as_f64(), w[k]["resetsAt"].as_i64()) {
                limites.insert(
                    k.into(),
                    json!({"used_percentage": (u * 100.0).round(), "resets_at": r}),
                );
            }
        }
        if limites.is_empty() {
            return;
        }
        let dir = sessions::base().join("state");
        let tmp = dir.join(format!("usage-cache.{}.tmp", std::process::id()));
        // a stale usage figure is harmless, so a failed write is not reported
        let _ = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(&tmp, json!({"rate_limits": limites}).to_string()))
            .and_then(|_| std::fs::rename(&tmp, dir.join("usage-cache.json")));
        self.uso = uso();
    }

    fn dibujar(&mut self) {
        let (cols, rows) = tam();
        // the leopard takes the right edge once there is a conversation
        let cabe = cols >= MASCOTA.0 + 48 && rows >= MASCOTA.1 + 8;
        let lado = if !self.bloques.is_empty() && cabe && !self.sin_gato {
            MASCOTA.0 + 2
        } else {
            0
        };
        // a narrow column, centred unless that would run into the leopard
        let w = cols.saturating_sub(lado + 4).clamp(20, 88);
        let x = (cols.saturating_sub(w) / 2).min(cols.saturating_sub(lado + w)) + 1;
        if self.ancho != w {
            self.ancho = w;
            self.bloques.iter_mut().for_each(|b| b.cache.clear());
        }
        let tw = w - 6;
        let entrada: String = self
            .ed
            .t
            .iter()
            .map(|&c| if c == '\n' { '⏎' } else { c })
            .collect();
        let chars: Vec<char> = entrada.chars().collect();
        let mut lineas: Vec<String> = chars.chunks(tw).map(|c| c.iter().collect()).collect();
        while lineas.len() <= self.ed.cur / tw {
            lineas.push(String::new());
        }
        let primera = (self.ed.cur / tw).saturating_sub(5);
        let visibles = &lineas[primera..(primera + 6).min(lineas.len())];
        let alto_entrada = visibles.len() + 2;

        // (title, lines, footer, line to keep visible, answers)
        let permiso = self.permisos.front().map(|p| {
            if p.herramienta == "AskUserQuestion" {
                let (titulo, lineas, foco) = self.pregunta.lineas(&p.entrada, w - 4);
                (
                    titulo,
                    lineas,
                    "↑↓ elegir · espacio marcar · ↵ responder · esc negar",
                    Some(foco),
                    vec![],
                )
            } else {
                let texto = detalle(&p.herramienta, &p.entrada);
                (
                    format!("¿Permitir {}?", p.herramienta),
                    colorear(&p.herramienta, &texto, w - 4),
                    "↑↓ elegir · ↵ confirmar · esc denegar",
                    None,
                    opciones(&p.sugerencias),
                )
            }
        });
        // the answers stay in view below the text, after a blank line
        let fijas = permiso
            .as_ref()
            .map_or(0, |p| if p.4.is_empty() { 0 } else { p.4.len() + 1 });
        let alto_permiso = permiso.as_ref().map_or(0, |p| {
            (p.1.len() + fijas + 2).min((rows * 2 / 3).max(fijas + 3))
        });
        let abajo = if alto_permiso > 0 {
            alto_permiso
        } else {
            alto_entrada
        };
        let margen = usize::from(rows > 20);
        // one blank line keeps the conversation off the input box
        let alto = rows.saturating_sub(abajo + 2 + margen + 1);

        for b in &mut self.bloques {
            if b.cache.is_empty() {
                b.cache = b.pintar(w, self.abierto);
            }
        }
        let total: usize = self.bloques.iter().map(|b| b.cache.len()).sum();
        self.subir = self.subir.min(total.saturating_sub(alto));
        let desde = total.saturating_sub(alto + self.subir);
        let mut vista = self.bloques.iter().flat_map(|b| b.cache.iter()).skip(desde);

        let mut out = format!("\x1b[?25l{BASE}");
        let fila = |out: &mut String, f: usize, s: &str| {
            out.push_str(&format!("\x1b[{f};1H{BASE}\x1b[2K"));
            if !s.is_empty() {
                at(out, f, x, s);
            }
        };
        // short conversations sit on top of the input, not at the far end of the screen
        let hueco_arriba = alto.saturating_sub(total);
        for i in 0..alto {
            let linea = if i < hueco_arriba {
                ""
            } else {
                vista.next().map_or("", String::as_str)
            };
            fila(&mut out, 1 + i, linea);
        }
        let arriba = 2 + alto;
        for f in 1 + alto..=rows {
            fila(&mut out, f, "");
        }
        let fin = agotado(&self.uso, self.rechazado);
        self.fosil = fin.map(|_| self.fosil.unwrap_or_else(Instant::now));
        let piedra = self.piedra();
        // welcome art while empty; it fades on the first message and the small one fades in
        let paso = self.salto.map_or(2.0, |s| s.elapsed().as_secs_f32() / 0.5);
        let grande = self.bloques.is_empty() || paso < 1.0;
        let dibujo = if grande && permiso.is_none() {
            let alfa = if self.bloques.is_empty() {
                1.0
            } else {
                1.0 - paso
            };
            arte(hueco_arriba.saturating_sub(3), cols, alfa, piedra)
        } else {
            vec![]
        };
        self.animando = !dibujo.is_empty() || lado > 0;
        if !dibujo.is_empty() {
            let r = 1 + (hueco_arriba.saturating_sub(dibujo.len() + 2)) / 2;
            for (i, (ancho, linea)) in dibujo.iter().enumerate() {
                at(&mut out, r + i, cols.saturating_sub(*ancho) / 2 + 1, linea);
            }
            let ayuda = fin.map_or_else(
                || "↵ enviar  ·  / comandos  ·  tab plan  ·  ctrl+o salidas".to_string(),
                |t| format!("sin límite de uso  ·  revive en {}", falta(t)),
            );
            let n = ayuda.chars().count();
            if total == 0 && cols > n {
                let col = (cols - n) / 2 + 1;
                at(
                    &mut out,
                    r + dibujo.len() + 1,
                    col,
                    &format!("{DIM}{ayuda}"),
                );
            }
        }
        self.boton = None;
        if lado > 0 && paso >= 1.0 {
            // bottom right, level with the input box; its label goes under the keyboard
            let y = rows.saturating_sub(MASCOTA.1 + margen);
            let col = cols - MASCOTA.0;
            let estado = self.estado();
            let dibujo = mascota(estado, (paso - 1.0).min(1.0), piedra);
            for (i, (_, linea)) in dibujo.iter().enumerate() {
                at(&mut out, y + i, col, linea);
            }
            // small and dim, just above the ears
            let quitar = "✕ quitar";
            let ancho = quitar.chars().count();
            let centro = col + (MASCOTA.0 - ancho) / 2;
            at(&mut out, y - 1, centro, &format!("{DIM}{quitar}"));
            self.boton = Some((y - 1, centro, ancho));
            if let Some(t) = fin {
                let rotulo = format!("revive en {}", falta(t));
                let centro = col + MASCOTA.0.saturating_sub(rotulo.chars().count()) / 2;
                at(&mut out, y + MASCOTA.1, centro, &format!("{DIM}{rotulo}"));
            }
        }
        self.pie(&mut out, arriba + abajo, x, w);
        if let Some((titulo, texto, ayuda, foco, respuestas)) = permiso {
            let hueco = alto_permiso.saturating_sub(2 + fijas).max(1);
            if let Some(f) = foco {
                self.bajar_permiso = (f + 2).saturating_sub(hueco);
            }
            self.bajar_permiso = self.bajar_permiso.min(texto.len().saturating_sub(hueco));
            let quedan = texto.len().saturating_sub(self.bajar_permiso + hueco);
            let mas = if quedan > 0 {
                format!("  (pgdn: {quedan} líneas más)")
            } else {
                String::new()
            };
            caja(
                &mut out,
                arriba,
                x,
                w,
                alto_permiso,
                &titulo,
                &format!("{ayuda}{mas}"),
                CORAL,
            );
            for (i, l) in texto
                .iter()
                .skip(self.bajar_permiso)
                .take(hueco)
                .enumerate()
            {
                at(&mut out, arriba + 1 + i, x + 2, l);
            }
            let elegida = self.opcion.min(respuestas.len().saturating_sub(1));
            for (i, (nombre, ..)) in respuestas.iter().enumerate() {
                let marca = if i == elegida {
                    format!("{CORAL}❯ {WHITE}")
                } else {
                    format!("  {GREY}")
                };
                at(
                    &mut out,
                    arriba + 2 + hueco + i,
                    x + 2,
                    &format!("{marca}{nombre}"),
                );
            }
        } else {
            let pie = if !self.vivo {
                "claude se cerró · ctrl+c salir".to_string()
            } else if self.ocupado {
                let t = self.inicio_turno.elapsed();
                let giro = ["·", "✢", "✳", "✶", "✻", "✽", "✻", "✶", "✳", "✢"]
                    [(t.as_millis() / 120 % 10) as usize];
                format!("{giro} trabajando {}s · esc interrumpir", t.as_secs())
            } else if self.subir > 0 {
                format!("↓ {} líneas más · pgdn", self.subir)
            } else {
                String::new()
            };
            let borde = if self.ocupado { AMBER } else { CORAL };
            caja(&mut out, arriba, x, w, alto_entrada, "", &pie, borde);
            for (i, l) in visibles.iter().enumerate() {
                let marca = if i + primera == 0 { "❯ " } else { "  " };
                at(
                    &mut out,
                    arriba + 1 + i,
                    x + 2,
                    &format!("{borde}{marca}{WHITE}{l}"),
                );
            }
            let menu = self.menu_abierto();
            if !menu.is_empty() {
                self.menu = self.menu.min(menu.len() - 1);
                let n = menu.len().min(8).min(arriba.saturating_sub(3));
                if n > 0 {
                    let desde = (self.menu + 1).saturating_sub(n);
                    let y = arriba - n - 2;
                    for i in 0..n + 2 {
                        at(&mut out, y + i, x, &" ".repeat(w));
                    }
                    caja(
                        &mut out,
                        y,
                        x,
                        w,
                        n + 2,
                        "",
                        "↑↓ elegir · tab completar · ↵ ejecutar · esc cerrar",
                        DIM,
                    );
                    for (i, (nombre, desc)) in menu.iter().skip(desde).take(n).enumerate() {
                        let (color, flecha) = if desde + i == self.menu {
                            (CORAL, "❯ ")
                        } else {
                            (GREY, "  ")
                        };
                        let nombre = cortar(nombre, w - 8);
                        let resto = w.saturating_sub(nombre.chars().count() + 10);
                        at(
                            &mut out,
                            y + 1 + i,
                            x + 2,
                            &format!("{color}{flecha}{nombre}  {DIM}{}", cortar(desc, resto)),
                        );
                    }
                }
            }
            let f = self.ed.cur / tw - primera;
            out.push_str(&format!(
                "\x1b[{};{}H\x1b[?25h",
                arriba + 1 + f,
                x + 4 + self.ed.cur % tw
            ));
        }
        emitir(&out);
    }

    /// false closes the chat; Some(true) from `clasico` asks for the stock interface.
    fn tecla(&mut self, k: KeyEvent, clasico: &mut bool) -> bool {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && k.code == KeyCode::Char('c') {
            if !self.ocupado || !self.vivo {
                return false;
            }
            self.interrumpir();
            return true;
        }
        match k.code {
            // a long command scrolls inside its box
            KeyCode::PageUp if !self.permisos.is_empty() => {
                self.bajar_permiso = self.bajar_permiso.saturating_sub(5)
            }
            KeyCode::PageDown if !self.permisos.is_empty() => self.bajar_permiso += 5,
            KeyCode::PageUp => self.subir += tam().1 / 2,
            KeyCode::PageDown => self.subir = self.subir.saturating_sub(tam().1 / 2),
            KeyCode::Char('o') if ctrl => {
                self.abierto = !self.abierto;
                self.bloques.iter_mut().for_each(|b| b.cache.clear());
            }
            _ if !self.permisos.is_empty() => {
                let listo = self
                    .permisos
                    .front()
                    .is_some_and(|p| p.desde.elapsed() >= GRACIA);
                let p = &self.permisos[0];
                if p.herramienta == "AskUserQuestion" {
                    if k.code == KeyCode::Esc {
                        self.responder(false, false, None);
                    } else if listo && let Some(respuesta) = self.pregunta.tecla(k, &p.entrada) {
                        self.responder(true, false, Some(respuesta));
                    }
                    return true;
                }
                let respuestas = opciones(&p.sugerencias);
                let elegida = self.opcion.min(respuestas.len() - 1);
                match k.code {
                    KeyCode::Enter if listo => {
                        let (_, permitir, sesion) = respuestas[elegida];
                        self.responder(permitir, sesion, None);
                    }
                    KeyCode::Char('s' | 'S') if listo && !ctrl => self.responder(true, false, None),
                    KeyCode::Char('t' | 'T') if listo && !ctrl => self.responder(true, true, None),
                    KeyCode::Char('n' | 'N') | KeyCode::Esc => self.responder(false, false, None),
                    KeyCode::Up => self.opcion = elegida.saturating_sub(1),
                    KeyCode::Down => self.opcion = elegida + 1,
                    _ => {}
                }
            }
            KeyCode::Up if !self.menu_abierto().is_empty() => {
                self.menu = self.menu.saturating_sub(1)
            }
            KeyCode::Down if !self.menu_abierto().is_empty() => self.menu += 1,
            KeyCode::Esc if !self.menu_abierto().is_empty() => self.menu_cerrado = true,
            KeyCode::Tab if !self.menu_abierto().is_empty() => self.completar(),
            KeyCode::Up
                if self.ed.cur < self.ancho.saturating_sub(6)
                    && (self.ed.t.is_empty() || self.en_historia.is_some()) =>
            {
                let i = self
                    .en_historia
                    .unwrap_or(self.historia.len())
                    .saturating_sub(1);
                self.recordar(i);
            }
            KeyCode::Down if self.en_historia.is_some() => {
                let i = self.en_historia.map_or(0, |i| i + 1);
                self.recordar(i);
            }
            KeyCode::Esc if self.ocupado => self.interrumpir(),
            KeyCode::Tab | KeyCode::BackTab => {
                let modo = if self.modo == "plan" {
                    "default"
                } else {
                    "plan"
                };
                self.modo = modo.into();
                self.control(json!({"subtype": "set_permission_mode", "mode": modo}));
            }
            KeyCode::Enter
                if !k
                    .modifiers
                    .intersects(KeyModifiers::ALT | KeyModifiers::SHIFT) =>
            {
                if !self.menu_abierto().is_empty() {
                    self.completar();
                }
                let texto = self.ed.texto();
                if texto.is_empty() || !self.vivo {
                    return true;
                }
                self.ed.limpiar();
                self.historia.push(texto.clone());
                self.en_historia = None;
                let limpiar = texto == "/clear";
                match texto.split_once(' ').unwrap_or((&texto, "")) {
                    ("/salir" | "/exit", _) => return false,
                    ("/clasico", _) => {
                        *clasico = true;
                        return false;
                    }
                    ("/gato", _) => self.sin_gato = !self.sin_gato,
                    ("/model", m) if !m.is_empty() => {
                        self.modelo = limpio(m);
                        self.control(json!({"subtype": "set_model", "model": m.trim()}));
                    }
                    ("/model" | "/models", _) => {
                        self.ed.pegar("/model ");
                        self.menu_cerrado = false;
                    }
                    _ => self.decir(&texto),
                }
                if limpiar {
                    self.bloques.clear();
                    self.tokens = 0;
                    self.salto = None;
                }
            }
            _ => {
                let antes = self.ed.t.len();
                self.ed.tecla(k, self.ancho.saturating_sub(6).max(1));
                if self.ed.t.len() != antes {
                    (self.menu, self.menu_cerrado, self.en_historia) = (0, false, None);
                }
            }
        }
        true
    }

    /// How far the leopard has turned to stone, from 0 to 1.
    fn piedra(&self) -> f32 {
        self.fosil
            .map_or(0.0, |t| (t.elapsed().as_secs_f32() / 3.0).clamp(0.02, 1.0))
    }

    fn estado(&self) -> Estado {
        if !self.ocupado {
            Estado::Reposo
        } else if self.permisos.is_empty()
            && self.ultima_tecla.elapsed() < Duration::from_millis(900)
        {
            Estado::Teclea
        } else {
            Estado::Espera
        }
    }

    fn menu_abierto(&self) -> Vec<(String, String)> {
        if self.menu_cerrado || self.en_historia.is_some() {
            return vec![];
        }
        let texto: String = self.ed.t.iter().collect();
        sugerencias(&texto, &self.comandos, &self.modelos)
    }

    fn completar(&mut self) {
        let menu = self.menu_abierto();
        let Some((elegido, _)) = menu.get(self.menu.min(menu.len().saturating_sub(1))) else {
            return;
        };
        // an exact command is already complete
        if self.ed.texto() != *elegido {
            self.ed.limpiar();
            self.ed.pegar(elegido);
        }
        self.menu = 0;
        self.menu_cerrado = true;
    }

    fn recordar(&mut self, i: usize) {
        self.ed.limpiar();
        self.en_historia = self.historia.get(i).map(|t| {
            self.ed.pegar(t);
            i
        });
    }

    fn interrumpir(&mut self) {
        while !self.permisos.is_empty() {
            self.responder(false, false, None);
        }
        self.interrumpido = true;
        self.control(json!({"subtype": "interrupt"}));
    }
}

enum Msg {
    Claude(Value),
    Fin(String),
    Tty(Event),
}

/// Claude Code's "don't ask again" suggestions, limited to this session and never a bypass.
fn reglas_de_sesion(sugerencias: &Value) -> Vec<Value> {
    sugerencias
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| {
            matches!(s["type"].as_str(), Some("addRules" | "addDirectories"))
                || s["mode"] == "acceptEdits"
        })
        .map(|s| {
            let mut s = s.clone();
            s["destination"] = json!("session");
            s
        })
        .collect()
}

/// Answers to a permission request: (label, allow, for the whole session).
fn opciones(sugerencias: &Value) -> Vec<(&'static str, bool, bool)> {
    let mut o = vec![("Permitir", true, false)];
    if !reglas_de_sesion(sugerencias).is_empty() {
        o.push(("Permitir toda la sesión", true, true));
    }
    o.push(("Denegar", false, false));
    o
}

/// "Permitir" is highlighted only on an empty prompt; with a half-written message, "Denegar".
fn opcion_inicial(ed: &Editor) -> usize {
    if ed.t.is_empty() { 0 } else { usize::MAX }
}

/// `-p` skips the workspace trust dialog, so project hooks and permissions would run unasked.
/// True when a folder between `cwd` and home brings its own config and was never trusted.
fn sin_confianza(cwd: &Path, home: &Path, conocidos: &Value) -> bool {
    cwd.ancestors()
        .take_while(|d| *d != home)
        .filter(|d| d.join(".claude").exists() || d.join(".mcp.json").exists())
        .any(|d| {
            conocidos["projects"][d.to_string_lossy().as_ref()]["hasTrustDialogAccepted"] != true
        })
}

pub struct Inicio {
    pub texto: String,
    pub plan: bool,
    pub resumir: Option<String>,
}

pub fn abrir(inicio: Inicio) -> Result<(), String> {
    let claude = util::home()?.join(".local/bin/claude");
    let mut cmd = Command::new(&claude);
    cmd.args(["-p", "--verbose", "--include-partial-messages"])
        .args([
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
        ])
        .args(["--permission-prompt-tool", "stdio"])
        // explicit, so a permissive default in settings cannot skip the prompts
        .args([
            "--permission-mode",
            if inicio.plan { "plan" } else { "default" },
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(id) = &inicio.resumir {
        cmd.args(["--resume", id]);
    }
    let home = util::home()?;
    let conocidos = std::fs::read_to_string(home.join(".claude.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let restringido = sin_confianza(&cwd, &home, &conocidos);
    if restringido {
        cmd.args(["--setting-sources", "user", "--strict-mcp-config"]);
    }
    let mut hijo = cmd
        .spawn()
        .map_err(|e| format!("{}: {e}", claude.display()))?;
    let (entrada, salida, mut errores) =
        match (hijo.stdin.take(), hijo.stdout.take(), hijo.stderr.take()) {
            (Some(i), Some(o), Some(e)) => (i, o, e),
            _ => return Err("claude: sin tuberías".into()),
        };

    let (tx, rx) = mpsc::channel();
    let tx_claude = tx.clone();
    std::thread::spawn(move || {
        let err = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = errores.read_to_string(&mut s);
            s
        });
        for linea in BufReader::new(salida).lines().map_while(Result::ok) {
            // unknown or non-JSON lines from a newer version are skipped, not fatal
            if let Ok(v) = serde_json::from_str(&linea)
                && tx_claude.send(Msg::Claude(v)).is_err()
            {
                return;
            }
        }
        let _ = tx_claude.send(Msg::Fin(err.join().unwrap_or_default()));
    });

    let mut chat = Chat {
        hijo,
        entrada,
        bloques: vec![],
        permisos: VecDeque::new(),
        ed: Editor::default(),
        ocupado: false,
        interrumpido: false,
        releyendo: false,
        vivo: true,
        modelo: String::new(),
        modo: if inicio.plan {
            "plan".into()
        } else {
            "default".into()
        },
        sesion: inicio.resumir.clone().unwrap_or_default(),
        tokens: 0,
        uso: uso(),
        ventana: 0,
        carpeta: String::new(),
        rama: String::new(),
        sucios: 0,
        subir: 0,
        bajar_permiso: 0,
        opcion: 0,
        abierto: false,
        ancho: 0,
        pedidos: 0,
        comandos: vec![],
        modelos: vec![],
        menu: 0,
        menu_cerrado: false,
        pregunta: Pregunta::default(),
        historia: vec![],
        en_historia: None,
        inicio_turno: Instant::now(),
        animando: false,
        ultima_tecla: Instant::now(),
        salto: None,
        rechazado: 0,
        fosil: None,
        sin_gato: false,
        boton: None,
    };
    chat.control(json!({"subtype": "initialize"}));
    chat.mirar_git();
    if let Some(id) = &inicio.resumir {
        chat.releer(id);
    }
    if restringido {
        chat.aviso("Carpeta sin confiar: ignoro su configuración (hooks, permisos, MCP). Para confiar en ella, escribe /clasico.");
    }
    if !inicio.texto.is_empty() {
        chat.decir(&inicio.texto);
    }

    let mut clasico = false;
    {
        let _p = Pantalla::abrir("chat")?;
        let _r = Raton::activar();
        std::thread::spawn(move || {
            // poll so the thread stops reading the terminal once the chat is gone
            loop {
                // an idle tick is how the thread notices the chat is gone
                let msg = match event::poll(Duration::from_millis(50)) {
                    Ok(true) => event::read(),
                    Ok(false) => Ok(Event::FocusLost),
                    Err(e) => Err(e),
                };
                let Ok(msg) = msg else { return };
                if tx.send(Msg::Tty(msg)).is_err() {
                    return;
                }
            }
        });
        let mut redibujar = true;
        let mut animado = cuadro();
        'fuera: loop {
            if redibujar {
                chat.dibujar();
                animado = cuadro();
                redibujar = false;
            }
            let Ok(primero) = rx.recv() else { break };
            // drain the queue first: many stream deltas cost a single frame
            for msg in std::iter::once(primero).chain(rx.try_iter().take(500)) {
                match msg {
                    Msg::Claude(v) => chat.recibir(v),
                    Msg::Fin(err) => {
                        chat.vivo = false;
                        chat.ocupado = false;
                        chat.permisos.clear();
                        chat.aviso(format!("claude terminó. {}", err.trim()));
                    }
                    // idle tick: keeps the spinner and the elapsed time moving
                    Msg::Tty(Event::FocusLost)
                        if !((chat.ocupado || chat.animando) && cuadro() != animado) =>
                    {
                        continue;
                    }
                    Msg::Tty(Event::FocusLost) => {}
                    Msg::Tty(Event::Key(k)) if k.kind == KeyEventKind::Press => {
                        if !chat.tecla(k, &mut clasico) {
                            break 'fuera;
                        }
                    }
                    Msg::Tty(Event::Paste(p)) if chat.permisos.is_empty() => chat.ed.pegar(&p),
                    Msg::Tty(Event::Paste(p)) => chat.pregunta.pegar(&p),
                    Msg::Tty(Event::Mouse(m)) => match m.kind {
                        MouseEventKind::ScrollUp => chat.subir += 3,
                        MouseEventKind::ScrollDown => chat.subir = chat.subir.saturating_sub(3),
                        MouseEventKind::Down(MouseButton::Left) => {
                            // mouse cells count from 0, the screen from 1
                            let (f, c) = (m.row as usize + 1, m.column as usize + 1);
                            match chat.boton {
                                Some((bf, bc, n)) if f == bf && (bc..bc + n).contains(&c) => {
                                    chat.sin_gato = true
                                }
                                _ => continue,
                            }
                        }
                        _ => continue,
                    },
                    Msg::Tty(_) => {}
                }
                redibujar = true;
            }
        }
    }
    // closing stdin ends claude; anything still unanswered stays denied
    drop(chat.entrada);
    if clasico {
        let _ = chat.hijo.wait();
        use std::os::unix::process::CommandExt;
        let mut cmd = Command::new(&claude);
        if !chat.sesion.is_empty() {
            cmd.args(["--resume", &chat.sesion]);
        }
        return Err(format!("{}: {}", claude.display(), cmd.exec()));
    }
    let _ = chat.hijo.kill();
    let _ = chat.hijo.wait();
    Ok(())
}

/// `mac claude-chat [--resume ID] [--plan] [texto]`
pub fn run(args: &[String]) -> Result<(), String> {
    let mut inicio = Inicio {
        texto: String::new(),
        plan: false,
        resumir: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--plan" => inicio.plan = true,
            "--resume" => inicio.resumir = it.next().cloned(),
            t => inicio.texto = t.to_string(),
        }
    }
    abrir(inicio)
}

#[cfg(test)]
mod tests {
    use super::{Editor, opcion_inicial, opciones, reglas_de_sesion, sin_confianza};

    #[test]
    fn session_rules_never_reach_disk_or_bypass() {
        let s = serde_json::json!([
            {"type": "addRules", "destination": "localSettings"},
            {"type": "setMode", "mode": "bypassPermissions", "destination": "session"}]);
        let r = reglas_de_sesion(&s);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0]["destination"], "session");
    }

    #[test]
    fn typing_never_preselects_allow() {
        let mut ed = Editor::default();
        assert_eq!(opcion_inicial(&ed), 0);
        ed.pegar("hola");
        let o = opciones(&serde_json::json!([]));
        assert!(!o[opcion_inicial(&ed).min(o.len() - 1)].1);
    }

    #[test]
    fn untrusted_project_config_is_restricted() {
        let home = std::env::temp_dir().join(format!("mac-trust-{}", std::process::id()));
        let repo = home.join("repo");
        std::fs::create_dir_all(repo.join(".claude")).unwrap();
        let ninguno = serde_json::json!({});
        let confiado = serde_json::json!({"projects": {repo.to_string_lossy(): {"hasTrustDialogAccepted": true}}});
        assert!(sin_confianza(&repo, &home, &ninguno));
        assert!(!sin_confianza(&repo, &home, &confiado));
        assert!(!sin_confianza(&home, &home, &ninguno));
        std::fs::remove_dir_all(&home).unwrap();
    }
}
