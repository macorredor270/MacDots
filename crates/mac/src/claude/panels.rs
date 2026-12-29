//! The `/` command menu and the screen that answers `AskUserQuestion`.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Map, Value, json};

use super::agents::CLAUDE;
use super::edit::Editor;
use super::native;
use super::text::{envolver, limpio};
use super::ui::{ACENTO, DIM, GREY, WHITE, cortar};

/// Commands handled here rather than by the engine.
pub const PROPIOS: [(&str, &str); 21] = [
    ("agent", "cambiar de agente"),
    ("login", "vincular una cuenta"),
    ("model", "cambiar de modelo"),
    ("plan", "modo plan (admite texto detrás)"),
    ("manual", "preguntar antes de cada permiso"),
    ("acceptEdits", "aceptar ediciones sin preguntar"),
    ("auto", "modo automático"),
    ("bypassPermissions", "saltarse todos los permisos"),
    ("theme", "cambiar de tema de color"),
    ("vim", "activar o quitar las teclas de vim"),
    ("resume", "retomar otra sesión"),
    ("rewind", "volver a un punto anterior"),
    ("rename", "renombrar la sesión"),
    ("copy", "copiar la última respuesta"),
    ("export", "guardar la conversación en un archivo"),
    ("btw", "preguntar aparte sin cortar el turno"),
    ("tasks", "tareas en marcha"),
    ("stop", "parar una tarea (número de /tasks)"),
    ("terminal", "abrir la sesión en la terminal del agente"),
    ("help", "atajos y comandos"),
    ("salir", "cerrar el chat"),
];

/// The same, for agents other than Claude.
const DE_OTROS: [(&str, &str); 15] = [
    ("agent", "cambiar de agente"),
    ("login", "vincular una cuenta"),
    ("model", "cambiar de modelo"),
    ("effort", "cambiar el esfuerzo"),
    ("mode", "cambiar de modo o de permisos"),
    ("config", "otras opciones del agente"),
    ("new", "empezar una sesión nueva"),
    ("resume", "retomar otra sesión"),
    ("copy", "copiar la última respuesta"),
    ("export", "guardar la conversación en un archivo"),
    ("theme", "cambiar de tema de color"),
    ("vim", "activar o quitar las teclas de vim"),
    ("terminal", "abrir la sesión en la terminal del agente"),
    ("help", "atajos y comandos"),
    ("salir", "cerrar el chat"),
];

/// (text to insert, description) for what is being typed; empty when no menu applies.
pub fn sugerencias(
    texto: &str,
    comandos: &[(String, String)],
    modelos: &[(String, String)],
    agente: &str,
) -> Vec<(String, String)> {
    let Some(resto) = texto.strip_prefix('/') else {
        return vec![];
    };
    if let Some(filtro) = resto.strip_prefix("model ") {
        let filtro = filtro.trim();
        let mut lista: Vec<&(String, String)> =
            modelos.iter().filter(|(v, _)| v.contains(filtro)).collect();
        // an exact name stays first, so Enter does not swap it for a longer one
        lista.sort_by_key(|(v, _)| v != filtro);
        let exacto = lista.first().is_some_and(|(v, _)| v == filtro);
        return lista
            .into_iter()
            .take(if exacto { 1 } else { usize::MAX })
            .map(|(v, d)| (format!("/model {v}"), d.clone()))
            .collect();
    }
    if resto.contains(char::is_whitespace) {
        return vec![];
    }
    let nuestros = if agente == CLAUDE {
        &PROPIOS[..]
    } else {
        &DE_OTROS
    };
    let propios = nuestros.iter().map(|(n, d)| (n.to_string(), d.to_string()));
    let ajenos = comandos
        .iter()
        .filter(|(n, _)| !nuestros.iter().any(|(p, _)| p == n))
        .cloned();
    let suyos = native::comandos(agente)
        .filter(|(n, _)| !comandos.iter().any(|c| c.0 == *n))
        .map(|(n, d)| (n.to_string(), format!("{d}  ·  en su terminal")));
    let mut todos: Vec<(String, String)> = propios
        .chain(ajenos)
        .chain(suyos)
        .filter(|(n, _)| n.contains(resto))
        .collect();
    // names that start with what was typed go first
    todos.sort_by_key(|(n, _)| !n.starts_with(resto));
    todos
        .into_iter()
        .map(|(n, d)| (format!("/{n}"), d))
        .collect()
}

/// A command as the menu shows it: Codex names apps by a long number that says nothing.
pub fn visible(nombre: &str) -> String {
    match nombre.split_once("$app-").zip(nombre.split_once(':')) {
        Some(((antes, _), (_, propio))) => format!("{antes}$app:{propio}"),
        None => nombre.into(),
    }
}

/// Answering state for the question box; `fila == opciones` is the free text row.
#[derive(Default)]
pub struct Pregunta {
    indice: usize,
    fila: usize,
    marcadas: Vec<bool>,
    otra: Editor,
    respuestas: Map<String, Value>,
}

impl Pregunta {
    pub fn pegar(&mut self, s: &str) {
        self.otra.pegar(s);
    }

