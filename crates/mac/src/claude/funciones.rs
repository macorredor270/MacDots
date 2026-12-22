//! What the chat does besides talking: pickers, transcript view, tasks, history,
//! shell commands and the requests it makes to the engine.

use std::fmt::Write as _;
use std::io::Write;

use super::*;

/// What a pending control request was for.
pub enum Espera {
    Uso { mostrar: bool },
    Btw(String),
    Cancelar(String),
    Archivos(String),
    Modo(String),
    Rebobinar(String),
    Archivar,
}

/// What a choice in a pick list does.
#[derive(Clone)]
pub enum Accion {
    Reanudar(String, String),
    Punto(String),
    Volver {
        uuid: String,
        chat: bool,
        codigo: bool,
    },
    Escribir(String),
    Modelo(String),
}

pub const AYUDA: &str = "\
↵ enviar · shift+↵ salto de línea · esc interrumpir · esc esc vaciar o rebobinar
tab / shift+tab modo · ctrl+o ver todo · ctrl+t tareas · ctrl+b a segundo plano
ctrl+r buscar historial · @ archivo · ! comando · ↑ historial o quitar de la cola
ctrl+u/k/w cortar · ctrl+y pegar · ctrl+_ deshacer · ctrl+s apartar · ctrl+g editor
alt+p modelo · alt+t pensamiento · shift+↑/↓ esfuerzo
/resume /rewind /rename /copy /export /btw /tasks /stop /usage";

const ESFUERZOS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

pub fn uuid() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/uuid")
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn carpeta_actual() -> String {
    std::env::current_dir()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Earlier prompts typed in this folder, oldest first.
pub fn historial(texto: &str, carpeta: &str) -> Vec<String> {
    let mut out: Vec<String> = texto
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["project"] == carpeta)
        .filter_map(|v| v["display"].as_str().map(limpio))
        .filter(|t| !t.trim().is_empty())
        .collect();
    out.dedup();
    out.split_off(out.len().saturating_sub(200))
}

pub fn leer_historial() -> Vec<String> {
    let texto = std::fs::read_to_string(sessions::base().join("history.jsonl")).unwrap_or_default();
    historial(&texto, &carpeta_actual())
}

/// The `@word` being typed right before the cursor: (where it starts, the query).
pub fn mencion(t: &[char], cur: usize) -> Option<(usize, String)> {
    let inicio = t[..cur]
        .iter()
        .rposition(|c| c.is_whitespace())
        .map_or(0, |i| i + 1);
    (inicio < cur && t[inicio] == '@').then(|| (inicio, t[inicio + 1..cur].iter().collect()))
}

/// Applies a task tool call to the checklist.
pub fn tarea(tareas: &mut Vec<(String, String, String)>, nombre: &str, entrada: &Value) {
    let campo = |v: &Value| limpio(v.as_str().unwrap_or(""));
    match nombre {
        "TodoWrite" => {
            *tareas = entrada["todos"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(i, t)| (i.to_string(), campo(&t["content"]), campo(&t["status"])))
                .collect();
        }
        "TaskCreate" => {
            let id = (tareas.len() + 1).to_string();
            tareas.push((id, campo(&entrada["subject"]), "pending".into()));
        }
        "TaskUpdate" => {
            let id = campo(&entrada["taskId"]);
            if entrada["status"] == "deleted" {
                tareas.retain(|t| t.0 != id);
            } else if let Some(t) = tareas.iter_mut().find(|t| t.0 == id)
                && let Some(estado) = entrada["status"].as_str()
            {
                t.2 = estado.into();
            }
        }
        _ => {}
    }
}

impl Chat {
    pub(super) fn pedir(&mut self, request: Value, espera: Espera) {
        self.control(request);
        self.esperas.insert(format!("mac-{}", self.pedidos), espera);
    }

