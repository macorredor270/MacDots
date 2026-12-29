//! Answers what an MCP server asks the user in the middle of a tool call.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Map, Value, json};

use super::text::{envolver, limpio};
use super::ui::{ACENTO, GREY, ROJO, WHITE, cortar};

struct Campo {
    clave: String,
    titulo: String,
    tipo: String,
    obligatorio: bool,
    /// values to pick from; empty for a typed field
    opciones: Vec<Value>,
}

/// The request being answered, one field at a time.
pub struct Formulario {
    servidor: String,
    mensaje: String,
    url: String,
    campos: Vec<Campo>,
    indice: usize,
    fila: usize,
    escrito: String,
    error: &'static str,
    datos: Map<String, Value>,
}

impl Formulario {
    pub fn nuevo(r: &Value) -> Self {
        let texto = |v: &Value| limpio(v.as_str().unwrap_or(""));
        let esquema = &r["requested_schema"];
        let propiedades = esquema["properties"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        let orden: Vec<String> = match r["property_order"].as_array() {
            Some(a) => a
                .iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect(),
            None => propiedades.keys().cloned().collect(),
        };
        let campos = orden
            .into_iter()
            .filter_map(|clave| {
                let p = propiedades.get(&clave)?;
                let tipo = p["type"].as_str().unwrap_or("string").to_string();
                let opciones = if tipo == "boolean" {
                    vec![json!(true), json!(false)]
                } else {
                    p["enum"].as_array().cloned().unwrap_or_default()
                };
                let titulo = p["title"]
                    .as_str()
                    .or_else(|| p["description"].as_str())
                    .unwrap_or(&clave);
                Some(Campo {
                    titulo: limpio(titulo),
                    obligatorio: esquema["required"]
                        .as_array()
                        .is_some_and(|a| a.iter().any(|x| x == clave.as_str())),
                    clave,
                    tipo,
                    opciones,
                })
            })
            .collect();
        Formulario {
            servidor: texto(&r["mcp_server_name"]),
            mensaje: texto(&r["message"]),
            url: texto(&r["url"]),
            campos,
            indice: 0,
            fila: 0,
            escrito: String::new(),
            error: "",
            datos: Map::new(),
        }
    }

    pub fn pegar(&mut self, s: &str) {
        self.escrito.push_str(&limpio(&s.replace('\n', " ")));
    }

    /// (title, lines, line to keep visible)
    pub fn lineas(&self, n: usize) -> (String, Vec<String>, usize) {
        let mut out: Vec<String> = envolver(&self.mensaje, n)
            .into_iter()
            .map(|l| format!("\x1b[1m{WHITE}{l}\x1b[22m"))
            .collect();
        // shown whole: the user decides whether to open it
        out.extend(
            envolver(&self.url, n)
                .into_iter()
                .filter(|l| !l.is_empty())
                .map(|l| format!("{ACENTO}{l}")),
        );
        let mut foco = 0;
        if let Some(c) = self.campos.get(self.indice) {
            out.push(String::new());
            out.push(format!(
                "{GREY}{} ({}/{}){}",
                cortar(&c.titulo, n.saturating_sub(12)),
                self.indice + 1,
                self.campos.len(),
                if c.obligatorio { " *" } else { "" }
            ));
            foco = out.len();
            if c.opciones.is_empty() {
                out.push(format!("{ACENTO}❯ {WHITE}{}▏", self.escrito));
            }
            for (i, o) in c.opciones.iter().enumerate() {
                let t = o.as_str().map_or_else(|| o.to_string(), limpio);
                let (marca, color) = if i == self.fila {
                    foco = out.len();
                    ("❯ ", ACENTO)
                } else {
                    ("  ", WHITE)
                };
                out.push(format!("{color}{marca}{}", cortar(&t, n - 2)));
            }
            if !self.error.is_empty() {
                out.push(format!("{ROJO}{}", self.error));
            }
        }
        (format!("{} pregunta", self.servidor), out, foco)
    }

    /// `Some(answers)` once every field is filled and Enter is pressed.
    pub fn tecla(&mut self, k: KeyEvent) -> Option<Value> {
        let Some(c) = self.campos.get(self.indice) else {
            return (k.code == KeyCode::Enter).then(|| json!({}));
        };
        match k.code {
            KeyCode::Up => self.fila = self.fila.saturating_sub(1),
            KeyCode::Down => self.fila = (self.fila + 1).min(c.opciones.len().saturating_sub(1)),
            KeyCode::Backspace => {
                self.escrito.pop();
            }
            KeyCode::Char(x) if !k.modifiers.contains(KeyModifiers::CONTROL) => {
                self.escrito.push(x)
            }
            KeyCode::Enter => {
                let t = self.escrito.trim();
                let valor = if !c.opciones.is_empty() {
                    c.opciones.get(self.fila).cloned()
                } else if t.is_empty() {
                    None
                } else {
                    let v = match c.tipo.as_str() {
                        "integer" => t.parse::<i64>().ok().map(Value::from),
                        "number" => t.parse::<f64>().ok().map(Value::from),
                        _ => Some(json!(t)),
                    };
                    if v.is_none() {
                        self.error = "tiene que ser un número";
                        return None;
                    }
                    v
                };
                match valor {
                    Some(v) => {
                        self.datos.insert(c.clave.clone(), v);
                    }
                    None if c.obligatorio => {
                        self.error = "este dato es obligatorio";
                        return None;
                    }
                    None => {}
                }
                (self.indice, self.fila, self.error) = (self.indice + 1, 0, "");
                self.escrito.clear();
                if self.indice == self.campos.len() {
                    return Some(Value::Object(std::mem::take(&mut self.datos)));
                }
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_typed_and_picked_fields() {
        let r = json!({"mcp_server_name": "s", "message": "m", "requested_schema": {
            "properties": {"n": {"type": "integer"}, "ok": {"type": "boolean"}},
            "required": ["n"]}, "property_order": ["n", "ok"]});
        let mut f = Formulario::nuevo(&r);
        let mut k = |c| f.tecla(KeyEvent::new(c, KeyModifiers::NONE));
        assert!(k(KeyCode::Enter).is_none());
        k(KeyCode::Char('x'));
        assert!(k(KeyCode::Enter).is_none());
        k(KeyCode::Backspace);
        k(KeyCode::Char('7'));
        k(KeyCode::Enter);
        k(KeyCode::Down);
        assert_eq!(k(KeyCode::Enter), Some(json!({"n": 7, "ok": false})));
    }
}