    pub fn lineas(&self, entrada: &Value, n: usize) -> (String, Vec<String>, usize) {
        let q = &entrada["questions"][self.indice];
        let total = entrada["questions"].as_array().map_or(1, Vec::len);
        let titulo = format!(
            "{} ({}/{total})",
            limpio(q["header"].as_str().unwrap_or("Pregunta")),
            self.indice + 1
        );
        let mut out: Vec<String> = envolver(&limpio(q["question"].as_str().unwrap_or("")), n)
            .into_iter()
            .map(|l| format!("\x1b[1m{WHITE}{l}\x1b[22m"))
            .collect();
        out.push(String::new());
        let multi = q["multiSelect"] == true;
        let mut foco = out.len();
        let opciones = q["options"].as_array().cloned().unwrap_or_default();
        for (i, o) in opciones.iter().enumerate() {
            let marca = match (multi, self.marcadas.get(i) == Some(&true)) {
                (true, true) => "[x] ",
                (true, false) => "[ ] ",
                _ => "",
            };
            let (flecha, color) = if i == self.fila {
                ("❯ ", ACENTO)
            } else {
                ("  ", WHITE)
            };
            if i == self.fila {
                foco = out.len();
            }
            out.push(format!(
                "{color}{flecha}{marca}{}",
                cortar(&limpio(o["label"].as_str().unwrap_or("")), n - 6)
            ));
            if let Some(d) = o["description"].as_str().filter(|d| !d.is_empty()) {
                out.extend(
                    envolver(&limpio(d), n - 4)
                        .into_iter()
                        .map(|l| format!("{DIM}    {l}")),
                );
            }
        }
        let escrito: String = self.otra.t.iter().collect();
        let (flecha, color) = if self.fila == opciones.len() {
            ("❯ ", ACENTO)
        } else {
            ("  ", GREY)
        };
        if self.fila == opciones.len() {
            foco = out.len();
        }
        let otra = if escrito.is_empty() {
            "escribir otra respuesta…".to_string()
        } else {
            format!("{escrito}▏")
        };
        out.push(format!("{color}{flecha}{}", cortar(&otra, n - 2)));
        (titulo, out, foco)
    }

    /// `Some(input with answers)` once the last question is answered.
    pub fn tecla(&mut self, k: KeyEvent, entrada: &Value) -> Option<Value> {
        let q = &entrada["questions"][self.indice];
        let opciones = q["options"].as_array().map_or(0, Vec::len);
        let multi = q["multiSelect"] == true;
        self.marcadas.resize(opciones, false);
        match k.code {
            KeyCode::Up => self.fila = self.fila.saturating_sub(1),
            KeyCode::Down => self.fila = (self.fila + 1).min(opciones),
            KeyCode::Char(' ') if multi && self.fila < opciones => self.marcadas[self.fila] ^= true,
            KeyCode::Enter => {
                let etiqueta =
                    |i: usize| q["options"][i]["label"].as_str().unwrap_or("").to_string();
                let mut elegidas: Vec<String> = (0..opciones)
                    .filter(|&i| multi && self.marcadas[i])
                    .map(etiqueta)
                    .collect();
                if !self.otra.texto().is_empty() && (multi || self.fila == opciones) {
                    elegidas.push(self.otra.texto());
                } else if !multi && self.fila < opciones {
                    elegidas.push(etiqueta(self.fila));
                }
                if elegidas.is_empty() {
                    return None;
                }
                self.respuestas.insert(
                    q["question"].as_str().unwrap_or("").into(),
                    json!(elegidas.join(", ")),
                );
                if self.indice + 1 >= entrada["questions"].as_array().map_or(1, Vec::len) {
                    let mut lista = entrada.clone();
                    lista["answers"] = Value::Object(std::mem::take(&mut self.respuestas));
                    return Some(lista);
                }
                (self.indice, self.fila) = (self.indice + 1, 0);
                self.marcadas.clear();
                self.otra.limpiar();
            }
            // typing anywhere jumps to the free text row
            _ => {
                if matches!(k.code, KeyCode::Char(_)) {
                    self.fila = opciones;
                }
                self.otra.tecla(k, 60);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    #[test]
    fn menu_filters_commands_and_models() {
        let c = vec![("compact".to_string(), String::new())];
        let m = vec![("sonnet".to_string(), String::new())];
        assert_eq!(sugerencias("/comp", &c, &m, CLAUDE)[0].0, "/compact");
        assert_eq!(
            sugerencias("/model so", &c, &m, CLAUDE)[0].0,
            "/model sonnet"
        );
        let m2 = vec![
            ("claude-sonnet".to_string(), String::new()),
            ("sonnet".to_string(), String::new()),
        ];
        assert_eq!(
            sugerencias("/model sonnet", &c, &m2, CLAUDE),
            [("/model sonnet".to_string(), String::new())]
        );
        // an agent's own terminal offers /compact only when the agent does not
        let kilo = sugerencias("/comp", &c, &m, "kilo");
        assert_eq!(kilo, [("/compact".to_string(), String::new())]);
        assert!(
            sugerencias("/comp", &[], &m, "kilo")[0]
                .1
                .ends_with("en su terminal")
        );
        assert_eq!(visible("/$app-695b:setup"), "/$app:setup");
        assert_eq!(visible("/$canva:x"), "/$canva:x");
        assert!(sugerencias("hola /comp", &c, &m, CLAUDE).is_empty());
    }

    #[test]
    fn answers_every_question_before_replying() {
        let e = json!({"questions": [
            {"question": "a?", "options": [{"label": "x"}, {"label": "y"}]},
            {"question": "b?", "multiSelect": true, "options": [{"label": "z"}]}]});
        let k = |c| KeyEvent::new(c, KeyModifiers::NONE);
        let mut p = Pregunta::default();
        p.tecla(k(KeyCode::Down), &e);
        assert!(p.tecla(k(KeyCode::Enter), &e).is_none());
        p.tecla(k(KeyCode::Char(' ')), &e);
        let r = p.tecla(k(KeyCode::Enter), &e).unwrap();
        assert_eq!(r["answers"], json!({"a?": "y", "b?": "z"}));
    }
}
