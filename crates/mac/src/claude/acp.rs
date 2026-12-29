//! Lets the chat run any agent that speaks the Agent Client Protocol (JSON-RPC over stdio).
//! The chat only knows Claude Code's messages, so this translates both ways. It does no input
//! or output of its own: messages go in, and `vaciar` returns what each side has to receive.

use std::collections::{HashMap, VecDeque};

use serde_json::{Value, json};

use super::charts::epoch;

/// What we tell an agent about ourselves. It reads files and runs commands on its own.
pub fn presentacion() -> Value {
    json!({
        "protocolVersion": 1,
        "clientInfo": {"name": "mac", "title": "mac", "version": env!("CARGO_PKG_VERSION")},
        "clientCapabilities": {
            "auth": {"terminal": true},
            "elicitation": {"form": {}},
            "session": {"configOptions": {"boolean": {}}},
            // how agents offered a terminal sign-in before it was part of the protocol
            "_meta": {"terminal-auth": true},
        },
    })
}

/// What a request we sent to the agent was for.
enum Pedido {
    Iniciar,
    Estado,
    Entrar,
    Sesion,
    Cargar,
    Turno,
    /// a setting changed by this request of the chat
    Opcion(String),
}

/// Something the agent asked and the chat has not answered.
enum Pregunta {
    /// the agent's request id and its options as (id, kind)
    Permiso(Value, Vec<(String, String)>),
    Formulario(Value),
}

pub struct Puente {
    nombre: String,
    cwd: String,
    /// session to continue; empty for a new one
    reanudar: String,
    /// ask which account to use before anything else
    entrar: bool,
    sesion: String,
    /// prompts can be sent
    lista: bool,
    ocupado: bool,
    releyendo: bool,
    pedidos: u64,
    esperas: HashMap<u64, Pedido>,
    preguntas: HashMap<String, Pregunta>,
    capacidades: Value,
    metodos: Value,
    /// settings the agent offers: model, mode, effort and its own
    opciones: Vec<Value>,
    /// messages waiting for their turn: (uuid, content as the chat sent it)
    cola: VecDeque<(String, Value)>,
    /// why no session could be opened
    fallo: Option<String>,
    /// waiting for the user to choose how to sign in
    sin_cuenta: bool,
    /// each tool call as known so far
    llamadas: HashMap<String, Value>,
    usuario: String,
    pensando: String,
    escribiendo: bool,
    /// id of the message being received
    mensaje: Value,
    usado: (u64, u64),
    archivos: Vec<String>,
    al_chat: Vec<Value>,
    al_agente: Vec<Value>,
}

impl Puente {
    pub fn nuevo(nombre: &str, cwd: &str, reanudar: &str, entrar: bool) -> Self {
        let mut p = Puente {
            nombre: nombre.into(),
            cwd: cwd.into(),
            reanudar: reanudar.into(),
            entrar,
            sesion: String::new(),
            lista: false,
            ocupado: false,
            releyendo: false,
            pedidos: 0,
            esperas: HashMap::new(),
            preguntas: HashMap::new(),
            capacidades: Value::Null,
            metodos: Value::Null,
            opciones: vec![],
            cola: VecDeque::new(),
            fallo: None,
            sin_cuenta: false,
            llamadas: HashMap::new(),
            usuario: String::new(),
            pensando: String::new(),
            escribiendo: false,
            mensaje: Value::Null,
            usado: (0, 0),
            archivos: vec![],
            al_chat: vec![],
            al_agente: vec![],
        };
        p.pedir("initialize", presentacion(), Pedido::Iniciar);
        p
    }

    /// Takes what is waiting to be sent: (to the chat, to the agent).
    pub fn vaciar(&mut self) -> (Vec<Value>, Vec<Value>) {
        (
            std::mem::take(&mut self.al_chat),
            std::mem::take(&mut self.al_agente),
        )
    }

    fn pedir(&mut self, metodo: &str, params: Value, para: Pedido) {
        self.pedidos += 1;
        self.esperas.insert(self.pedidos, para);
        self.al_agente.push(
            json!({"jsonrpc": "2.0", "id": self.pedidos, "method": metodo, "params": params}),
        );
    }

    fn responder(&mut self, id: Value, resultado: Value) {
        self.al_agente
            .push(json!({"jsonrpc": "2.0", "id": id, "result": resultado}));
    }

    fn contestar(&mut self, id: &str, datos: Value) {
        self.al_chat
            .push(json!({"type": "control_response", "response":
            {"subtype": "success", "request_id": id, "response": datos}}));
    }

    fn negar(&mut self, id: &str, error: &str) {
        self.al_chat
            .push(json!({"type": "control_response", "response":
            {"subtype": "error", "request_id": id, "error": error}}));
    }

    /// No session: what is waiting goes back to the chat, and so does whatever comes later.
    fn rendirse(&mut self, error: String) {
        self.soltar();
        self.fallo = Some(error.clone());
        self.fin(Some(error));
    }

    fn soltar(&mut self) {
        for (uuid, _) in self.cola.drain(..) {
            self.al_chat
                .push(json!({"type": "acp_dropped", "uuid": uuid}));
        }
    }

