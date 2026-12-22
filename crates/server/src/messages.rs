//! What is said. The server cannot read the direct messages: they arrive encrypted.

use std::collections::BTreeSet;

use rusqlite::{OptionalExtension, Params, Row};
use serde_json::{Value, json};

use crate::{
    accounts::User,
    community::{Community, now},
    limits, note,
    refusal::{Answer, refuse, refuse_for},
    text::clean_lines,
};

pub const AGE_HEADER: &str = "-----BEGIN AGE ENCRYPTED FILE-----";
const COLUMNS: &str = "n, t, de, para, texto, cifrado, archivo, editado";

pub struct Message {
    pub number: i64,
    pub time: f64,
    pub from: String,
    pub to: Option<String>,
    pub text: String,
    sealed: String,
    pub file: Option<String>,
    edited: f64,
}

impl Message {
    fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            number: row.get(0)?,
            time: row.get(1)?,
            from: row.get(2)?,
            to: row.get(3)?,
            text: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
            sealed: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
            file: row.get(6)?,
            edited: row.get::<_, Option<f64>>(7)?.unwrap_or(0.0),
        })
    }
}

/// What a message says: `text` in the channel, `sealed` in a direct one.
#[derive(Default)]
pub struct Content {
    pub text: String,
    pub sealed: String,
    pub file: Option<String>,
}

impl Content {
    fn read(data: &Value, direct: bool) -> Answer<Self> {
        if direct {
            return match data["cifrado"].as_str().filter(|sealed| is_sealed(sealed)) {
                Some(sealed) => Ok(Self {
                    sealed: sealed.into(),
                    ..Self::default()
                }),
                None => refuse(400, "un directo debe ir cifrado"),
            };
        }
        let text = clean_lines(&data["texto"], limits::TEXT);
        if text.is_empty() {
            return refuse(400, "mensaje vacío");
        }
        Ok(Self {
            text,
            ..Self::default()
        })
    }
}

pub fn is_sealed(text: &str) -> bool {
    text.starts_with(AGE_HEADER) && text.len() <= limits::SEALED
}

impl Community {
    pub fn messages(&self, rest: &str, params: impl Params) -> Answer<Vec<Message>> {
        let sql = format!("SELECT {COLUMNS} FROM mensajes {rest}");
        let mut statement = self.db.prepare_cached(&sql)?;
        let messages = statement.query_map(params, Message::read)?;
        Ok(messages.collect::<Result<_, _>>()?)
    }

    pub fn message(&self, number: i64) -> Answer<Message> {
        let found = self.messages("WHERE n=?", [number])?.pop();
        found.map_or_else(|| refuse(404, "no existe ese mensaje"), Ok)
    }

    pub fn json(&self, message: &Message) -> Answer<Value> {
        let file = match &message.file {
            None => None,
            Some(id) => {
                let sql = "SELECT nombre, bytes, imagen FROM archivos WHERE id=?";
                let file = self.db.query_row(sql, [id], |row| {
                    Ok(json!({
                        "id": id,
                        "nombre": row.get::<_, String>(0)?,
                        "bytes": row.get::<_, i64>(1)?,
                        "imagen": row.get::<_, bool>(2)?,
                    }))
                });
                file.optional()?
            }
        };
        Ok(json!({
            "n": message.number,
            "t": message.time as u64,
            "de": message.from,
            "para": message.to,
            "texto": message.text,
            "cifrado": message.sealed,
            "archivo": file,
            "editado": message.edited as u64,
        }))
    }

    /// The other person of a direct message; nobody in the channel.
    pub fn recipient(&self, user: &User, to: &str) -> Answer<Option<String>> {
        if to.is_empty() {
            return Ok(None);
        }
        if user.missing() > 0 {
            let reason = "cuenta nueva: los directos se activan enseguida";
            return refuse_for(403, reason, user.missing());
        }
        if to == user.uid || self.user(to)?.is_none() {
            return refuse(404, "no existe esa persona");
        }
        let sql = "SELECT EXISTS(SELECT 1 FROM bloqueos WHERE uid=? AND otro=?)";
        if self.value(sql, [to, &user.uid])? {
            return refuse(403, "no puedes escribir a esta persona");
        }
        Ok(Some(to.into()))
    }

    pub fn pace(&mut self, uid: &str, address: &str) -> Answer<()> {
        self.throttle(format!("d{}", self.origin(address)), 30.0, 1.0)?;
        self.throttle(format!("m{uid}"), limits::BURST, limits::PACE)
    }

