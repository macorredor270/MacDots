//! What only the owner of the server can do.

use serde_json::{Value, json};

use crate::{
    community::Community,
    limits, note,
    refusal::{Answer, refuse},
};

impl Community {
    pub fn moderate(&mut self, order: &Value) -> Answer<Value> {
        let (number, text) = (&order["n"], &order["texto"]);
        let done = json!({ "ok": true });
        match order["accion"].as_str().unwrap_or_default() {
            "resumen" => {
                if text == "reiniciar" {
                    self.db
                        .execute("DELETE FROM meta WHERE k IN ('pico', 'pico_t')", [])?;
                    note!("pico-reiniciado");
                }
                let mut summary = self.summary()?;
                summary["conectados"] = self.flows.len().into();
                summary["pico"] = self.peak()?.into();
                summary["pico_cuando"] = self.peak_time()?.into();
                summary["usuarios"] = self.users()?.into();
                Ok(summary)
            }
            "fallos" => Ok(json!({ "fallos": self.failure_list()? })),
            "pendientes" => self.pending(),
            "issue" => match (number.as_str(), text.as_str()) {
                (Some(signature), Some(url)) if url.starts_with("https://github.com/") => {
                    self.issue_opened(signature, url)?;
                    note!("incidencia", "firma": signature, "url": url);
                    Ok(done)
                }
                _ => refuse(400, "falta la incidencia"),
            },
            "comentado" => match (number.as_str(), text.as_i64()) {
                (Some(signature), Some(times)) => {
                    self.issue_commented(signature, times)?;
                    Ok(done)
                }
                _ => refuse(400, "falta la incidencia"),
            },
            "aviso" => Ok(json!({ "aviso": self.announce(text)? })),
            "estado" => Ok(json!({
                "archivos": self.occupied()?,
                "tope": limits::TOTAL,
                "usuarios": self.users()?,
                "conectados": self.flows.len(),
            })),
            "listar" => Ok(json!({ "mensajes": self.last_messages()? })),
            action @ ("borrar" | "vetar") => {
                let message = self.message(number.as_i64().unwrap_or(0))?;
                note!("moderacion", "accion": action, "n": number);
                if action == "borrar" {
                    self.delete(&[message], "moderación")?;
                } else {
                    self.ban(&message.from)?;
                }
                Ok(done)
            }
            _ => refuse(400, "acción desconocida"),
        }
    }

    fn users(&self) -> Answer<i64> {
        Ok(self.value("SELECT COUNT(*) FROM usuarios", [])?)
    }

    fn last_messages(&self) -> Answer<Vec<Value>> {
        let last = self.messages("WHERE para IS NULL ORDER BY n DESC LIMIT 50", [])?;
        last.iter()
            .rev()
            .map(|message| {
                let mut json = self.json(message)?;
                json["apodo"] = self.profile(&message.from)?["apodo"].take();
                json["denuncias"] = self.reports_of(message.number)?.into();
                Ok(json)
            })
            .collect()
    }

    /// The person and the address they registered from.
    fn ban(&mut self, uid: &str) -> Answer<()> {
        let origin = self
            .user(uid)?
            .map_or_else(|| uid.into(), |user| user.origin);
        for key in [uid, &origin] {
            self.db
                .execute("INSERT OR IGNORE INTO vetos VALUES(?)", [key])?;
        }
        note!("veto", "uid": uid, "origen": origin);
        let messages = self.messages("WHERE de=?", [uid])?;
        self.delete(&messages, "veto")?;
        self.hang_up(Some(uid));
        Ok(())
    }
}