    /// Answers to our own requests.
    pub(super) fn respuesta(&mut self, m: &Value) {
        let r = &m["response"];
        let espera = r["request_id"]
            .as_str()
            .and_then(|id| self.esperas.remove(id));
        let ok = r["subtype"] == "success";
        let datos = &r["response"];
        match espera {
            Some(Espera::Modo(anterior)) if !ok => {
                self.modo = anterior;
                self.aviso(r["error"].as_str().unwrap_or("modo no disponible"));
            }
            _ if !ok => self.aviso(r["error"].as_str().unwrap_or("error")),
            Some(Espera::Uso { mostrar }) => self.recibir_uso(datos, mostrar),
            Some(Espera::Btw(pregunta)) => {
                let t = datos["response"].as_str().unwrap_or("sin respuesta");
                let t = limpio(&format!("**btw** {pregunta}\n\n{t}"));
                self.bloques.push(Bloque::nuevo(Tipo::Nota, t));
                self.subir = 0;
            }
            Some(Espera::Cancelar(uuid)) => {
                if datos["cancelled"] == true
                    && let Some(i) = self.bloques.iter().position(|b| b.uuid == uuid)
                {
                    let b = self.bloques.remove(i);
                    self.ed.limpiar();
                    self.ed.pegar(&b.texto);
                }
            }
            Some(Espera::Archivos(consulta)) => {
                self.archivos = datos["suggestions"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|s| s["path"].as_str())
                    .map(|p| (format!("@{}", limpio(p)), String::new()))
                    .collect();
                self.consulta = Some(consulta);
                self.menu = 0;
            }
            Some(Espera::Rebobinar(uuid)) => self.cortar_en(&uuid),
            Some(Espera::Archivar) => {
                if datos["canRewind"] == false {
                    let e = datos["error"]
                        .as_str()
                        .unwrap_or("no hay copia de ese punto");
                    self.aviso(format!("archivos sin restaurar: {e}"));
                } else {
                    let n = datos["filesChanged"].as_array().map_or(0, Vec::len);
                    self.aviso(format!("archivos restaurados: {n}"));
                }
            }
            Some(Espera::Modo(_)) => {}
            None => {
                if datos["commands"].is_array() {
                    let pares = |lista: &Value, nombre: &str| -> Vec<(String, String)> {
                        lista
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|c| {
                                Some((
                                    limpio(c[nombre].as_str()?),
                                    limpio(c["description"].as_str().unwrap_or("")),
                                ))
                            })
                            .collect()
                    };
                    self.comandos = pares(&datos["commands"], "name");
                    self.modelos = pares(&datos["models"], "value");
                }
            }
        }
    }

    fn recibir_uso(&mut self, datos: &Value, mostrar: bool) {
        let mut planes = vec![];
        for (etiqueta, clave) in [("5h", "five_hour"), ("7d", "seven_day")] {
            let w = &datos["rate_limits"][clave];
            if let Some(p) = w["utilization"].as_f64() {
                let fin = w["resets_at"].as_str().and_then(epoch).unwrap_or(0);
                planes.push((etiqueta, p.round() as i64, fin));
            }
        }
        if planes.is_empty() {
            if mostrar {
                self.aviso("el plan no informa de límites ahora mismo");
            }
            return;
        }
        if mostrar {
            let mut t = String::from("**Uso del plan**\n");
            for &(v, p, r) in &planes {
                let _ = writeln!(t, "- {v}: {p}% usado · se renueva en {}", falta(r));
            }
            self.bloques.push(Bloque::nuevo(Tipo::Nota, t));
            self.subir = 0;
        }
        self.uso = planes;
    }

    /// Commands the chat answers itself. false when `texto` is not one of them.
    pub(super) fn orden(&mut self, texto: &str) -> bool {
        let (orden, resto) = texto.split_once(' ').unwrap_or((texto, ""));
        let resto = resto.trim();
        match orden {
            "/salir" | "/exit" => self.salida = Some(Salida::Cerrar),
            "/clasico" => self.salida = Some(Salida::Clasico),
            "/plan" => {
                self.cambiar_modo("plan");
                if !resto.is_empty() {
                    self.decir(resto);
                }
            }
            "/manual" => self.cambiar_modo("default"),
            "/acceptEdits" => self.cambiar_modo("acceptEdits"),
            "/auto" => self.cambiar_modo("auto"),
            "/bypassPermissions" => self.cambiar_modo("bypassPermissions"),
            "/model" | "/models" if resto.is_empty() => self.elegir_modelo(),
            "/model" => self.poner_modelo(resto),
            "/usage" if self.ocupado => self.pedir(
                json!({"subtype": "get_usage", "skip_behaviors": true}),
                Espera::Uso { mostrar: true },
            ),
            "/btw" if !resto.is_empty() => {
                self.aviso("preguntando aparte…");
                self.pedir(
                    json!({"subtype": "side_question", "question": resto}),
                    Espera::Btw(resto.to_string()),
                );
            }
            "/resume" => self.elegir_sesion(),
            "/rewind" => self.elegir_punto(),
            "/rename" if !resto.is_empty() => {
                self.control(json!({"subtype": "rename_session", "title": resto}));
                self.aviso(format!("sesión renombrada: {resto}"));
            }
            "/copy" => self.copiar(),
            "/export" => self.exportar(resto),
            "/tasks" => self.ver_fondo(),
            "/stop" => {
                let n = resto.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
                match n.and_then(|n| self.activas.get(n)).map(|t| t.0.clone()) {
                    Some(id) => self.control(json!({"subtype": "stop_task", "task_id": id})),
                    None => self.aviso("uso: /stop N, con el número de /tasks"),
                }
            }
            "/?" => self.aviso(AYUDA),
            _ => return false,
        }
        true
    }

    pub(super) fn poner_modelo(&mut self, m: &str) {
        self.modelo = limpio(m);
        self.control(json!({"subtype": "set_model", "model": m}));
    }

    pub(super) fn elegir_modelo(&mut self) {
        let items = self
            .modelos
            .iter()
            .map(|(v, d)| (format!("{v}  —  {d}"), Accion::Modelo(v.clone())))
            .collect();
        self.lista = Some(Lista::nueva("Modelo", items));
    }

    pub(super) fn esfuerzo(&mut self, paso: isize) {
        let i = self
            .nivel
            .saturating_add_signed(paso)
            .min(ESFUERZOS.len() - 1);
        self.nivel = i;
        self.control(
            json!({"subtype": "apply_flag_settings", "settings": {"effortLevel": ESFUERZOS[i]}}),
        );
        self.aviso(format!("esfuerzo: {}", ESFUERZOS[i]));
    }

    pub(super) fn pensamiento(&mut self) {
        self.sin_pensar = !self.sin_pensar;
        let tokens = if self.sin_pensar {
            json!(0)
        } else {
            Value::Null
        };
        self.control(json!({"subtype": "set_max_thinking_tokens", "max_thinking_tokens": tokens}));
        self.aviso(if self.sin_pensar {
            "pensamiento desactivado"
        } else {
            "pensamiento activado"
        });
    }

    fn elegir_sesion(&mut self) {
        let items = sessions::todas()
            .into_iter()
            .take(200)
            .map(|s| {
                let carpeta = s.cwd.rsplit('/').next().unwrap_or("");
                (
                    limpio(&format!("{}  ·  {carpeta}", s.title)),
                    Accion::Reanudar(s.id, s.cwd),
                )
            })
            .collect();
        self.lista = Some(Lista::nueva("Reanudar sesión", items));
    }

    pub(super) fn elegir_punto(&mut self) {
        let items: Vec<(String, Accion)> = self
            .bloques
            .iter()
            .rev()
            .filter(|b| matches!(b.tipo, Tipo::Usuario) && !b.uuid.is_empty())
            .map(|b| {
                let t = b.texto.lines().next().unwrap_or("").to_string();
                (t, Accion::Punto(b.uuid.clone()))
            })
            .collect();
        if items.is_empty() {
            return self.aviso("todavía no hay ningún punto al que volver");
        }
        self.lista = Some(Lista::nueva("Volver a antes de…", items));
    }

    pub(super) fn buscar_historial(&mut self) {
        let mut vistos = std::collections::HashSet::new();
        let items = self
            .historia
            .iter()
            .rev()
            .filter(|t| vistos.insert(t.as_str()))
            .map(|t| (t.replace('\n', " ⏎ "), Accion::Escribir(t.clone())))
            .collect();
        self.lista = Some(Lista::nueva("Historial", items));
    }

    pub(super) fn hacer(&mut self, a: Accion) {
        match a {
            Accion::Reanudar(id, cwd) => self.salida = Some(Salida::Reanudar(id, cwd)),
            Accion::Escribir(t) => {
                self.ed.limpiar();
                self.ed.pegar(&t);
            }
            Accion::Modelo(m) => self.poner_modelo(&m),
            Accion::Punto(uuid) => {
                let opcion = |t: &str, chat, codigo| {
                    let uuid = uuid.clone();
                    (t.to_string(), Accion::Volver { uuid, chat, codigo })
                };
                self.lista = Some(Lista::nueva(
                    "¿Qué restauro?",
                    vec![
                        opcion("solo la conversación", true, false),
                        opcion("conversación y archivos", true, true),
                        opcion("solo los archivos", false, true),
                    ],
                ));
            }
            Accion::Volver { uuid, chat, codigo } => {
                // files first: they are looked up by a message the next step removes
                if codigo {
                    self.pedir(
                        json!({"subtype": "rewind_files", "user_message_id": uuid}),
                        Espera::Archivar,
                    );
                }
                if chat {
                    self.pedir(
                        json!({"subtype": "rewind_conversation", "target_message_uuid": uuid}),
                        Espera::Rebobinar(uuid),
                    );
                }
            }
        }
    }

    fn cortar_en(&mut self, uuid: &str) {
        if let Some(i) = self.bloques.iter().position(|b| b.uuid == uuid) {
            let texto = self.bloques[i].texto.clone();
            self.bloques.truncate(i);
            self.ed.limpiar();
            self.ed.pegar(&texto);
        }
    }

    fn copiar(&mut self) {
        let Some(t) = self
            .bloques
            .iter()
            .rev()
            .find(|b| matches!(b.tipo, Tipo::Texto))
            .map(|b| b.texto.clone())
        else {
            return self.aviso("no hay respuesta que copiar");
        };
        let ok = Command::new("wl-copy")
            .stdin(Stdio::piped())
            .spawn()
            .and_then(|mut h| {
                if let Some(mut e) = h.stdin.take() {
                    e.write_all(t.as_bytes())?;
                }
                h.wait()
            })
            .is_ok_and(|s| s.success());
        self.aviso(if ok {
            "respuesta copiada"
        } else {
            "no se pudo copiar (wl-copy)"
        });
    }

    /// The conversation as plain markdown.
    fn transcripcion(&self) -> String {
        let mut t = String::new();
        for b in &self.bloques {
            let _ = match &b.tipo {
                Tipo::Usuario => writeln!(t, "\n## ❯ {}\n", b.texto),
                Tipo::Texto | Tipo::Nota => writeln!(t, "{}\n", b.texto),
                Tipo::Herramienta { salida, .. } => {
                    let s = salida.as_ref().map_or("", |s| s.1.as_str());
                    writeln!(t, "### {}\n```\n{s}\n```", b.texto)
                }
                _ => Ok(()),
            };
        }
        t
    }

    fn exportar(&mut self, nombre: &str) {
        let nombre = if nombre.is_empty() {
            format!(
                "claude-{}.md",
                self.sesion.chars().take(8).collect::<String>()
            )
        } else {
            nombre.to_string()
        };
        let t = self.transcripcion();
        // never overwrite an existing file
        let r = std::fs::File::options()
            .write(true)
            .create_new(true)
            .open(&nombre)
            .and_then(|mut f| f.write_all(t.as_bytes()));
        match r {
            Ok(()) => self.aviso(format!("conversación guardada en {nombre}")),
            Err(e) => self.aviso(format!("no se pudo guardar {nombre}: {e}")),
        }
    }

    fn ver_fondo(&mut self) {
        if self.activas.is_empty() {
            return self.aviso("no hay tareas en marcha");
        }
        let t: Vec<String> = self
            .activas
            .iter()
            .enumerate()
            .map(|(i, t)| format!("{}. {}", i + 1, t.1))
            .collect();
        self.aviso(format!("{}\n/stop N para parar una", t.join("\n")));
    }

    pub(super) fn tarea_del_motor(&mut self, m: &Value) {
        let id = m["task_id"].as_str().unwrap_or("").to_string();
        match m["subtype"].as_str().unwrap_or("") {
            "task_started" if m["skip_transcript"] != true && m["ambient"] != true => {
                let d = limpio(m["description"].as_str().unwrap_or("tarea"));
                // a plain foreground command needs no notice when it ends
                let avisar = m["task_type"] != "local_bash" || m["is_backgrounded"] == true;
                self.activas.push((id, d, avisar));
            }
            "task_progress" => {
                if let Some(t) = self.activas.iter_mut().find(|t| t.0 == id)
                    && let Some(d) = m["description"].as_str()
                {
                    t.1 = limpio(d);
                }
            }
            "task_notification" => {
                if let Some(i) = self.activas.iter().position(|t| t.0 == id) {
                    let (_, d, avisar) = self.activas.remove(i);
                    let estado = m["status"].as_str().unwrap_or("");
                    if avisar || estado != "completed" {
                        self.aviso(format!("tarea {estado}: {d}"));
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn a_segundo_plano(&mut self) {
        if self.activas.is_empty() {
            return self.aviso("no hay nada en ejecución que pasar a segundo plano");
        }
        // from now on their end is worth a notice
        self.activas.iter_mut().for_each(|t| t.2 = true);
        self.control(json!({"subtype": "background_tasks"}));
        self.aviso("pasa a segundo plano (/tasks)");
    }

    /// Checklist and running tasks, shown right above the input.
    pub(super) fn panel(&self, n: usize) -> Vec<String> {
        let mut out = vec![];
        if self.ver_tareas && self.tareas.iter().any(|t| t.2 != "completed") {
            // the window follows the first unfinished item
            let primera = self
                .tareas
                .iter()
                .position(|t| t.2 != "completed")
                .unwrap_or(0)
                .min(self.tareas.len().saturating_sub(5));
            for (_, texto, estado) in self.tareas.iter().skip(primera).take(5) {
                let (marca, color) = match estado.as_str() {
                    "completed" => ("✔", VERDE),
                    "in_progress" => ("◼", CORAL),
                    _ => ("◻", GREY),
                };
                out.push(format!("{color}{marca} {}", cortar(texto, n - 2)));
            }
        }
        for t in self.activas.iter().take(3) {
            out.push(format!("{DIM}↳ {}", cortar(&t.1, n - 2)));
        }
        out
    }

    /// Runs a `!` command away from the drawing loop.
    pub(super) fn comando(&mut self, orden: &str) {
        let tx = self.tx.clone();
        let orden = orden.to_string();
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "sh".into());
        self.aviso(format!("$ {orden}"));
        std::thread::spawn(move || {
            let (salida, ok) = match Command::new(shell)
                .args(["-c", &orden])
                .stdin(Stdio::null())
                .output()
            {
                Ok(o) => {
                    let mut t = String::from_utf8_lossy(&o.stdout).into_owned();
                    t.push_str(&String::from_utf8_lossy(&o.stderr));
                    (t, o.status.success())
                }
                Err(e) => (e.to_string(), false),
            };
            // the chat may already be closed
            let _ = tx.send(Msg::Shell(orden, salida, ok));
        });
    }

    /// Shows a finished `!` command and hands it to Claude.
    pub(super) fn comando_hecho(&mut self, orden: &str, salida: &str, ok: bool) {
        let salida: String = salida.chars().take(30_000).collect();
        self.bloques.push(Bloque::nuevo(
            Tipo::Herramienta {
                id: String::new(),
                salida: Some((ok, limpio(&salida))),
                diff: None,
            },
            limpio(&format!("! {orden}")),
        ));
        self.enviar(
            json!({"type": "user", "message": {"role": "user", "content":
            format!("<bash-input>{orden}</bash-input>\n<bash-stdout>{salida}</bash-stdout>")}}),
        );
        self.ocupado = true;
        self.inicio_turno = Instant::now();
        self.subir = 0;
    }

    /// Saves a sent prompt where Claude Code keeps them.
    pub(super) fn recordar_en_disco(&self, texto: &str) {
        let ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        let linea = json!({"display": texto, "pastedContents": {}, "timestamp": ms,
            "project": carpeta_actual(), "sessionId": self.sesion});
        // losing one history entry is harmless, so a failed write is not reported
        let _ = std::fs::File::options()
            .append(true)
            .open(sessions::base().join("history.jsonl"))
            .and_then(|mut f| writeln!(f, "{linea}"));
    }

    /// Asks the engine for files when an `@word` is being typed.
    pub(super) fn buscar_archivos(&mut self) {
        match mencion(&self.ed.t, self.ed.cur) {
            Some((_, q)) if self.consulta.as_ref() != Some(&q) => {
                self.consulta = Some(q.clone());
                self.archivos.clear();
                self.pedir(
                    json!({"subtype": "file_suggestions", "query": q}),
                    Espera::Archivos(q),
                );
            }
            Some(_) => {}
            None => {
                self.consulta = None;
                self.archivos.clear();
            }
        }
    }

    /// Up on an empty prompt takes back the last message still waiting.
    pub(super) fn sacar_de_cola(&mut self) -> bool {
        let Some(uuid) = self
            .bloques
            .iter()
            .rev()
            .find(|b| b.pendiente)
            .map(|b| b.uuid.clone())
        else {
            return false;
        };
        self.pedir(
            json!({"subtype": "cancel_async_message", "message_uuid": uuid}),
            Espera::Cancelar(uuid),
        );
        true
    }

    /// Keys of the full transcript view.
    pub(super) fn tecla_visor(&mut self, k: KeyEvent) {
        let alto = tam().1.saturating_sub(2);
        let Some(mut pos) = self.visor else {
            return;
        };
        let lineas = self.lineas_visor();
        let tope = lineas.len().saturating_sub(alto);
        pos = pos.min(tope);
        let marca = format!("{CORAL}❯ ");
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return self.cerrar_visor(),
            KeyCode::Char('o' | 'c') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                return self.cerrar_visor();
            }
            KeyCode::Up | KeyCode::Char('k') => pos = pos.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => pos += 1,
            KeyCode::PageUp => pos = pos.saturating_sub(alto),
            KeyCode::PageDown | KeyCode::Char(' ') => pos += alto,
            KeyCode::Home | KeyCode::Char('g') => pos = 0,
            KeyCode::End | KeyCode::Char('G') => pos = tope,
            KeyCode::Char('{') => {
                pos = lineas[..pos]
                    .iter()
                    .rposition(|l| l.starts_with(&marca))
                    .unwrap_or(0);
            }
            KeyCode::Char('}') => {
                pos = lineas
                    .iter()
                    .enumerate()
                    .skip(pos + 1)
                    .find(|l| l.1.starts_with(&marca))
                    .map_or(tope, |l| l.0);
            }
            KeyCode::Char('v') => {
                let t = self.transcripcion();
                self.editar(&t);
            }
            _ => {}
        }
        self.visor = Some(pos.min(tope));
    }

    fn cerrar_visor(&mut self) {
        self.visor = None;
        self.bloques.iter_mut().for_each(|b| b.cache.clear());
    }

    pub(super) fn lineas_visor(&self) -> Vec<String> {
        let w = self.ancho.max(20);
        self.bloques
            .iter()
            .flat_map(|b| b.pintar(w, true))
            .collect()
    }

    pub(super) fn dibujar_visor(&mut self, pos: usize) {
        let (cols, rows) = tam();
        let alto = rows.saturating_sub(2);
        let lineas = self.lineas_visor();
        let pos = pos.min(lineas.len().saturating_sub(alto));
        self.visor = Some(pos);
        let x = cols.saturating_sub(self.ancho) / 2 + 1;
        let mut out = format!("\x1b[?25l{BASE}\x1b[2J");
        for (i, l) in lineas.iter().skip(pos).take(alto).enumerate() {
            at(&mut out, 1 + i, x, l);
        }
        at(
            &mut out,
            rows,
            x,
            &format!("{DIM}transcripción · ↑↓ pgup pgdn · {{ }} mensajes · v editor · q salir"),
        );
        emitir(&out);
    }

    /// Opens `texto` in $EDITOR inside a tmux popup, which takes the keyboard meanwhile.
    pub(super) fn editar(&mut self, texto: &str) -> Option<String> {
        let dir = std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, Into::into);
        let ruta = dir.join(format!("mac-borrador-{}.md", std::process::id()));
        let editor = std::env::var("VISUAL")
            .or_else(|_| std::env::var("EDITOR"))
            .unwrap_or_else(|_| "nano".into());
        let ok = std::env::var_os("TMUX").is_some()
            && std::fs::write(&ruta, texto).is_ok()
            && Command::new("tmux")
                .args(["display-popup", "-E", "-w", "90%", "-h", "80%", "-e"])
                .arg(format!("MAC_BORRADOR={}", ruta.display()))
                .arg(format!("{editor} \"$MAC_BORRADOR\""))
                .status()
                .is_ok_and(|s| s.success());
        let nuevo = ok.then(|| std::fs::read_to_string(&ruta).ok()).flatten();
        if nuevo.is_none() {
            self.aviso("no se pudo abrir el editor (hace falta tmux)");
        }
        // nothing to report if the draft was never written
        let _ = std::fs::remove_file(&ruta);
        nuevo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_is_per_folder_without_repeats() {
        let t = "{\"display\":\"a\",\"project\":\"/x\"}\n{\"display\":\"a\",\"project\":\"/x\"}\n\
                 {\"display\":\"b\",\"project\":\"/y\"}\nroto";
        assert_eq!(historial(t, "/x"), ["a"]);
    }

    #[test]
    fn finds_the_mention_under_the_cursor() {
        let t: Vec<char> = "ver @src/ma".chars().collect();
        assert_eq!(mencion(&t, t.len()), Some((4, "src/ma".into())));
        assert_eq!(mencion(&t, 3), None);
    }

    #[test]
    fn task_calls_build_the_checklist() {
        let mut t = vec![];
        tarea(&mut t, "TaskCreate", &json!({"subject": "uno"}));
        tarea(
            &mut t,
            "TaskUpdate",
            &json!({"taskId": "1", "status": "completed"}),
        );
        assert_eq!(t[0].2, "completed");
        tarea(
            &mut t,
            "TodoWrite",
            &json!({"todos": [{"content": "x", "status": "pending"}]}),
        );
        assert_eq!(t[0].1, "x");
    }
}