    pub fn write(&mut self, user: &User, data: &Value, address: &str) -> Answer<Value> {
        let to = self.recipient(user, data["para"].as_str().unwrap_or_default())?;
        let content = Content::read(data, to.is_some())?;
        let said = content.text.to_lowercase();
        let repeated = |(last, at): &(String, f64)| *last == said && now() - at < 60.0;
        if to.is_none() && self.recent.get(&user.uid).is_some_and(repeated) {
            return refuse_for(429, "ese mensaje ya lo has enviado", 30);
        }
        self.pace(&user.uid, address)?;
        if to.is_none() {
            self.recent.insert(user.uid.clone(), (said, now()));
        }
        self.add(&user.uid, to.as_deref(), &content)
    }

    pub fn add(&mut self, uid: &str, to: Option<&str>, content: &Content) -> Answer<Value> {
        self.db.execute(
            "INSERT INTO mensajes(t, de, para, texto, cifrado, archivo) VALUES(?, ?, ?, ?, ?, ?)",
            (
                now(),
                uid,
                to,
                &content.text,
                &content.sealed,
                &content.file,
            ),
        )?;
        let number = self.db.last_insert_rowid();
        self.db.execute(
            "DELETE FROM mensajes WHERE n <= ?",
            [number - limits::MESSAGES],
        )?;
        let message = self.json(&self.message(number)?)?;
        let author = self.profile(uid)?;
        let event = json!({ "mensaje": message, "autor": author });
        self.tell_about("mensaje", &event, uid, to)?;
        match (to, &content.file) {
            // Its own line has more.
            (_, Some(_)) => {}
            (Some(to), _) => {
                note!("directo", "n": number, "de": uid, "para": to, "bytes_cifrados": content.sealed.len());
            }
            (None, _) => {
                note!("mensaje", "n": number, "uid": uid, "apodo": author["apodo"], "texto": content.text);
            }
        }
        Ok(message)
    }

    /// Only the text: files cannot be edited.
    pub fn edit(&mut self, user: &User, number: i64, data: &Value) -> Answer<Value> {
        let old = self.message(number)?;
        if old.from != user.uid {
            return refuse(404, "no existe ese mensaje");
        }
        if old.file.is_some() {
            return refuse(400, "los archivos no se pueden editar");
        }
        if now() - old.time > limits::EDITION {
            return refuse(403, "ya no se puede editar");
        }
        self.throttle(format!("ed{}", user.uid), 10.0, 3.0)?;
        let content = Content::read(data, old.to.is_some())?;
        if old.to.is_none() && content.text == old.text {
            note!("edicion-sin-cambios", "n": number, "uid": user.uid);
            return self.json(&old);
        }
        self.db.execute(
            "UPDATE mensajes SET texto=?, cifrado=?, editado=? WHERE n=?",
            (&content.text, &content.sealed, now(), number),
        )?;
        let message = self.json(&self.message(number)?)?;
        let event = json!({ "mensaje": message });
        self.tell_about("editado", &event, &user.uid, old.to.as_deref())?;
        if old.to.is_some() {
            note!("edicion", "n": number, "uid": user.uid, "directo": true, "bytes_cifrados": content.sealed.len());
        } else {
            note!("edicion", "n": number, "uid": user.uid, "antes": old.text, "despues": content.text);
        }
        Ok(message)
    }

    /// Nothing of this is kept.
    pub fn typing(&mut self, user: &User, data: &Value) -> Answer<()> {
        self.throttle(format!("t{}", user.uid), 6.0, 1.5)?;
        let to = data["para"].as_str().filter(|to| !to.is_empty());
        if let Some(to) = to
            && self.user(to)?.is_none()
        {
            return refuse(404, "no existe esa persona");
        }
        let event = json!({ "uid": user.uid, "para": to });
        self.tell_about("escribiendo", &event, &user.uid, to)
    }

    pub fn delete(&mut self, messages: &[Message], why: &str) -> Answer<()> {
        if messages.is_empty() {
            return Ok(());
        }
        for message in messages {
            let text = message.to.is_none().then_some(&message.text);
            note!("borrado", "n": message.number, "de": message.from, "motivo": why, "archivo": message.file, "texto": text);
            if let Some(id) = &message.file {
                self.delete_file(id)?;
            }
            for table in ["mensajes", "denuncias"] {
                self.db
                    .execute(&format!("DELETE FROM {table} WHERE n=?"), [message.number])?;
            }
        }
        let numbers: Vec<_> = messages.iter().map(|message| message.number).collect();
        self.tell("borrado", &json!({ "n": numbers }));
        Ok(())
    }

