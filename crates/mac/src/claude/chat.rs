//! Native chat. An installed agent is the engine: `claude` with its stream-json, any other one
//! over ACP through `Puente`. Everything on screen is drawn here. Permissions are asked, never
//! assumed.

use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEventKind,
};
use serde_json::{Value, json};

use super::acp::Puente;
use super::agents::{self, Agente};
use super::art::{arte, cuadro};
use super::attachments::{contenido, rutas};
use super::charts::{epoch, tarjeta};
use super::detect;
use super::edit::{Editor, filas, posiciones};
use super::form::Formulario;
use super::list::{Lista, Paso};
use super::logos::Logos;
use super::native;
use super::panels::{Pregunta, sugerencias, visible};
use super::prefs;
use super::preview::Vista;
use super::sessions;
use super::status::{git, tok};
use super::text::{
    ancho, colorear, detalle, envolver, limpio, markdown, resumen, salida as lineas_salida,
};
use super::ui::{
    ACENTO, BASE, CARD, DIM, GREY, LINEA, Pantalla, ROJO, Raton, TENUE, WHITE, agotado, at, barra,
    caja, cortar, emitir, falta, nivel, pastillas, tam, uso,
};
use crate::util;

#[path = "functions.rs"]
mod functions;
use functions::{Accion, ESFUERZOS, Espera, leer_historial, mencion, tarea, uuid};

/// Why the chat loop ends.
enum Salida {
    Cerrar,
    /// run `mac` again with these arguments, in that folder if there is one
    Otra(Vec<String>, Option<String>),
    /// sign in with this program first, then the same
    Entrar {
        orden: Vec<String>,
        entorno: Vec<(String, String)>,
        luego: Vec<String>,
    },
}

/// Where messages go.
enum Motor {
    Claude(ChildStdin),
    Acp(Arc<Mutex<Conexion>>),
}

struct Conexion {
    puente: Puente,
    /// lines for the agent; None once the chat closes, which closes its input
    entrada: Option<mpsc::Sender<Value>>,
    tx: mpsc::Sender<Msg>,
}

impl Conexion {
    /// Sends out what the translation left ready. false when the chat is gone.
    fn repartir(&mut self) -> bool {
        let (chat, agente) = self.puente.vaciar();
        if let Some(e) = &self.entrada {
            // a closed agent is reported by the end of its output
            agente.into_iter().for_each(|v| drop(e.send(v)));
        }
        chat.into_iter()
            .all(|v| self.tx.send(Msg::Claude(v)).is_ok())
    }
}

/// An answer of the permission box.
struct Respuesta {
    nombre: String,
    permitir: bool,
    /// it also covers what comes later
    sesion: bool,
    /// the agent's own id for it
    id: Option<String>,
}

/// The five permission modes; anything else in settings means asking.
pub const MODOS: [&str; 5] = [
    "default",
    "acceptEdits",
    "plan",
    "bypassPermissions",
    "auto",
];