    fn fin(&mut self, error: Option<String>) {
        self.ocupado = false;
        self.al_chat
            .push(json!({"type": "result", "is_error": error.is_some(),
            "result": error.unwrap_or_default()}));
    }

    // ---- from the agent

    pub fn del_agente(&mut self, m: &Value) {
        let p = &m["params"];
        match m["method"].as_str() {
            Some("session/update") => {
                // subagents have sessions of their own
                if self.sesion.is_empty() || p["sessionId"] == self.sesion.as_str() {
                    self.novedad(&p["update"]);
                }
            }
            Some("session/request_permission") => self.permiso(&m["id"], p),
            Some("elicitation/create") if p["mode"] == "form" => {
                let id = format!("acp-{}", m["id"]);
                self.al_chat
                    .push(json!({"type": "control_request", "request_id": id,
                    "request": {"subtype": "elicitation", "mcp_server_name": self.nombre,
                        "message": p["message"], "requested_schema": p["requestedSchema"]}}));
                self.preguntas
                    .insert(id, Pregunta::Formulario(m["id"].clone()));
            }
            Some("quota/status_update") => self.cuotas(&p["pools"]),
            Some(otro) if !m["id"].is_null() => {
                let error = json!({"code": -32601, "message": format!("{otro}: not supported")});
                self.al_agente
                    .push(json!({"jsonrpc": "2.0", "id": m["id"], "error": error}));
            }
            Some(_) => {}
            None => {
                if let Some(para) = m["id"].as_u64().and_then(|id| self.esperas.remove(&id)) {
                    self.respuesta(para, m);
                }
            }
        }
    }

    fn respuesta(&mut self, para: Pedido, m: &Value) {
        let r = &m["result"];
        let error = (!m["error"].is_null()).then(|| texto_error(&m["error"]));
        let sin_cuenta = m["error"]["code"] == -32000;
        match para {
            Pedido::Iniciar => {
                if let Some(e) = error {
                    return self.rendirse(e);
                }
                self.capacidades = r["agentCapabilities"].clone();
                self.metodos = r["authMethods"].clone();
                if self.entrar {
                    self.pedir_cuenta();
                } else if self.capacidades["auth"]["status"].is_object() {
                    self.pedir("auth/status", json!({}), Pedido::Estado);
                } else {
                    self.abrir();
                }
            }
            Pedido::Estado if r["state"] == "unauthenticated" => self.pedir_cuenta(),
            Pedido::Estado => self.abrir(),
            Pedido::Entrar => match error {
                Some(e) => {
                    self.avisar(&format!("no se pudo iniciar sesión: {e}"));
                    self.pedir_cuenta();
                }
                None => {
                    self.avisar(&format!("cuenta de {} vinculada", self.nombre));
                    if self.lista {
                        self.bombear();
                    } else {
                        self.abrir();
                    }
                }
            },
            Pedido::Sesion | Pedido::Cargar if sin_cuenta => {
                self.releer(false);
                self.pedir_cuenta();
            }
            Pedido::Sesion => match error {
                Some(e) => self.rendirse(format!("no se pudo abrir la sesión: {e}")),
                None => {
                    self.sesion = r["sessionId"].as_str().unwrap_or("").into();
                    self.empezar(r);
                }
            },
            Pedido::Cargar => {
                self.releer(false);
                match error {
                    // a new session here would look like the old one with its history lost
                    Some(e) => self.rendirse(format!("no se pudo retomar la sesión: {e}")),
                    None => self.empezar(r),
                }
            }
            Pedido::Turno => {
                self.cerrar_texto();
                if sin_cuenta {
                    self.pedir_cuenta();
                }
                let motivo = match r["stopReason"].as_str() {
                    Some("max_tokens") => Some("la respuesta llegó al límite de tokens".into()),
                    Some("max_turn_requests") => Some("llegó al límite de pasos del turno".into()),
                    Some("refusal") => Some(format!("{} rechazó la petición", self.nombre)),
                    _ => None,
                };
                self.fin(error.or(motivo));
                self.bombear();
            }
            Pedido::Opcion(id) => match error {
                Some(e) => {
                    // puts back what the chat already shows as changed
                    self.contar_opciones();
                    self.negar(&id, &e);
                }
                None => {
                    if let Some(o) = r["configOptions"].as_array() {
                        self.opciones = o.clone();
                    }
                    self.contar_opciones();
                    self.contestar(&id, json!({}));
                }
            },
        }
    }

    fn avisar(&mut self, t: &str) {
        self.al_chat.push(json!({"type": "acp_notice", "text": t}));
    }

    fn pedir_cuenta(&mut self) {
        self.sin_cuenta = true;
        let metodos: Vec<Value> = self
            .metodos
            .as_array()
            .into_iter()
            .flatten()
            .map(|m| {
                let viejo = &m["_meta"]["terminal-auth"];
                // `acp`: whether the arguments go after the ones that start the ACP server
                let terminal = if m["type"] == "terminal" {
                    json!({"acp": true, "args": m["args"], "env": m["env"]})
                } else if viejo.is_object() {
                    json!({"acp": false, "args": viejo["args"], "env": viejo["env"]})
                } else {
                    Value::Null
                };
                json!({"id": m["id"], "name": m["name"], "description": m["description"],
                    "terminal": terminal, "vars": m["vars"]})
            })
            .collect();
        self.al_chat
            .push(json!({"type": "acp_login", "methods": metodos}));
    }