    pub fn expire(&mut self) -> Answer<()> {
        let limit = now() - limits::EXPIRY;
        let old = self.messages("WHERE t < ?", [limit])?;
        self.delete(&old, "caducidad")?;
        for id in self.list::<String>("SELECT id FROM archivos WHERE t < ?", [limit])? {
            self.delete_file(&id)?;
        }
        self.db
            .execute("DELETE FROM subidas WHERE t < ?", [now() - limits::DAY])?;
        let away = [now() - 3.0 * limits::EXPIRY];
        for uid in self.list::<String>("SELECT uid FROM usuarios WHERE visto < ?", away)? {
            let avatar = self.dir.join("avatares").join(&uid);
            if avatar.exists() {
                std::fs::remove_file(avatar)?;
            }
            self.db
                .execute("DELETE FROM usuarios WHERE uid=?", [&uid])?;
            note!("usuario-caducado", "uid": uid);
        }
        Ok(())
    }

    pub fn denounce(&mut self, user: &User, data: &Value) -> Answer<()> {
        let message = self.message(data["n"].as_i64().unwrap_or(0))?;
        let theirs = message.to.as_ref().is_none_or(|to| *to == user.uid);
        if !theirs || message.from == user.uid {
            return refuse(404, "no existe ese mensaje");
        }
        // Otherwise three new accounts would be enough to silence anyone.
        if user.missing() > 0 {
            return refuse_for(403, "cuenta nueva", user.missing());
        }
        let number = message.number;
        self.db.execute(
            "INSERT OR IGNORE INTO denuncias VALUES(?, ?)",
            (number, &user.uid),
        )?;
        let total = self.reports_of(number)?;
        note!("denuncia", "n": number, "uid": user.uid, "autor": message.from, "total": total);
        if total >= limits::REPORTS {
            self.delete(&[message], "denuncias")?;
        }
        Ok(())
    }

    pub fn reports_of(&self, number: i64) -> Answer<i64> {
        Ok(self.value("SELECT COUNT(*) FROM denuncias WHERE n=?", [number])?)
    }

    /// Everything someone needs when they arrive.
    pub fn greeting(&self, user: &User) -> Answer<Value> {
        let uid = &user.uid;
        let blocked = self.blocked(uid)?;
        let mut messages = self.messages("WHERE para IS NULL ORDER BY n DESC LIMIT 100", [])?;
        messages.extend(self.messages(
            "WHERE para=?1 OR (de=?1 AND para IS NOT NULL) ORDER BY n DESC LIMIT 200",
            [uid],
        )?);
        messages.retain(|message| !blocked.contains(&message.from));
        messages.sort_by_key(|message| message.number);
        let known: BTreeSet<&String> = messages
            .iter()
            .flat_map(|message| [Some(&message.from), message.to.as_ref()])
            .flatten()
            .chain(self.flows.keys())
            .chain(&blocked)
            .collect();
        let list: Answer<Vec<_>> = messages.iter().map(|message| self.json(message)).collect();
        Ok(json!({
            "espera": user.missing(),
            "yo": self.profile(uid)?,
            "usuarios": self.profiles(known)?,
            "conectados": self.flows.keys().collect::<Vec<_>>(),
            "mensajes": list?,
            "bloqueados": blocked,
            "aviso": self.announcement(),
            "cliente_minimo": self.oldest_client,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::tests::Sandbox;

    #[test]
    fn everything_expires() {
        let mut sandbox = Sandbox::new("expiry");
        sandbox.person("a", 0.0);
        let community = &mut sandbox.0;
        let content = |file: &str| Content {
            text: "x".into(),
            file: Some(file.into()),
            ..Content::default()
        };
        for id in ["old", "new"] {
            std::fs::write(community.dir.join("archivos").join(id), "x").unwrap();
            let sql = "INSERT INTO archivos VALUES(?, 'a', NULL, 'n', 1, 0, ?)";
            community.db.execute(sql, (id, now())).unwrap();
            community.add("a", None, &content(id)).unwrap();
        }
        let old = now() - limits::EXPIRY - 1.0;
        let sql = "UPDATE mensajes SET t=? WHERE archivo='old'";
        community.db.execute(sql, [old]).unwrap();
        community.expire().unwrap();
        let left = community.messages("", []).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].file.as_deref(), Some("new"));
        assert!(!community.dir.join("archivos/old").exists());
        assert!(community.dir.join("archivos/new").exists());
        assert!(community.user("a").unwrap().is_some());

        let away = now() - 3.0 * limits::EXPIRY - 1.0;
        let sql = "UPDATE usuarios SET visto=?";
        community.db.execute(sql, [away]).unwrap();
        community.expire().unwrap();
        assert!(community.user("a").unwrap().is_none());
    }
}