/// The mode the user chose as default in their own settings.
pub fn modo_inicial() -> String {
    let ajustes = std::fs::read_to_string(sessions::base().join("settings.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .unwrap_or_default();
    let m = ajustes["permissions"]["defaultMode"].as_str().unwrap_or("");
    MODOS
        .iter()
        .find(|x| **x == m)
        .unwrap_or(&MODOS[0])
        .to_string()
}

/// (name, colour) of a mode as shown on screen.
pub fn nombre_modo(modo: &str) -> (&str, &'static str) {
    match modo {
        "default" => ("manual", ACENTO),
        "plan" => ("plan", ACENTO),
        "bypassPermissions" => ("bypass", ROJO),
        "auto" => ("auto", ACENTO),
        otro => (otro, ACENTO),
    }
}

/// Keys pressed right after a permission box appears were meant for the prompt.
const GRACIA: Duration = Duration::from_millis(600);

enum Tipo {
    Usuario,
    Texto,
    Aviso,
    /// text of the chat's own, rendered as markdown
    Nota,
    Pensamiento,
    /// answer of a command the engine ran by itself
    Comando(Value),
    Herramienta {
        id: String,
        salida: Option<(bool, String)>,
        /// (tool, change) for edits
        diff: Option<(String, String)>,
    },
}

struct Bloque {
    tipo: Tipo,
    texto: String,
    /// Wrapped lines; rebuilt only when the block changes or the width does.
    cache: Vec<String>,
    /// of a sent message, to cancel or rewind it
    uuid: String,
    /// sent while Claude was busy and not taken yet
    pendiente: bool,
    /// output so far of a command still running
    parcial: String,
}

impl Bloque {
    fn nuevo(tipo: Tipo, texto: String) -> Self {
        Bloque {
            tipo,
            texto,
            cache: vec![],
            uuid: String::new(),
            pendiente: false,
            parcial: String::new(),
        }
    }

    fn pintar(&self, n: usize, abierto: bool) -> Vec<String> {
        let mut out = vec![String::new()];
        match &self.tipo {
            Tipo::Usuario => {
                for (i, l) in envolver(&self.texto, n - 2).into_iter().enumerate() {
                    let (marca, color) = if self.pendiente {
                        (DIM, GREY)
                    } else {
                        (ACENTO, WHITE)
                    };
                    out.push(format!(
                        "{marca}{}{color}{l}",
                        if i == 0 { "❯ " } else { "  " }
                    ));
                }
                if self.pendiente {
                    out.push(format!("  {DIM}en cola · ↑ para quitarlo"));
                }
            }
            Tipo::Pensamiento if !abierto => return vec![],
            Tipo::Pensamiento => out.extend(
                envolver(&self.texto, n - 4)
                    .into_iter()
                    .map(|x| format!("  {DIM}∴ {x}")),
            ),
            Tipo::Texto | Tipo::Nota => out.extend(
                markdown(&self.texto, n - 2)
                    .into_iter()
                    .map(|x| format!("  {x}")),
            ),
            Tipo::Aviso => out.extend(
                envolver(&self.texto, n - 2)
                    .into_iter()
                    .map(|x| format!("  {GREY}{x}")),
            ),
            Tipo::Comando(m) => out.extend(
                tarjeta(m, &self.texto, n - 2)
                    .into_iter()
                    .map(|x| format!("  {x}")),
            ),
            Tipo::Herramienta { salida, diff, .. } => {
                let (marca, color) = match salida {
                    None => ("○", GREY),
                    Some((true, _)) => ("●", ACENTO),
                    Some((false, _)) => ("✗", ROJO),
                };
                out.push(format!(
                    "  {color}{marca} {GREY}{}",
                    cortar(&self.texto, n - 4)
                ));
                if let Some((herramienta, cambio)) = diff {
                    let lineas = colorear(herramienta, cambio, n - 6);
                    let ver = if abierto { lineas.len() } else { 8 };
                    let quedan = lineas.len().saturating_sub(ver);
                    out.extend(lineas.into_iter().take(ver).map(|l| format!("    {l}")));
                    if quedan > 0 {
                        out.push(format!("    {DIM}… {quedan} líneas más (ctrl+o)"));
                    }
                }
                if salida.is_none() && !self.parcial.is_empty() {
                    let lineas: Vec<&str> = self.parcial.lines().collect();
                    for l in &lineas[lineas.len().saturating_sub(8)..] {
                        out.push(format!("    {DIM}{}", cortar(l, n - 4)));
                    }
                }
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
    respuestas: Vec<Respuesta>,
    desde: Instant,
    /// set when it is an MCP server asking, not a tool
    formulario: Option<Formulario>,
}

struct Chat {
    hijo: Child,
    motor: Motor,
    agente: Agente,
    /// the session is open
    listo: bool,
    /// (id, name) of the modes, for agents other than Claude
    modos: Vec<(String, String)>,
    /// (id, name) of the effort levels
    esfuerzos: Vec<(String, String)>,
    /// (text, setting, value) of what else the agent lets choose
    otras: Vec<(String, String, Value)>,
    bloques: Vec<Bloque>,
    permisos: VecDeque<Permiso>,
    ed: Editor,
    ocupado: bool,
    interrumpido: bool,
    /// what the engine is doing when it is not just working: retrying, compacting
    estado: String,
    /// last time running commands were asked for their output
    sondeo: Instant,
    releyendo: bool,
    vivo: bool,
    modelo: String,
    modo: String,
    sesion: String,
    tokens: u64,
    uso: Vec<(String, i64, i64)>,
    ventana: u64,
    carpeta: String,
    rama: String,
    sucios: usize,
    subir: usize,
    bajar_permiso: usize,
    /// highlighted answer of the permission box
    opcion: usize,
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
    /// when the first message sent the leopard down to the input box
    salto: Option<Instant>,
    /// reset time of a request rejected for lack of plan usage
    rechazado: i64,
    /// last time esc was pressed, to clear the draft on the second
    esc: Option<Instant>,
    /// since when the leopard has been turning to stone
    fosil: Option<Instant>,
    tx: mpsc::Sender<Msg>,
    salida: Option<Salida>,
    esperas: HashMap<String, Espera>,
    lista: Option<Lista<Accion>>,
    /// first line shown by the transcript view, while it is open
    visor: Option<usize>,
    /// (id, text, status) of Claude's checklist
    tareas: Vec<(String, String, String)>,
    ver_tareas: bool,
    /// (task id, description, notify on end, tool call) of what runs on the side
    activas: Vec<(String, String, bool, String)>,
    archivos: Vec<(String, String)>,
    consulta: Option<String>,
    /// effort level, as an index
    nivel: usize,
    sin_pensar: bool,
    vista: Option<Vista>,
    logos: Logos,
    /// second engine, with no conversation, that answers commands while the first one works
    aparte: Option<(Child, ChildStdin)>,
    claude: PathBuf,
    restringido: bool,
    /// (screen row, block) of the conversation as last drawn
    zonas: Vec<(usize, usize)>,
    /// screen rows of the input box
    zona_entrada: (usize, usize),
}

impl Chat {
    fn enviar(&mut self, v: Value) {
        self.vivo &= match &mut self.motor {
            Motor::Claude(e) => writeln!(e, "{v}").and_then(|_| e.flush()).is_ok(),
            Motor::Acp(c) => c.lock().is_ok_and(|mut c| {
                c.puente.del_chat(&v);
                c.repartir()
            }),
        };
    }

    /// Arguments to open this chat again.
    fn mismo(&self) -> Vec<String> {
        let mut a = vec![
            "claude-chat".into(),
            "--agent".into(),
            self.agente.id.clone(),
        ];
        if !self.sesion.is_empty() {
            a.extend(["--resume".into(), self.sesion.clone()]);
        }
        a
    }

    fn control(&mut self, request: Value) {
        self.pedidos += 1;
        let id = format!("mac-{}", self.pedidos);
        self.enviar(json!({"type": "control_request", "request_id": id, "request": request}));
    }

    fn cambiar_modo(&mut self, modo: &str) {
        let anterior = std::mem::replace(&mut self.modo, modo.into());
        self.pedir(
            json!({"subtype": "set_permission_mode", "mode": modo}),
            Espera::Modo(anterior),
        );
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
        let id = uuid();
        let mut bloque = Bloque::nuevo(Tipo::Usuario, limpio(texto));
        bloque.uuid = id.clone();
        bloque.pendiente = self.ocupado;
        self.bloques.push(bloque);
        let (contenido, fuera) = contenido(texto);
        for f in fuera {
            self.aviso(format!(
                "imagen no adjuntada (ilegible o demasiado grande): {f}"
            ));
        }
        let imagenes = contenido.as_array().map_or(0, |a| a.len() - 1);
        if imagenes > 0 {
            self.aviso(format!("{imagenes} imagen(es) adjunta(s)"));
        }
        self.enviar(json!({"type": "user", "uuid": id,
            "message": {"role": "user", "content": contenido}}));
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

    /// A new question is on screen: highlights the answer that can be confirmed.
    fn preparar_permiso(&mut self) {
        // one that lasts beyond this request is never the one highlighted
        let dura = |p: &Permiso| p.respuestas.first().is_some_and(|r| r.sesion);
        self.opcion = if self.permisos.front().is_some_and(dura) {
            usize::MAX
        } else {
            opcion_inicial(&self.ed)
        };
    }

    /// Gives the first answer of this kind the agent offers.
    fn elegir_respuesta(&mut self, permitir: bool, sesion: bool) {
        let es = |r: &Respuesta| r.permitir == permitir && r.sesion == sesion;
        let hay = self.permisos.front().map(|p| &p.respuestas);
        if let Some(i) = hay.and_then(|r| r.iter().position(es)) {
            self.responder_con(i);
        }
    }

    fn responder_con(&mut self, i: usize) {
        let r = &self.permisos[0].respuestas[i];
        let (permitir, sesion, id) = (r.permitir, r.sesion, r.id.clone());
        self.contestar(permitir, sesion, None, id);
    }

    fn responder(&mut self, permitir: bool, sesion: bool, entrada: Option<Value>) {
        self.contestar(permitir, sesion, entrada, None);
    }

    /// Answers the oldest request. `sesion` also applies Claude Code's suggested rules, never to disk.
    fn contestar(
        &mut self,
        permitir: bool,
        sesion: bool,
        entrada: Option<Value>,
        opcion: Option<String>,
    ) {
        let Some(p) = self.permisos.pop_front() else {
            return;
        };
        let mut r = if p.formulario.is_some() {
            match entrada {
                Some(datos) if permitir => json!({"action": "accept", "content": datos}),
                _ => json!({"action": "decline"}),
            }
        } else if permitir {
            json!({"behavior": "allow", "updatedInput": entrada.unwrap_or(p.entrada)})
        } else {
            json!({"behavior": "deny", "message": "User denied"})
        };
        if permitir && sesion {
            r["updatedPermissions"] = Value::Array(reglas_de_sesion(&p.sugerencias));
        }
        if let Some(o) = opcion {
            r["option"] = json!(o);
        }
        self.enviar(json!({"type": "control_response",
            "response": {"subtype": "success", "request_id": p.id, "response": r}}));
        self.bajar_permiso = 0;
        self.preparar_permiso();
        self.pregunta = Pregunta::default();
        if let Some(sig) = self.permisos.front_mut() {
            sig.desde = Instant::now();
        }
    }

    fn recibir(&mut self, m: Value) {
        let principal = m["parent_tool_use_id"].is_null();
        if matches!(
            m["type"].as_str(),
            Some("stream_event" | "assistant" | "result")
        ) && principal
        {
            self.estado.clear();
        }
        match m["type"].as_str().unwrap_or("") {
            "system" if m["subtype"] == "api_retry" => self.estado = reintento(&m),
            "system" if m["subtype"] == "compact_boundary" => {
                let c = &m["compact_metadata"];
                let antes = tok(c["pre_tokens"].as_u64().unwrap_or(0));
                let despues = c["post_tokens"]
                    .as_u64()
                    .map_or_else(String::new, |t| format!(" → {}", tok(t)));
                self.aviso(format!("conversación compactada: {antes}{despues} tokens"));
            }
            "tool_progress" => {
                let r = &m["subagent_retry"];
                if r.is_object() {
                    self.estado = reintento(r);
                }
            }
            "system" if m["subtype"] == "init" => {
                self.modelo = m["model"].as_str().unwrap_or("").replace("claude-", "");
                self.modo = m["permissionMode"].as_str().unwrap_or("").into();
                self.sesion = m["session_id"].as_str().unwrap_or("").into();
                detect::marcar(&self.sesion);
            }
            "system"
                if m["subtype"]
                    .as_str()
                    .is_some_and(|s| s.starts_with("task_")) =>
            {
                self.tarea_del_motor(&m)
            }
            "system" if m["subtype"] == "status" => {
                if m["status"] == "compacting" {
                    self.estado = "compactando la conversación".into();
                } else if m["status"].is_null() {
                    self.estado.clear();
                }
                if m["compact_result"] == "failed" {
                    let e = m["compact_error"].as_str().unwrap_or("sin detalle");
                    self.aviso(format!("no se pudo compactar: {e}"));
                }
                if let Some(modo) = m["permissionMode"].as_str() {
                    self.modo = modo.into();
                }
            }
            "stream_event" if principal => {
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
                    if c["type"] == "thinking"
                        && let Some(t) = c["thinking"].as_str().filter(|t| !t.is_empty())
                    {
                        self.bloques
                            .push(Bloque::nuevo(Tipo::Pensamiento, limpio(t)));
                    }
                    if c["type"] == "tool_use" {
                        let nombre = c["name"].as_str().unwrap_or("?");
                        let id = c["id"].as_str().unwrap_or("").to_string();
                        let sangria = if principal { "" } else { "↳ " };
                        let texto = format!("{sangria}{}", resumen(nombre, &c["input"]));
                        tarea(&mut self.tareas, nombre, &c["input"]);
                        let diff = matches!(nombre, "Edit" | "Write").then(|| {
                            let t = detalle(nombre, &c["input"]);
                            // the first line is the path, already in the title
                            let t = t.split_once('\n').map_or("", |p| p.1);
                            (nombre.to_string(), t.to_string())
                        });
                        let salida = None;
                        self.bloques
                            .push(Bloque::nuevo(Tipo::Herramienta { id, salida, diff }, texto));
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
            // the engine took a message we sent
            "user" if m["isReplay"] == true && !self.releyendo => {
                let id = m["uuid"].as_str().unwrap_or("");
                if let Some(i) = self
                    .bloques
                    .iter()
                    .position(|b| b.pendiente && b.uuid == id)
                {
                    // it moves to where Claude takes it up
                    let mut b = self.bloques.remove(i);
                    b.pendiente = false;
                    b.cache.clear();
                    self.bloques.push(b);
                }
                if !self.agente.es_claude() {
                    // it may have waited for the sign-in
                    (self.ocupado, self.inicio_turno) = (true, Instant::now());
                }
            }
            "user" => {
                let antes = self.bloques.len();
                if let Some(t) = m["message"]["content"].as_str() {
                    // tags and markers are Claude Code bookkeeping, not something the user typed
                    if self.releyendo && !t.starts_with('<') && !t.starts_with("[Request") {
                        self.bloques.push(Bloque::nuevo(Tipo::Usuario, limpio(t)));
                    }
                }
                for c in m["message"]["content"].as_array().into_iter().flatten() {
                    // a message sent with images is stored as blocks
                    if self.releyendo
                        && c["type"] == "text"
                        && let Some(t) = c["text"].as_str()
                        && !t.starts_with('<')
                        && !t.starts_with("[Request")
                    {
                        self.bloques.push(Bloque::nuevo(Tipo::Usuario, limpio(t)));
                    }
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
                        if let Tipo::Herramienta { id, salida, .. } = &mut b.tipo
                            && c["tool_use_id"] == id.as_str()
                        {
                            *salida = Some((ok, limpio(&texto)));
                            b.cache.clear();
                            break;
                        }
                    }
                }
                if self.releyendo {
                    for b in &mut self.bloques[antes..] {
                        b.uuid = m["uuid"].as_str().unwrap_or("").into();
                    }
                }
            }
            "control_request" => {
                let id = m["request_id"].as_str().unwrap_or("").to_string();
                let r = &m["request"];
                if r["subtype"] == "can_use_tool" {
                    let primero = self.permisos.is_empty();
                    self.permisos.push_back(Permiso {
                        id,
                        respuestas: respuestas(r),
                        herramienta: limpio(r["tool_name"].as_str().unwrap_or("?")),
                        entrada: r["input"].clone(),
                        sugerencias: r["permission_suggestions"].clone(),
                        desde: Instant::now(),
                        formulario: None,
                    });
                    if primero {
                        self.preparar_permiso();
                    }
                } else if r["subtype"] == "elicitation" {
                    self.permisos.push_back(Permiso {
                        id,
                        herramienta: String::new(),
                        entrada: Value::Null,
                        sugerencias: Value::Null,
                        respuestas: vec![],
                        desde: Instant::now(),
                        formulario: Some(Formulario::nuevo(r)),
                    });
                } else {
                    self.enviar(json!({"type": "control_response",
                        "response": {"subtype": "error", "request_id": id, "error": "unsupported"}}));
                }
            }
            "control_cancel_request" => self.permisos.retain(|p| m["request_id"] != p.id.as_str()),
            "control_response" => self.respuesta(&m),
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
            "rate_limit_event" => {
                let info = &m["rate_limit_info"];
                self.rechazado = match info["status"].as_str() {
                    Some("rejected") => info["resetsAt"].as_i64().unwrap_or(0),
                    _ => 0,
                };
                self.guardar_uso(&info["unifiedWindows"]);
            }
            "result" => {
                self.listo = true;
                // queued messages start the next turn by themselves
                self.ocupado = self.bloques.iter().any(|b| b.pendiente);
                self.mirar_git();
                self.pedir(
                    json!({"subtype": "get_usage", "skip_behaviors": true}),
                    Espera::Uso,
                );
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
            otro if otro.starts_with("acp_") => self.recibir_acp(&m),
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

    /// Agent, model, mode and project, in boxes like the one of the shell prompt.
    fn etiquetas(&mut self, out: &mut String, fila: usize, x: usize, w: usize) {
        let id = &self.agente.id;
        let logo = self.logos.lineas(id, agents::tinte(id), 1);
        let logo = logo.map_or_else(String::new, |l| l.concat() + CARD + " ");
        let (nombre, color) = self.modo_visible();
        let nombre = cortar(nombre, 24);
        let modelo = cortar(&self.modelo, w / 3);
        let agente = &self.agente.nombre;
        let n = agente.chars().count() + if logo.is_empty() { 0 } else { 3 };
        let sucios = if self.sucios > 0 {
            format!(" ●{}", self.sucios)
        } else {
            String::new()
        };
        let rama = format!("  {}", self.rama);
        let rama = format!("{}{sucios}", rama.trim_end());
        let carpeta = &self.carpeta;
        let textos = [
            (format!("{logo}{CARD}{WHITE}{agente}"), n),
            (format!("{GREY}{modelo}"), modelo.chars().count()),
            (format!("{color}{nombre}"), nombre.chars().count()),
            (
                format!("\x1b[1m{WHITE}{carpeta}\x1b[22m{GREY}{rama}"),
                carpeta.chars().count() + rama.chars().count(),
            ),
        ];
        pastillas(out, fila, x, w, &textos);
    }

    /// Context and plan usage.
    fn consumo(&self, out: &mut String, fila: usize, x: usize, w: usize) {
        let ventana = if self.ventana > 0 {
            format!("/{}", tok(self.ventana))
        } else {
            String::new()
        };
        let contexto = format!("contexto {}{ventana}", tok(self.tokens));
        at(out, fila, x + 2, &format!("{DIM}{contexto}"));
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
        at(out, fila, x + w - ancho - 2, &planes);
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
        if let Some(pos) = self.visor {
            if self.permisos.is_empty() {
                return self.dibujar_visor(pos);
            }
            // a question needs the normal screen
            self.visor = None;
        }
        let (cols, rows) = tam();
        let w = cols.saturating_sub(4).clamp(20, 88);
        let x = cols.saturating_sub(w) / 2 + 1;
        if self.ancho != w {
            self.ancho = w;
            self.bloques.iter_mut().for_each(|b| b.cache.clear());
        }
        let tw = w - 6;
        let (lineas, fila_cursor, col_cursor) = filas(&self.ed.t, self.ed.cur, tw);
        let primera = fila_cursor.saturating_sub(5);
        let visibles = &lineas[primera..(primera + 6).min(lineas.len())];
        // a blank line and the boxes go below the text
        let alto_entrada = visibles.len() + 4;

        // (title, lines, footer, line to keep visible, answers)
        let permiso = self.permisos.front().map(|p| {
            if let Some(f) = &p.formulario {
                let (titulo, lineas, foco) = f.lineas(w - 4);
                (
                    titulo,
                    lineas,
                    "↑↓ elegir · ↵ siguiente · esc rechazar",
                    Some(foco),
                    vec![],
                )
            } else if p.herramienta == "AskUserQuestion" {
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
                    p.respuestas.iter().map(|r| r.nombre.clone()).collect(),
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
        let lista = self
            .lista
            .as_ref()
            .filter(|_| permiso.is_none())
            .map(|l| (l.titulo.clone(), l.lineas((rows / 2).min(12), w - 4)));
        let panel = if permiso.is_none() && lista.is_none() {
            self.panel(w)
        } else {
            vec![]
        };
        let abajo = if alto_permiso > 0 {
            alto_permiso
        } else if let Some(l) = &lista {
            l.1.len() + 2
        } else {
            alto_entrada + panel.len()
        };
        let margen = usize::from(rows > 20);
        // one blank line keeps the conversation off the input box
        // the boxes stay in sight when something takes the place of the input
        let fuera = usize::from(alto_permiso > 0 || lista.is_some());
        let alto = rows.saturating_sub(abajo + 1 + fuera + margen + 1);

        for b in &mut self.bloques {
            if b.cache.is_empty() {
                b.cache = b.pintar(w, false);
            }
        }
        let total: usize = self.bloques.iter().map(|b| b.cache.len()).sum();
        self.subir = self.subir.min(total.saturating_sub(alto));
        let desde = total.saturating_sub(alto + self.subir);
        let mut vista = self
            .bloques
            .iter()
            .enumerate()
            .flat_map(|(n, b)| b.cache.iter().map(move |l| (n, l)))
            .skip(desde);
        self.zonas.clear();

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
            let mut linea = "";
            if i >= hueco_arriba
                && let Some((n, l)) = vista.next()
            {
                self.zonas.push((1 + i, n));
                linea = l;
            }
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
        self.animando = !dibujo.is_empty();
        if !dibujo.is_empty() {
            let r = 1 + (hueco_arriba.saturating_sub(dibujo.len() + 2)) / 2;
            for (i, (ancho, linea)) in dibujo.iter().enumerate() {
                at(&mut out, r + i, cols.saturating_sub(*ancho) / 2 + 1, linea);
            }
            let ayuda = fin.map_or_else(
                || "↵ enviar  ·  / comandos  ·  tab modo  ·  ? atajos".to_string(),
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
        if fuera > 0 {
            self.etiquetas(&mut out, arriba + abajo, x + 1, w - 2);
        }
        self.consumo(&mut out, arriba + abajo + fuera, x, w);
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
                LINEA,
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
            for (i, nombre) in respuestas.iter().enumerate() {
                let marca = if i == elegida {
                    format!("{ACENTO}❯ {WHITE}")
                } else {
                    format!("  {GREY}")
                };
                at(
                    &mut out,
                    arriba + 2 + hueco + i,
                    x + 2,
                    &format!("{marca}{}", cortar(nombre, w - 6)),
                );
            }
        } else if let Some((titulo, lineas)) = lista {
            caja(
                &mut out,
                arriba,
                x,
                w,
                abajo,
                &titulo,
                "↑↓ elegir · ↵ confirmar · esc cerrar",
                LINEA,
            );
            for (i, l) in lineas.iter().enumerate() {
                at(&mut out, arriba + 1 + i, x + 2, l);
            }
        } else {
            for (i, l) in panel.iter().enumerate() {
                at(&mut out, arriba + i, x + 2, l);
            }
            let arriba = arriba + panel.len();
            self.zona_entrada = (arriba, arriba + alto_entrada);
            let pie = if !self.vivo {
                format!("{} se cerró · ctrl+c salir", self.agente.nombre)
            } else if self.ocupado {
                let t = self.inicio_turno.elapsed();
                let giro = ["·", "✢", "✳", "✶", "✻", "✽", "✻", "✶", "✳", "✢"]
                    [(t.as_millis() / 120 % 10) as usize];
                let que = if self.estado.is_empty() {
                    "trabajando"
                } else {
                    &self.estado
                };
                format!("{giro} {que} {}s · esc interrumpir", t.as_secs())
            } else if !self.listo {
                format!("conectando con {}…", self.agente.nombre)
            } else if self.subir > 0 {
                format!("↓ {} líneas más · pgdn", self.subir)
            } else {
                String::new()
            };
            let borde = if self.ocupado { TENUE } else { LINEA };
            let pie = match (self.ed.vim && self.ed.normal, pie.is_empty()) {
                (false, _) => pie,
                (true, true) => "-- NORMAL --".to_string(),
                (true, false) => format!("-- NORMAL --  {pie}"),
            };
            caja(&mut out, arriba, x, w, alto_entrada, "", &pie, borde);
            self.etiquetas(&mut out, arriba + alto_entrada - 2, x + 2, w - 4);
            for (i, l) in visibles.iter().enumerate() {
                let marca = if i + primera == 0 { "❯ " } else { "  " };
                at(
                    &mut out,
                    arriba + 1 + i,
                    x + 2,
                    &format!("{ACENTO}{marca}{WHITE}{l}"),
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
                            (ACENTO, "❯ ")
                        } else {
                            (GREY, "  ")
                        };
                        let nombre = cortar(&visible(nombre), w - 8);
                        let resto = w.saturating_sub(ancho(&nombre) + 10);
                        at(
                            &mut out,
                            y + 1 + i,
                            x + 2,
                            &format!("{color}{flecha}{nombre}  {DIM}{}", cortar(desc, resto)),
                        );
                    }
                }
            }
            let f = fila_cursor - primera;
            if let Some(v) = &mut self.vista {
                v.pintar(&mut out, cols);
            }
            out.push_str(&format!(
                "\x1b[{};{}H\x1b[?25h",
                arriba + 1 + f,
                x + 4 + col_cursor
            ));
        }
        // the pictures first: the cells of this frame already show them
        emitir(&(self.logos.enviar() + &out));
    }

    /// Shows the picture named under the pointer. true when the screen changes.
    fn senalar(&mut self, fila: usize) -> bool {
        let (a, b) = self.zona_entrada;
        let texto = if (a..b).contains(&fila) {
            self.ed.texto()
        } else {
            self.zonas
                .iter()
                .find(|z| z.0 == fila)
                .and_then(|z| self.bloques.get(z.1))
                .map_or_else(String::new, |b| b.texto.clone())
        };
        let ruta = rutas(&texto).into_iter().next().map(|r| r.0);
        if ruta == self.vista.as_ref().map(|v| v.ruta.clone()) {
            return false;
        }
        self.vista = ruta.and_then(|r| Vista::cargar(&r));
        true
    }

    /// Records the key; the loop ends once `salida` is set.
    fn tecla(&mut self, k: KeyEvent) {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let alt = k.modifiers.contains(KeyModifiers::ALT);
        let shift = k.modifiers.contains(KeyModifiers::SHIFT);
        if ctrl && k.code == KeyCode::Char('c') {
            if self.visor.is_some() {
                self.tecla_visor(k);
            } else if !self.ocupado || !self.vivo {
                self.salida = Some(Salida::Cerrar);
            } else {
                self.interrumpir();
            }
            return;
        }
        if self.visor.is_some() {
            return self.tecla_visor(k);
        }
        if self.permisos.is_empty()
            && let Some(l) = &mut self.lista
        {
            match l.tecla(k) {
                Paso::Sigue => {}
                Paso::Cierra => self.lista = None,
                Paso::Elige(a) => {
                    self.lista = None;
                    self.hacer(a);
                }
            }
            return;
        }
        let doble_esc = k.code == KeyCode::Esc
            && self
                .esc
                .replace(Instant::now())
                .is_some_and(|t| t.elapsed() < Duration::from_millis(800));
        match k.code {
            // a long command scrolls inside its box
            KeyCode::PageUp if !self.permisos.is_empty() => {
                self.bajar_permiso = self.bajar_permiso.saturating_sub(5)
            }
            KeyCode::PageDown if !self.permisos.is_empty() => self.bajar_permiso += 5,
            KeyCode::PageUp => self.subir += tam().1 / 2,
            KeyCode::PageDown => self.subir = self.subir.saturating_sub(tam().1 / 2),
            KeyCode::Char('o') if ctrl && self.permisos.is_empty() => self.visor = Some(usize::MAX),
            // the mode can change while a question is open
            KeyCode::Tab | KeyCode::BackTab
                if self.permisos.front().is_some_and(|p| {
                    p.formulario.is_none() && p.herramienta != "AskUserQuestion"
                }) =>
            {
                self.rotar_modo();
            }
            _ if self
                .permisos
                .front()
                .is_some_and(|p| p.formulario.is_some()) =>
            {
                if k.code == KeyCode::Esc {
                    self.responder(false, false, None);
                } else if let Some(p) = self.permisos.front_mut()
                    && p.desde.elapsed() >= GRACIA
                    && let Some(datos) = p.formulario.as_mut().and_then(|f| f.tecla(k))
                {
                    self.responder(true, false, Some(datos));
                }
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
                    return;
                }
                let elegida = self.opcion.min(p.respuestas.len() - 1);
                match k.code {
                    KeyCode::Enter if listo => self.responder_con(elegida),
                    KeyCode::Char('s' | 'S') if listo && !ctrl => {
                        self.elegir_respuesta(true, false)
                    }
                    KeyCode::Char('t' | 'T') if listo && !ctrl => self.elegir_respuesta(true, true),
                    KeyCode::Char('n' | 'N') | KeyCode::Esc => self.responder(false, false, None),
                    KeyCode::Up => self.opcion = elegida.saturating_sub(1),
                    KeyCode::Down => self.opcion = elegida + 1,
                    _ => {}
                }
            }
            // vim takes esc to leave insert mode, and letters while in normal mode
            KeyCode::Esc
                if self.ed.vim
                    && !self.ed.normal
                    && !self.ocupado
                    && self.menu_abierto().is_empty() =>
            {
                self.ed.tecla(k, self.ancho.saturating_sub(6).max(1));
            }
            KeyCode::Char(_) if self.ed.normal && !ctrl && !alt => {
                self.ed.tecla(k, self.ancho.saturating_sub(6).max(1));
            }
            KeyCode::Up if !self.menu_abierto().is_empty() => {
                self.menu = self.menu.saturating_sub(1)
            }
            KeyCode::Down if !self.menu_abierto().is_empty() => self.menu += 1,
            KeyCode::Esc if !self.menu_abierto().is_empty() => self.menu_cerrado = true,
            KeyCode::Tab if !self.menu_abierto().is_empty() => self.completar(),
            KeyCode::Up if self.ed.t.is_empty() && self.sacar_de_cola() => {}
            KeyCode::Up if shift => self.esfuerzo(1),
            KeyCode::Down if shift => self.esfuerzo(-1),
            KeyCode::Char('p') if alt => self.elegir_modelo(),
            KeyCode::Char('t') if alt => self.pensamiento(),
            KeyCode::Char('t') if ctrl => self.ver_tareas = !self.ver_tareas,
            KeyCode::Char('r') if ctrl => self.buscar_historial(),
            KeyCode::Char('b') if ctrl => self.a_segundo_plano(),
            KeyCode::Char('?') if self.ed.t.is_empty() => self.ayuda(),
            KeyCode::Up
                if posiciones(&self.ed.t, self.ancho.saturating_sub(6))[self.ed.cur].0 == 0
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
            KeyCode::Esc if doble_esc && !self.ed.t.is_empty() => {
                // up brings the draft back
                self.historia.push(self.ed.texto());
                self.ed.limpiar();
                self.en_historia = None;
            }
            KeyCode::Esc if doble_esc && !self.ocupado => self.elegir_punto(),
            KeyCode::Char('d') if ctrl && self.ed.t.is_empty() => {
                self.salida = Some(Salida::Cerrar);
            }
            KeyCode::Char('l') if ctrl => emitir("\x1b[2J"),
            KeyCode::Char('g') if ctrl => {
                if let Some(t) = self.editar(&self.ed.texto()) {
                    self.ed.limpiar();
                    self.ed.pegar(t.trim_end());
                }
            }
            KeyCode::Tab | KeyCode::BackTab => self.rotar_modo(),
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
                    return;
                }
                self.ed.limpiar();
                self.historia.push(texto.clone());
                self.recordar_en_disco(&texto);
                self.en_historia = None;
                if let Some(orden) = texto.strip_prefix('!') {
                    self.comando(orden.trim());
                } else if !self.orden(&texto) {
                    self.decir(&texto);
                }
                if texto == "/clear" {
                    self.bloques.clear();
                    self.tareas.clear();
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
                self.buscar_archivos();
                // ready before Enter, so the first command is instant too
                if self.ed.t.first() == Some(&'/') && self.agente.es_claude() {
                    self.lanzar_aparte();
                }
            }
        }
    }

    /// How far the leopard has turned to stone, from 0 to 1.
    fn piedra(&self) -> f32 {
        self.fosil
            .map_or(0.0, |t| (t.elapsed().as_secs_f32() / 3.0).clamp(0.02, 1.0))
    }

    fn menu_abierto(&self) -> Vec<(String, String)> {
        if self.menu_cerrado || self.en_historia.is_some() {
            return vec![];
        }
        if mencion(&self.ed.t, self.ed.cur).is_some() {
            return self.archivos.clone();
        }
        let texto: String = self.ed.t.iter().collect();
        sugerencias(&texto, &self.comandos, &self.modelos, &self.agente.id)
    }

    fn completar(&mut self) {
        let menu = self.menu_abierto();
        let Some((elegido, _)) = menu.get(self.menu.min(menu.len().saturating_sub(1))) else {
            return;
        };
        if let Some((inicio, _)) = mencion(&self.ed.t, self.ed.cur) {
            let elegido: Vec<char> = format!("{elegido} ").chars().collect();
            let fin = inicio + elegido.len();
            self.ed.t.splice(inicio..self.ed.cur, elegido);
            self.ed.cur = fin;
            self.menu = 0;
            return;
        }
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
    /// from the engine that only runs commands
    Aparte(Value),
    Fin(String),
    Tty(Event),
    Shell(String, String, bool),
}

/// What the spinner says while a request is being tried again.
fn reintento(m: &Value) -> String {
    let n = |k: &str| m[k].as_u64().unwrap_or(0);
    let error = m["error_status"]
        .as_u64()
        .map_or_else(String::new, |e| format!(" · error {e}"));
    format!(
        "reintentando {}/{} en {}s{error}",
        n("attempt"),
        n("max_retries"),
        n("retry_delay_ms").div_ceil(1000)
    )
}

/// Same Tab order as Claude Code's Shift+Tab.
pub fn siguiente_modo(modo: &str) -> &'static str {
    match modo {
        "default" => "acceptEdits",
        "acceptEdits" => "plan",
        "plan" => "bypassPermissions",
        "bypassPermissions" => "auto",
        _ => "default",
    }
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

/// Answers to a permission request: the agent's own ones if it names them. The last one is
/// always a refusal.
fn respuestas(r: &Value) -> Vec<Respuesta> {
    let nuestra = |nombre: &str, permitir, sesion| Respuesta {
        nombre: nombre.into(),
        permitir,
        sesion,
        id: None,
    };
    let mut o: Vec<Respuesta> = r["options"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|o| {
            let tipo = o["kind"].as_str().unwrap_or("");
            Respuesta {
                nombre: limpio(o["name"].as_str().unwrap_or("?")).replace('\n', " "),
                permitir: tipo.starts_with("allow"),
                sesion: tipo.ends_with("always"),
                id: o["id"].as_str().map(String::from),
            }
        })
        .collect();
    if o.is_empty() {
        o.push(nuestra("Permitir", true, false));
        if !reglas_de_sesion(&r["permission_suggestions"]).is_empty() {
            o.push(nuestra("Permitir toda la sesión", true, true));
        }
    }
    if o.last().is_none_or(|r| r.permitir) {
        o.push(nuestra("Denegar", false, false));
    }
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
    pub agente: String,
    /// choose the account first
    pub entrar: bool,
    pub texto: String,
    pub modo: String,
    pub resumir: Option<String>,
}

pub fn abrir(inicio: Inicio) -> Result<(), String> {
    let agente = agents::uno(&inicio.agente)?;
    if let Err(e) = prefs::usar(&agente.id) {
        eprintln!("mac: no se pudo recordar el agente: {e}");
    }
    if agente.id == agents::FREEBUFF {
        return agents::freebuff(&agente, inicio.resumir.as_deref(), inicio.entrar);
    }
    if !agente.es_claude() {
        return abrir_acp(inicio, agente);
    }
    if inicio.entrar {
        agents::entrar(&claude_auth(&agente)?, &[])?;
    }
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
        // the user's own default, never one a project brought along
        .args(["--permission-mode", &inicio.modo])
        // makes /bypass selectable later without starting in it
        .arg("--allow-dangerously-skip-permissions")
        // echoes tell when a queued message is taken
        .arg("--replay-user-messages")
        .env("CLAUDE_CODE_ENABLE_SDK_FILE_CHECKPOINTING", "1")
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
    let motor = Motor::Claude(entrada);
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

    let mut chat = nuevo(hijo, motor, agente, &inicio, tx.clone());
    chat.claude = claude;
    chat.restringido = restringido;
    chat.listo = true;
    chat.control(json!({"subtype": "initialize"}));
    chat.mirar_git();
    if let Some(id) = &inicio.resumir {
        // Claude only says it with the first turn, and the chat may be left before
        chat.sesion.clone_from(id);
        chat.releer(id);
    }
    if restringido {
        chat.aviso("Carpeta sin confiar: ignoro su configuración (hooks, permisos, MCP). Para confiar en ella, ejecuta claude una vez en una terminal.");
    }
    conversar(chat, inicio, tx, rx)
}

fn claude_auth(a: &Agente) -> Result<Vec<String>, String> {
    let programa = a.programa.first().ok_or("claude no está instalado")?;
    Ok(vec![programa.clone(), "auth".into(), "login".into()])
}

/// Opens the chat with an agent that speaks ACP.
fn abrir_acp(inicio: Inicio, agente: Agente) -> Result<(), String> {
    if let agents::Origen::Falta(e) = &agente.origen {
        return Err(format!("{}: {e}", agente.nombre));
    }
    if !agente.listo() {
        return Err(format!(
            "{} no está instalado; ábrelo una vez desde `mac agents`",
            agente.nombre
        ));
    }
    let orden = agente.orden();
    let mut hijo = Command::new(&orden[0])
        .args(&orden[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}: {e}", orden[0]))?;
    let (Some(mut entrada), Some(salida), Some(mut errores)) =
        (hijo.stdin.take(), hijo.stdout.take(), hijo.stderr.take())
    else {
        return Err(format!("{}: sin tuberías", orden[0]));
    };
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let (tx, rx) = mpsc::channel();
    let (al_agente, por_enviar) = mpsc::channel::<Value>();
    // writes on its own, so a busy agent never stops the screen
    std::thread::spawn(move || {
        for v in por_enviar {
            if writeln!(entrada, "{v}")
                .and_then(|_| entrada.flush())
                .is_err()
            {
                return;
            }
        }
    });
    let mut conexion = Conexion {
        puente: Puente::nuevo(
            &agente.nombre,
            &cwd.to_string_lossy(),
            inicio.resumir.as_deref().unwrap_or(""),
            inicio.entrar,
        ),
        entrada: Some(al_agente),
        tx: tx.clone(),
    };
    conexion.repartir();
    let conexion = Arc::new(Mutex::new(conexion));
    let lector = conexion.clone();
    let tx_fin = tx.clone();
    std::thread::spawn(move || {
        let err = std::thread::spawn(move || {
            let mut s = vec![];
            let _ = errores.read_to_end(&mut s);
            String::from_utf8_lossy(&s).into_owned()
        });
        for linea in BufReader::new(salida).lines().map_while(Result::ok) {
            // some agents also print notices there
            let Ok(v) = serde_json::from_str(&linea) else {
                continue;
            };
            let sigue = lector.lock().is_ok_and(|mut c| {
                c.puente.del_agente(&v);
                c.repartir()
            });
            if !sigue {
                return;
            }
        }
        // the chat may already be closed
        let _ = tx_fin.send(Msg::Fin(err.join().unwrap_or_default()));
    });
    let mut chat = nuevo(hijo, Motor::Acp(conexion), agente, &inicio, tx.clone());
    chat.mirar_git();
    conversar(chat, inicio, tx, rx)
}

fn nuevo(
    hijo: Child,
    motor: Motor,
    agente: Agente,
    inicio: &Inicio,
    tx: mpsc::Sender<Msg>,
) -> Chat {
    let propio = agente.es_claude();
    Chat {
        hijo,
        motor,
        listo: false,
        modos: vec![],
        esfuerzos: if propio {
            ESFUERZOS.map(|e| (e.to_string(), e.to_string())).into()
        } else {
            vec![]
        },
        otras: vec![],
        bloques: vec![],
        permisos: VecDeque::new(),
        ed: Editor::con_vim(prefs::cargar()),
        ocupado: false,
        interrumpido: false,
        estado: String::new(),
        sondeo: Instant::now(),
        releyendo: false,
        vivo: true,
        modelo: String::new(),
        modo: if propio {
            inicio.modo.clone()
        } else {
            String::new()
        },
        sesion: inicio.resumir.clone().unwrap_or_default(),
        tokens: 0,
        uso: if propio { uso() } else { vec![] },
        ventana: 0,
        carpeta: String::new(),
        rama: String::new(),
        sucios: 0,
        subir: 0,
        bajar_permiso: 0,
        opcion: 0,
        ancho: 0,
        pedidos: 0,
        comandos: vec![],
        modelos: vec![],
        menu: 0,
        menu_cerrado: false,
        pregunta: Pregunta::default(),
        historia: leer_historial(propio),
        en_historia: None,
        inicio_turno: Instant::now(),
        animando: false,
        salto: None,
        rechazado: 0,
        fosil: None,
        esc: None,
        tx,
        salida: None,
        esperas: HashMap::new(),
        lista: None,
        visor: None,
        tareas: vec![],
        ver_tareas: true,
        activas: vec![],
        archivos: vec![],
        consulta: None,
        nivel: 1,
        aparte: None,
        claude: PathBuf::new(),
        restringido: false,
        agente,
        sin_pensar: false,
        vista: None,
        logos: Logos::nuevos(),
        zonas: vec![],
        zona_entrada: (0, 0),
    }
}

/// Draws the chat and moves messages until it is closed.
fn conversar(
    mut chat: Chat,
    inicio: Inicio,
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
) -> Result<(), String> {
    if !inicio.texto.is_empty() {
        chat.decir(&inicio.texto);
    }
    let teclado = {
        let _p = Pantalla::abrir("chat")?;
        let raton = Raton::activar();
        raton.seguir();
        let teclado = std::thread::spawn(move || {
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
                chat.sondear();
                match msg {
                    Msg::Claude(v) => chat.recibir(v),
                    Msg::Aparte(v) => chat.recibir_aparte(v),
                    Msg::Fin(err) => {
                        chat.vivo = false;
                        chat.ocupado = false;
                        chat.permisos.clear();
                        // what an agent prints last is what stopped it
                        let lineas: Vec<&str> = err.trim().lines().collect();
                        let ultimas = lineas[lineas.len().saturating_sub(6)..].join("\n");
                        chat.aviso(format!("{} terminó. {ultimas}", chat.agente.nombre));
                    }
                    // idle tick: keeps the spinner and the elapsed time moving
                    Msg::Tty(Event::FocusLost)
                        if !((chat.ocupado || chat.animando) && cuadro() != animado) =>
                    {
                        continue;
                    }
                    Msg::Tty(Event::FocusLost) => {}
                    Msg::Tty(Event::Key(k)) if k.kind == KeyEventKind::Press => {
                        chat.tecla(k);
                        if chat.salida.is_some() {
                            break 'fuera;
                        }
                    }
                    Msg::Tty(Event::Paste(p)) if chat.permisos.is_empty() => chat.ed.pegar(&p),
                    Msg::Tty(Event::Paste(p)) => {
                        match chat
                            .permisos
                            .front_mut()
                            .and_then(|p| p.formulario.as_mut())
                        {
                            Some(f) => f.pegar(&p),
                            None => chat.pregunta.pegar(&p),
                        }
                    }
                    Msg::Shell(orden, salida, ok) => chat.comando_hecho(&orden, &salida, ok),
                    Msg::Tty(Event::Mouse(m)) => match m.kind {
                        MouseEventKind::ScrollUp if chat.visor.is_some() => {
                            chat.visor = chat.visor.map(|p| p.saturating_sub(3));
                        }
                        MouseEventKind::ScrollDown if chat.visor.is_some() => {
                            chat.visor = chat.visor.map(|p| p.saturating_add(3));
                        }
                        // screen rows count from 1 here
                        MouseEventKind::Moved if chat.senalar(m.row as usize + 1) => {}
                        MouseEventKind::ScrollUp => chat.subir += 3,
                        MouseEventKind::ScrollDown => chat.subir = chat.subir.saturating_sub(3),
                        _ => continue,
                    },
                    Msg::Tty(Event::Resize(..)) => chat.logos = Logos::nuevos(),
                    Msg::Tty(_) => {}
                }
                redibujar = true;
            }
        }
        teclado
    };
    // the keyboard thread leaves once nobody listens; what runs next needs the terminal
    drop(rx);
    let _ = teclado.join();
    detect::desmarcar();
    // closing stdin ends the agent; anything still unanswered stays denied
    let propio = chat.agente.es_claude();
    match chat.motor {
        Motor::Claude(e) => drop(e),
        Motor::Acp(c) => {
            if let Ok(mut c) = c.lock() {
                c.entrada = None;
            }
        }
    }
    if let Some((mut h, _)) = chat.aparte.take() {
        // it holds nothing, so it can be stopped at once
        let _ = h.kill();
        let _ = h.wait();
    }
    if propio {
        let _ = chat.hijo.kill();
        let _ = chat.hijo.wait();
    } else {
        // it may still be saving the session
        detect::cerrar(&mut chat.hijo);
    }
    let args = match chat.salida {
        Some(Salida::Otra(args, cwd)) => {
            if let Some(cwd) = cwd {
                std::env::set_current_dir(&cwd).map_err(|e| format!("{cwd}: {e}"))?;
            }
            args
        }
        Some(Salida::Entrar {
            orden,
            entorno,
            luego,
        }) => {
            // the chat asks again if it did not work
            if let Err(e) = agents::entrar(&orden, &entorno) {
                eprintln!("mac: {e}");
            }
            luego
        }
        _ => return Ok(()),
    };
    use std::os::unix::process::CommandExt;
    let yo = std::env::current_exe().map_err(|e| e.to_string())?;
    let e = Command::new(&yo).args(&args).exec();
    Err(format!("{}: {e}", yo.display()))
}

/// `mac claude-chat [--agent ID] [--resume ID] [--login] [--plan] [--] [texto]`
pub fn run(args: &[String]) -> Result<(), String> {
    let mut inicio = Inicio {
        agente: String::new(),
        entrar: false,
        texto: String::new(),
        modo: modo_inicial(),
        resumir: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--plan" => inicio.modo = "plan".into(),
            "--resume" => inicio.resumir = it.next().cloned(),
            "--agent" => inicio.agente = it.next().cloned().unwrap_or_default(),
            "--login" => inicio.entrar = true,
            "--" => inicio.texto = it.next().cloned().unwrap_or_default(),
            t => inicio.texto = t.to_string(),
        }
    }
    if inicio.agente.is_empty() {
        // the session picker of the tabs only hands over the id
        let id = inicio.resumir.as_deref();
        inicio.agente = id.map_or_else(|| agents::CLAUDE.into(), detect::agente_de);
    }
    abrir(inicio)
}

#[cfg(test)]
mod tests {
    use super::{
        Editor, opcion_inicial, reglas_de_sesion, respuestas, siguiente_modo, sin_confianza,
    };

    #[test]
    fn tab_follows_claude_code_order() {
        let mut modo = "default";
        for esperado in [
            "acceptEdits",
            "plan",
            "bypassPermissions",
            "auto",
            "default",
        ] {
            modo = siguiente_modo(modo);
            assert_eq!(modo, esperado);
        }
    }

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
        let o = respuestas(&serde_json::json!({}));
        assert!(!o[opcion_inicial(&ed).min(o.len() - 1)].permitir);
        // an agent that only offers ways to accept still gets a refusal
        let o = respuestas(&serde_json::json!({"options": [
            {"id": "a", "kind": "allow_always", "name": "Always"}]}));
        assert!(o[0].sesion && !o[1].permitir);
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