    fn abrir(&mut self) {
        let mut params = json!({"cwd": self.cwd, "mcpServers": []});
        if self.reanudar.is_empty() {
            return self.pedir("session/new", params, Pedido::Sesion);
        }
        params["sessionId"] = json!(self.reanudar);
        self.sesion = self.reanudar.clone();
        if self.capacidades["loadSession"] == true {
            self.releer(true);
            self.pedir("session/load", params, Pedido::Cargar);
        } else if self.capacidades["sessionCapabilities"]["resume"].is_object() {
            self.avisar("sesión retomada; este agente no enseña lo anterior");
            self.pedir("session/resume", params, Pedido::Cargar);
        } else {
            self.rendirse(format!("{} no permite retomar sesiones", self.nombre));
        }
    }

    fn releer(&mut self, si: bool) {
        if self.releyendo != si {
            self.cerrar_texto();
            self.releyendo = si;
            self.al_chat.push(json!({"type": "acp_replay", "on": si}));
        }
    }

    fn empezar(&mut self, r: &Value) {
        self.lista = true;
        self.fallo = None;
        self.leer_opciones(r);
        self.al_chat
            .push(json!({"type": "acp_ready", "session_id": self.sesion}));
        self.contar_opciones();
        self.bombear();
    }

    /// Sends the next waiting message.
    fn bombear(&mut self) {
        if !self.lista || self.ocupado {
            return;
        }
        let Some((uuid, contenido)) = self.cola.pop_front() else {
            return;
        };
        self.ocupado = true;
        self.al_chat
            .push(json!({"type": "user", "isReplay": true, "uuid": uuid}));
        let imagenes = self.capacidades["promptCapabilities"]["image"] == true;
        let lleva = |b: &Value| b["type"] == "image";
        if !imagenes && contenido.as_array().is_some_and(|c| c.iter().any(lleva)) {
            self.avisar(&format!(
                "{} no admite imágenes: va solo el texto",
                self.nombre
            ));
        }
        let contenido = bloques(&contenido, &self.cwd, imagenes);
        let params = json!({"sessionId": self.sesion, "prompt": contenido});
        self.pedir("session/prompt", params, Pedido::Turno);
    }

    // ---- what the agent says while it works

    fn novedad(&mut self, u: &Value) {
        let texto = u["content"]["text"].as_str().unwrap_or("");
        if !u["messageId"].is_null() && u["messageId"] != self.mensaje {
            // two in a row, with nothing between them to tell them apart
            self.cerrar_texto();
            self.mensaje = u["messageId"].clone();
        }
        match u["sessionUpdate"].as_str().unwrap_or("") {
            "user_message_chunk" if self.releyendo => {
                self.cerrar_respuesta();
                self.usuario.push_str(texto);
            }
            "agent_message_chunk" => {
                self.cerrar_usuario();
                self.cerrar_pensamiento();
                if !self.escribiendo {
                    self.escribiendo = true;
                    self.al_chat.push(json!({"type": "stream_event", "event":
                        {"type": "content_block_start", "content_block": {"type": "text"}}}));
                }
                self.al_chat
                    .push(json!({"type": "stream_event", "event": {"delta": {"text": texto}}}));
            }
            "agent_thought_chunk" => {
                self.cerrar_usuario();
                self.escribiendo = false;
                self.pensando.push_str(texto);
            }
            "tool_call" | "tool_call_update" => {
                self.cerrar_texto();
                if let Some(id) = self.juntar(u) {
                    self.contar_llamada(&id);
                }
            }
            "plan" => self
                .al_chat
                .push(json!({"type": "acp_plan", "entries": u["entries"]})),
            "available_commands_update" => self.al_chat.push(
                json!({"type": "system", "subtype": "commands_changed", "commands": u["availableCommands"]}),
            ),
            "current_mode_update" => {
                if let Some(o) = self.opciones.iter_mut().find(|o| o["category"] == "mode") {
                    o["currentValue"] = u["currentModeId"].clone();
                }
                self.contar_opciones();
            }
            "config_option_update" => {
                if let Some(o) = u["configOptions"].as_array() {
                    self.opciones = o.clone();
                }
                self.contar_opciones();
            }
            "usage_update" => {
                let n = |k: &str| u[k].as_u64().unwrap_or(0);
                self.usado = (n("used"), n("size"));
                self.al_chat.push(
                    json!({"type": "acp_usage", "used": self.usado.0, "size": self.usado.1}),
                );
            }
            _ => {}
        }
    }

    fn cerrar_usuario(&mut self) {
        if !self.usuario.is_empty() {
            let t = std::mem::take(&mut self.usuario);
            self.al_chat
                .push(json!({"type": "user", "message": {"content": t}}));
        }
    }

    fn cerrar_pensamiento(&mut self) {
        if !self.pensando.is_empty() {
            let t = std::mem::take(&mut self.pensando);
            self.al_chat.push(json!({"type": "assistant", "message":
                {"content": [{"type": "thinking", "thinking": t}]}}));
        }
    }

    fn cerrar_respuesta(&mut self) {
        self.cerrar_pensamiento();
        self.escribiendo = false;
    }

    fn cerrar_texto(&mut self) {
        self.cerrar_usuario();
        self.cerrar_respuesta();
    }

    /// Adds what an update brings to what was known of a tool call; returns its id.
    fn juntar(&mut self, u: &Value) -> Option<String> {
        let id = u["toolCallId"].as_str()?.to_string();
        let l = self.llamadas.entry(id.clone()).or_insert_with(|| json!({}));
        for k in [
            "title",
            "kind",
            "status",
            "content",
            "rawInput",
            "rawOutput",
            "locations",
        ] {
            if !u[k].is_null() {
                l[k] = u[k].clone();
            }
        }
        // some agents send the output of a command only as text for a terminal
        if let Some(t) = u["_meta"]["terminal_output_delta"]["data"].as_str() {
            l["terminal"] = json!(format!("{}{t}", l["terminal"].as_str().unwrap_or("")));
        } else if let Some(t) = u["_meta"]["terminal_output"]["data"].as_str() {
            l["terminal"] = json!(t);
        }
        // the end is what matters of a very long output, and it is sent whole every time
        if let Some(t) = l["terminal"].as_str().filter(|t| t.len() > 60_000) {
            let desde = t.ceil_char_boundary(t.len() - 30_000);
            l["terminal"] = json!(t[desde..]);
        }
        Some(id)
    }

    fn contar_llamada(&mut self, id: &str) {
        let l = &self.llamadas[id];
        let salida: Vec<&str> = l["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| c["content"]["text"].as_str())
            .collect();
        let salida = if salida.is_empty() {
            l["terminal"]
                .as_str()
                .or_else(|| l["rawOutput"]["output"].as_str())
                .unwrap_or("")
                .to_string()
        } else {
            salida.join("\n")
        };
        let titulo = l["title"].as_str().unwrap_or("");
        self.al_chat.push(json!({"type": "acp_tool", "id": id,
            "title": format!("{}  {}", etiqueta(l), titulo.lines().next().unwrap_or("")),
            "changes": cambios(l), "output": salida, "status": l["status"]}));
    }

    fn permiso(&mut self, id: &Value, p: &Value) {
        self.cerrar_texto();
        let l = match self.juntar(&p["toolCall"]) {
            Some(id) => self.llamadas[&id].clone(),
            None => p["toolCall"].clone(),
        };
        let mut opciones: Vec<(String, String, String)> = p["options"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|o| {
                let campo = |k: &str| o[k].as_str().map(String::from);
                Some((campo("optionId")?, campo("kind")?, campo("name")?))
            })
            .collect();
        // the first answer is the one highlighted and the last one the safe one
        opciones.sort_by_key(|o| match o.1.as_str() {
            "allow_once" => 0,
            "allow_always" => 1,
            "reject_once" => 3,
            _ => 2,
        });
        let (herramienta, entrada) = pregunta(&l);
        let nuestro = format!("acp-{id}");
        let visibles: Vec<Value> = opciones
            .iter()
            .map(|(id, tipo, nombre)| json!({"id": id, "kind": tipo, "name": nombre}))
            .collect();
        self.al_chat
            .push(json!({"type": "control_request", "request_id": nuestro,
            "request": {"subtype": "can_use_tool", "tool_name": herramienta, "input": entrada,
                "options": visibles}}));
        let opciones = opciones.into_iter().map(|o| (o.0, o.1)).collect();
        self.preguntas
            .insert(nuestro, Pregunta::Permiso(id.clone(), opciones));
    }

    fn cuotas(&mut self, pozos: &Value) {
        let planes: Vec<Value> = pozos
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|p| p["meters"].as_array().into_iter().flatten())
            .filter_map(|m| {
                // ISO durations: PT5H, P7D
                let v = m["window"].as_str()?.trim_start_matches(['P', 'T']);
                let fin = m["resetsAt"].as_str()?.get(..19)?;
                Some(json!([
                    v.to_lowercase(),
                    m["usedPercent"].as_f64()?.round() as i64,
                    epoch(&format!("{fin}Z"))?
                ]))
            })
            .collect();
        if !planes.is_empty() {
            self.al_chat
                .push(json!({"type": "acp_quota", "plans": planes}));
        }
    }

    // ---- settings

    fn leer_opciones(&mut self, r: &Value) {
        if let Some(o) = r["configOptions"].as_array() {
            self.opciones = o.clone();
        }
        // modes older than the settings list
        if self.opcion("mode").is_none()
            && let Some(modos) = r["modes"]["availableModes"].as_array()
        {
            let valores: Vec<Value> = modos
                .iter()
                .map(|m| json!({"value": m["id"], "name": m["name"]}))
                .collect();
            self.opciones
                .push(json!({"id": "", "category": "mode", "type": "select",
                "currentValue": r["modes"]["currentModeId"], "options": valores}));
        }
    }

    fn opcion(&self, categoria: &str) -> Option<&Value> {
        self.opciones.iter().find(|o| o["category"] == categoria)
    }

    fn contar_opciones(&mut self) {
        let lista = |c: &str| -> Vec<Value> {
            self.opcion(c)
                .map(valores)
                .into_iter()
                .flatten()
                .map(|v| json!([v["value"], v["name"], v["description"]]))
                .collect()
        };
        let actual = |c: &str| {
            self.opcion(c)
                .map_or(Value::Null, |o| o["currentValue"].clone())
        };
        let otras: Vec<Value> = self
            .opciones
            .iter()
            .filter(|o| {
                !["mode", "model", "thought_level"].contains(&o["category"].as_str().unwrap_or(""))
            })
            .flat_map(|o| {
                valores(o).into_iter().map(|v| {
                    json!([
                        o["id"],
                        v["value"],
                        o["name"],
                        v["name"],
                        v["value"] == o["currentValue"]
                    ])
                })
            })
            .collect();
        let m = json!({"type": "acp_options",
            "modes": lista("mode"), "mode": actual("mode"),
            "models": lista("model"), "model": actual("model"),
            "efforts": lista("thought_level"), "effort": actual("thought_level"),
            "others": otras});
        self.al_chat.push(m);
    }

    fn fijar(&mut self, id: &str, opcion: Option<String>, valor: &Value) {
        let Some(opcion) = opcion.filter(|_| self.lista) else {
            self.contar_opciones();
            return self.negar(id, &format!("{} no ofrece ese ajuste", self.nombre));
        };
        let para = Pedido::Opcion(id.into());
        if opcion.is_empty() {
            let params = json!({"sessionId": self.sesion, "modeId": valor});
            return self.pedir("session/set_mode", params, para);
        }
        let mut params = json!({"sessionId": self.sesion, "configId": opcion, "value": valor});
        if valor.is_boolean() {
            params["type"] = json!("boolean");
        }
        self.pedir("session/set_config_option", params, para);
    }

    // ---- from the chat

    pub fn del_chat(&mut self, m: &Value) {
        match m["type"].as_str().unwrap_or("") {
            "user" => {
                let uuid = m["uuid"].as_str().unwrap_or("").to_string();
                self.cola.push_back((uuid, m["message"]["content"].clone()));
                if let Some(e) = self.fallo.clone() {
                    self.rendirse(e);
                } else if self.sin_cuenta && !self.lista {
                    self.pedir_cuenta();
                } else {
                    self.bombear();
                }
            }
            "control_request" => {
                let id = m["request_id"].as_str().unwrap_or("").to_string();
                self.orden(&id, &m["request"]);
            }
            "control_response" => {
                let r = &m["response"];
                if let Some(p) = r["request_id"]
                    .as_str()
                    .and_then(|id| self.preguntas.remove(id))
                {
                    self.contestado(p, &r["response"]);
                }
            }
            _ => {}
        }
    }

    fn contestado(&mut self, p: Pregunta, r: &Value) {
        match p {
            Pregunta::Formulario(id) => {
                self.responder(id, json!({"action": r["action"], "content": r["content"]}));
            }
            Pregunta::Permiso(id, opciones) => {
                let elegida = r["option"].as_str().or_else(|| {
                    let tipo = if r["behavior"] == "allow" {
                        "allow_once"
                    } else {
                        "reject_once"
                    };
                    let o = opciones.iter().find(|o| o.1 == tipo)?;
                    Some(o.0.as_str())
                });
                let resultado = match elegida {
                    Some(o) => json!({"outcome": "selected", "optionId": o}),
                    None => json!({"outcome": "cancelled"}),
                };
                self.responder(id, json!({"outcome": resultado}));
            }
        }
    }

    fn orden(&mut self, id: &str, r: &Value) {
        let de = |p: &Self, c: &str| p.opcion(c).and_then(|o| o["id"].as_str()).map(String::from);
        match r["subtype"].as_str().unwrap_or("") {
            "initialize" => {}
            // the agent reports its usage by itself
            "get_usage" => self.contestar(id, json!({})),
            "set_permission_mode" => self.fijar(id, de(self, "mode"), &r["mode"]),
            "set_model" => self.fijar(id, de(self, "model"), &r["model"]),
            "apply_flag_settings" => {
                self.fijar(id, de(self, "thought_level"), &r["settings"]["effortLevel"]);
            }
            "acp_option" => self.fijar(id, r["id"].as_str().map(String::from), &r["value"]),
            "acp_login" => self.pedir_cuenta(),
            "acp_authenticate" => {
                self.sin_cuenta = false;
                self.pedir(
                    "authenticate",
                    json!({"methodId": r["method"]}),
                    Pedido::Entrar,
                );
            }
            "interrupt" if self.ocupado => self.al_agente.push(
                json!({"jsonrpc": "2.0", "method": "session/cancel", "params": {"sessionId": self.sesion}}),
            ),
            "interrupt" => {
                self.soltar();
                self.fin(None);
            }
            "cancel_async_message" => {
                let antes = self.cola.len();
                self.cola.retain(|c| r["message_uuid"] != c.0.as_str());
                self.contestar(id, json!({"cancelled": self.cola.len() < antes}));
            }
            "get_context_usage" => {
                let (usado, total) = self.usado;
                let p = (usado * 100).checked_div(total).unwrap_or(0);
                self.contestar(
                    id,
                    json!({"totalTokens": usado, "rawMaxTokens": total, "percentage": p}),
                );
            }
            "file_suggestions" => {
                let q = r["query"].as_str().unwrap_or("").to_lowercase();
                if q.is_empty() || self.archivos.is_empty() {
                    self.archivos = listar(&self.cwd);
                }
                let hay: Vec<Value> = self
                    .archivos
                    .iter()
                    .filter(|a| a.to_lowercase().contains(&q))
                    .take(20)
                    .map(|a| json!({"path": a}))
                    .collect();
                self.contestar(id, json!({"suggestions": hay}));
            }
            _ => self.negar(id, &format!("{} no ofrece esa función", self.nombre)),
        }
    }
}

fn texto_error(e: &Value) -> String {
    let m = e["message"].as_str().unwrap_or("error");
    match e["data"]
        .as_str()
        .or_else(|| e["data"]["message"].as_str())
        .or_else(|| e["data"]["details"].as_str())
    {
        Some(d) if d != m => format!("{m}: {d}"),
        _ => m.to_string(),
    }
}

/// The values of a setting, without their groups; yes or no for a switch.
fn valores(o: &Value) -> Vec<Value> {
    if o["type"] == "boolean" {
        return vec![
            json!({"value": true, "name": "sí"}),
            json!({"value": false, "name": "no"}),
        ];
    }
    o["options"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|v| match v["options"].as_array() {
            Some(grupo) => grupo.clone(),
            None => vec![v.clone()],
        })
        .collect()
}

fn etiqueta(l: &Value) -> &'static str {
    match l["kind"].as_str().unwrap_or("") {
        "read" => "Read",
        "edit" => "Edit",
        "delete" => "Delete",
        "move" => "Move",
        "search" => "Search",
        "execute" => "Bash",
        "think" => "Think",
        "fetch" => "Fetch",
        _ => "Tool",
    }
}

/// File changes of a tool call, cut down to the lines that differ.
fn cambios(l: &Value) -> Vec<Value> {
    l["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["type"] == "diff")
        .map(|c| {
            let nuevo = c["newText"].as_str().unwrap_or("");
            match c["oldText"].as_str() {
                Some(viejo) => {
                    let (a, b) = distinto(viejo, nuevo);
                    json!({"file_path": c["path"], "old_string": a, "new_string": b})
                }
                None => json!({"file_path": c["path"], "content": nuevo}),
            }
        })
        .collect()
}

/// Drops the lines two texts share at the start and at the end, but for two around the change.
fn distinto(a: &str, b: &str) -> (String, String) {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let corto = a.len().min(b.len());
    let ini = (0..corto).take_while(|&i| a[i] == b[i]).count();
    let fin = (0..corto - ini)
        .take_while(|&i| a[a.len() - 1 - i] == b[b.len() - 1 - i])
        .count();
    let (ini, fin) = (ini.saturating_sub(2), fin.saturating_sub(2));
    (
        a[ini..a.len() - fin].join("\n"),
        b[ini..b.len() - fin].join("\n"),
    )
}

/// What a permission request is about, in the shape the box draws. Nothing is left out: what
/// has no shape of its own is shown whole.
fn pregunta(l: &Value) -> (&'static str, Value) {
    let entrada = &l["rawInput"];
    let cambios = cambios(l);
    if let [c] = &cambios[..] {
        let nombre = if c["content"].is_string() {
            "Write"
        } else {
            "Edit"
        };
        return (nombre, c.clone());
    }
    if l["kind"] == "execute" && cambios.is_empty() {
        let orden = match &entrada["command"] {
            Value::Array(a) => {
                let partes: Vec<&str> = a.iter().filter_map(Value::as_str).collect();
                Some(partes.join(" "))
            }
            v => v.as_str().map(String::from),
        };
        if let Some(command) = orden {
            return ("Bash", json!({"command": command}));
        }
    }
    // a ready-made patch and nothing else: readable as it is
    if let (Some(d), Some(o)) = (entrada["diff"].as_str(), entrada.as_object())
        && o.keys().all(|k| k == "diff" || k == "fileName")
    {
        let archivo = entrada["fileName"].as_str().unwrap_or("");
        return ("Edit", json!({"patch": format!("{archivo}\n{}", d.trim())}));
    }
    let mut todo = json!({"title": l["title"]});
    if !entrada.is_null() {
        todo["input"] = entrada.clone();
    }
    if !cambios.is_empty() {
        todo["changes"] = json!(cambios);
    }
    if !l["locations"].is_null() {
        todo["locations"] = l["locations"].clone();
    }
    (etiqueta(l), todo)
}

/// Claude's message content as ACP blocks, with a link for every `@file` that exists.
fn bloques(c: &Value, cwd: &str, imagenes: bool) -> Vec<Value> {
    let mut out = vec![];
    let texto = |t: &str| {
        let mut b = vec![json!({"type": "text", "text": t})];
        for nombre in t.split_whitespace().filter_map(|p| p.strip_prefix('@')) {
            let ruta = std::path::Path::new(cwd).join(nombre);
            if ruta.is_file() {
                b.push(json!({"type": "resource_link", "name": nombre,
                    "uri": format!("file://{}", ruta.display())}));
            }
        }
        b
    };
    match c {
        Value::String(t) => out.extend(texto(t)),
        _ => {
            for b in c.as_array().into_iter().flatten() {
                if b["type"] == "image" && imagenes {
                    out.push(
                        json!({"type": "image", "mimeType": b["source"]["media_type"],
                        "data": b["source"]["data"]}),
                    );
                } else if let Some(t) = b["text"].as_str() {
                    out.extend(texto(t));
                }
            }
        }
    }
    out
}

/// Files of the project: what git knows, or a short walk where there is no repository.
fn listar(cwd: &str) -> Vec<String> {
    let git = ["-C", cwd, "ls-files", "-co", "--exclude-standard"];
    if let Some(t) = crate::util::output_trim("git", &git) {
        return t.lines().map(String::from).collect();
    }
    let raiz = std::path::Path::new(cwd);
    let mut out = vec![];
    let mut pendientes = VecDeque::from([raiz.to_path_buf()]);
    while let Some(d) = pendientes.pop_front() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            if out.len() >= 5000 {
                return out;
            }
            if e.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            match e.file_type() {
                Ok(t) if t.is_dir() => pendientes.push_back(e.path()),
                Ok(t) if t.is_file() => {
                    if let Ok(p) = e.path().strip_prefix(raiz) {
                        out.push(p.to_string_lossy().into_owned());
                    }
                }
                _ => {}
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn abierto() -> Puente {
        let mut p = Puente::nuevo("X", "/tmp", "", false);
        p.del_agente(&json!({"id": 1, "result": {"agentCapabilities": {}, "authMethods": []}}));
        p.del_agente(
            &json!({"id": 2, "result": {"sessionId": "s", "configOptions": [
            {"id": "m", "category": "mode", "type": "select", "currentValue": "a",
             "options": [{"value": "a", "name": "A"}, {"value": "b", "name": "B"}]}]}}),
        );
        p.vaciar();
        p
    }

    fn dice(t: &str, uuid: &str) -> Value {
        json!({"type": "user", "uuid": uuid, "message": {"content": t}})
    }

    #[test]
    fn a_message_waits_for_the_session_and_for_its_turn() {
        let mut p = Puente::nuevo("X", "/tmp", "", false);
        p.del_chat(&dice("hola", "u1"));
        p.del_agente(&json!({"id": 1, "result": {"agentCapabilities": {}}}));
        let (_, a) = p.vaciar();
        assert_eq!(a.last().unwrap()["method"], "session/new");
        p.del_agente(&json!({"id": 2, "result": {"sessionId": "s"}}));
        p.del_chat(&dice("otra", "u2"));
        let (_, a) = p.vaciar();
        assert_eq!(a.len(), 1);
        assert_eq!(a[0]["params"]["prompt"][0]["text"], "hola");
        p.del_agente(&json!({"id": a[0]["id"], "result": {"stopReason": "end_turn"}}));
        let (c, a) = p.vaciar();
        // the turn ends before the next message is taken
        assert_eq!(c[0]["type"], "result");
        assert_eq!(c[1]["uuid"], "u2");
        assert_eq!(a[0]["params"]["prompt"][0]["text"], "otra");
    }

    #[test]
    fn signing_in_keeps_the_message() {
        let mut p = Puente::nuevo("X", "/tmp", "", false);
        p.del_chat(&dice("hola", "u1"));
        p.del_agente(
            &json!({"id": 1, "result": {"authMethods": [{"id": "web", "name": "Web"},
            {"id": "t", "name": "T", "type": "terminal", "args": ["--login"]}]}}),
        );
        p.del_agente(&json!({"id": 2, "error": {"code": -32000, "message": "auth"}}));
        let (c, _) = p.vaciar();
        assert_eq!(c[0]["type"], "acp_login");
        assert!(c[0]["methods"][0]["terminal"].is_null());
        assert_eq!(c[0]["methods"][1]["terminal"]["args"][0], "--login");
        p.del_chat(&json!({"type": "control_request", "request_id": "r",
            "request": {"subtype": "acp_authenticate", "method": "web"}}));
        p.del_agente(&json!({"id": 3, "result": {}}));
        p.del_agente(&json!({"id": 4, "result": {"sessionId": "s"}}));
        let (_, a) = p.vaciar();
        assert_eq!(a.last().unwrap()["params"]["prompt"][0]["text"], "hola");
    }

    #[test]
    fn permissions_answer_with_the_agents_own_options() {
        // agents number their requests like ours, so only the method tells them apart
        let pide = json!({"id": 1, "method": "session/request_permission", "params": {
            "sessionId": "s", "toolCall": {"toolCallId": "c", "kind": "execute",
                "title": "ls", "rawInput": {"command": ["rm", "x"]}},
            "options": [{"optionId": "siempre", "kind": "allow_always", "name": "Always"},
                {"optionId": "no", "kind": "reject_once", "name": "No"},
                {"optionId": "si", "kind": "allow_once", "name": "Once"}]}});
        for (respuesta, esperado) in [
            (json!({"behavior": "allow"}), "si"),
            (json!({"behavior": "deny"}), "no"),
            (json!({"behavior": "allow", "option": "siempre"}), "siempre"),
        ] {
            let mut p = abierto();
            p.del_agente(&pide);
            let (c, _) = p.vaciar();
            assert_eq!(c[0]["request"]["input"]["command"], "rm x");
            // a standing permission is never the highlighted answer
            assert_eq!(c[0]["request"]["options"][0]["kind"], "allow_once");
            p.del_chat(&json!({"type": "control_response", "response":
                {"request_id": c[0]["request_id"], "response": respuesta}}));
            let (_, a) = p.vaciar();
            assert_eq!(a[0]["id"], 1);
            assert_eq!(a[0]["result"]["outcome"]["optionId"], esperado);
        }
    }

    #[test]
    fn an_unusual_permission_is_shown_whole() {
        let l = json!({"kind": "edit", "title": "t", "content": [
            {"type": "diff", "path": "a", "oldText": "1", "newText": "2"},
            {"type": "diff", "path": "b", "newText": "3"}]});
        let (_, v) = pregunta(&l);
        assert_eq!(v["changes"].as_array().unwrap().len(), 2);
        let (n, v) = pregunta(&json!({"kind": "execute", "title": "t", "rawInput": {"x": 1}}));
        assert_eq!((n, &v["input"]["x"]), ("Bash", &json!(1)));
        let mut l = json!({"kind": "edit", "rawInput": {"diff": "\n-a\n+b\n", "fileName": "f"}});
        assert_eq!(pregunta(&l).1["patch"], "f\n-a\n+b");
        l["rawInput"]["force"] = json!(true);
        assert_eq!(pregunta(&l).1["input"]["force"], true);
    }

    #[test]
    fn text_and_tools_keep_their_order() {
        let mut p = abierto();
        let mut di = |u: Value| {
            p.del_agente(
                &json!({"method": "session/update", "params": {"sessionId": "s", "update": u}}),
            )
        };
        di(json!({"sessionUpdate": "agent_thought_chunk", "content": {"text": "uf"}}));
        di(json!({"sessionUpdate": "agent_message_chunk", "content": {"text": "a"}}));
        di(json!({"sessionUpdate": "agent_message_chunk", "content": {"text": "b"}}));
        di(
            json!({"sessionUpdate": "tool_call", "toolCallId": "c", "title": "ls", "kind": "execute"}),
        );
        di(
            json!({"sessionUpdate": "tool_call_update", "toolCallId": "c", "status": "completed",
            "_meta": {"terminal_output_delta": {"data": "ok"}}}),
        );
        di(json!({"sessionUpdate": "agent_message_chunk", "content": {"text": "c"}}));
        let (c, _) = p.vaciar();
        let tipos: Vec<&str> = c.iter().map(|m| m["type"].as_str().unwrap()).collect();
        let s = "stream_event";
        assert_eq!(tipos, ["assistant", s, s, s, "acp_tool", "acp_tool", s, s]);
        assert_eq!(c[5]["title"], "Bash  ls");
        assert_eq!(c[5]["output"], "ok");
    }

    #[test]
    fn replayed_messages_are_not_joined() {
        let mut p = abierto();
        p.releer(true);
        for (id, t) in [("1", "a"), ("1", "b"), ("2", "c")] {
            p.del_agente(
                &json!({"method": "session/update", "params": {"sessionId": "s",
                "update": {"sessionUpdate": "user_message_chunk", "messageId": id,
                    "content": {"text": t}}}}),
            );
        }
        p.releer(false);
        let (c, _) = p.vaciar();
        let textos: Vec<&Value> = c.iter().map(|m| &m["message"]["content"]).collect();
        assert_eq!(textos[1..3], [&json!("ab"), &json!("c")]);
    }

    #[test]
    fn settings_use_the_agents_ids() {
        let mut p = abierto();
        p.del_chat(&json!({"type": "control_request", "request_id": "r",
            "request": {"subtype": "set_permission_mode", "mode": "b"}}));
        let (_, a) = p.vaciar();
        assert_eq!(a[0]["params"]["configId"], "m");
        p.del_agente(&json!({"id": a[0]["id"], "error": {"code": 1, "message": "no"}}));
        let (c, _) = p.vaciar();
        // the chat gets the real settings back, then the error
        assert_eq!(c[0]["mode"], "a");
        assert_eq!(c[1]["response"]["subtype"], "error");
        p.del_chat(&json!({"type": "control_request", "request_id": "r",
            "request": {"subtype": "set_model", "model": "b"}}));
        assert_eq!(p.vaciar().0[1]["response"]["subtype"], "error");
    }

    #[test]
    fn a_change_shows_only_what_differs() {
        let (a, b) = distinto("1\n2\n3\n4\n5\n6\n7", "1\n2\n3\nX\n5\n6\n7");
        assert_eq!((a.as_str(), b.as_str()), ("2\n3\n4\n5\n6", "2\n3\nX\n5\n6"));
        assert_eq!(distinto("a", "a\nb"), ("a".into(), "a\nb".into()));
    }
}
