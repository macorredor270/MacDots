//! Who each one is: a key that only their computer has, a nick and a proof of work.

use rusqlite::OptionalExtension;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    community::{Community, now, random},
    limits, note,
    refusal::{Answer, refuse, refuse_for},
    text::{clean, hexadecimal},
};

pub struct User {
    pub uid: String,
    pub created: f64,
    pub origin: String,
}

impl User {
    /// Seconds a new account still has to wait.
    pub fn missing(&self) -> u64 {
        (limits::NEW_ACCOUNT - (now() - self.created))
            .ceil()
            .max(0.0) as u64
    }
}

/// What someone wants to change of their profile.
#[derive(Debug, Default)]
struct Changes {
    nick: Option<String>,
    phrase: Option<String>,
    key: Option<String>,
}

impl Changes {
    fn read(data: &Value) -> Answer<Self> {
        let key = match data.get("publica") {
            None => None,
            Some(key) => match key.as_str() {
                Some(key) if key.is_empty() || age_key(key) => Some(key.to_string()),
                _ => return refuse(400, "clave pública no válida"),
            },
        };
        let nick = data.get("apodo").map(|nick| match clean(nick, 16) {
            nick if nick.is_empty() => "anon".into(),
            nick => nick,
        });
        Ok(Self {
            nick,
            phrase: data.get("frase").map(|phrase| clean(phrase, 80)),
            key,
        })
    }
}

fn age_key(key: &str) -> bool {
    key.len() == 62
        && key.starts_with("age1")
        && key
            .bytes()
            .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase())
}

impl Community {
    pub fn uid(&self, key: &str) -> Answer<String> {
        if !hexadecimal(key, 64) {
            return refuse(401, "clave no válida");
        }
        Ok(self.fingerprint(&format!("u{key}"))[..16].into())
    }

    fn banned(&self, uid: &str, origin: &str) -> Answer<bool> {
        let sql = "SELECT EXISTS(SELECT 1 FROM vetos WHERE clave IN (?, ?))";
        Ok(self.value(sql, [uid, origin])?)
    }

    pub fn user(&self, uid: &str) -> Answer<Option<User>> {
        let sql = "SELECT creado, COALESCE(origen, '') FROM usuarios WHERE uid=?";
        let user = self.db.query_row(sql, [uid], |row| {
            Ok(User {
                uid: uid.into(),
                created: row.get(0)?,
                origin: row.get(1)?,
            })
        });
        Ok(user.optional()?)
    }

    /// Who makes a request.
    pub fn enter(&self, key: &str, address: &str) -> Answer<User> {
        let Some(user) = self.user(&self.uid(key)?)? else {
            return refuse(401, "sin registrar");
        };
        if self.banned(&user.uid, &self.origin(address))? {
            return refuse(403, "vetado");
        }
        self.db.execute(
            "UPDATE usuarios SET visto=? WHERE uid=?",
            (now(), &user.uid),
        )?;
        Ok(user)
    }

    /// It is signed: nothing has to be remembered until it is solved.
    pub fn challenge(&self) -> Answer<Value> {
        let base = format!("{}.{}", now() as u64 + 300, random(8)?);
        let signature = self.fingerprint(&format!("r{base}"));
        Ok(json!({ "reto": format!("{base}.{}", &signature[..32]), "bits": limits::BITS }))
    }

    fn check_challenge(&mut self, challenge: &Value, solution: &Value) -> Answer<()> {
        let (Some(challenge), Some(solution)) = (challenge.as_str(), solution.as_str()) else {
            return refuse(400, "falta la prueba");
        };
        let (base, signature) = challenge.rsplit_once('.').unwrap_or_default();
        // Compared as fingerprints, so the time it takes says nothing.
        let own = self.fingerprint(&format!("r{base}"));
        if solution.len() > 32 || self.fingerprint(signature) != self.fingerprint(&own[..32]) {
            return refuse(400, "prueba no válida");
        }
        let now = now();
        let ends = base.split('.').next().and_then(|ends| ends.parse().ok());
        let ends: f64 = ends.unwrap_or(0.0);
        self.used_challenges.retain(|_, ends| *ends > now);
        if ends < now || self.used_challenges.contains_key(challenge) {
            return refuse(400, "prueba caducada");
        }
        if !solves(challenge, solution, limits::BITS) {
            return refuse(400, "prueba sin resolver");
        }
        self.used_challenges.insert(challenge.into(), ends);
        Ok(())
    }

    pub fn register(&mut self, key: &str, data: &Value, address: &str) -> Answer<Value> {
        let (uid, origin) = (self.uid(key)?, self.origin(address));
        if self.banned(&uid, &origin)? {
            return refuse(403, "vetado");
        }
        // Before creating anything: no half accounts.
        let changes = Changes::read(data)?;
        if self.user(&uid)?.is_none() {
            self.check_challenge(&data["reto"], &data["solucion"])?;
            let now = now();
            let today = self.registrations.entry(origin.clone()).or_default();
            today.retain(|at| now - at < limits::DAY);
            if today.len() >= limits::REGISTRATIONS {
                return refuse_for(429, "demasiados registros", 3600);
            }
            today.push(now);
            self.db.execute(
                "INSERT INTO usuarios(uid, apodo, creado, visto, origen) VALUES(?1, 'anon', ?2, ?2, ?3)",
                (&uid, now, &origin),
            )?;
            note!("registro", "uid": uid, "origen": origin[..8]);
        }
        self.save_changes(&uid, &changes)?;
        self.profile(&uid)
    }

    pub fn edit_profile(&mut self, uid: &str, data: &Value) -> Answer<Value> {
        self.save_changes(uid, &Changes::read(data)?)?;
        self.tell_profile(uid)
    }

    fn save_changes(&self, uid: &str, changes: &Changes) -> Answer<()> {
        let Changes { nick, phrase, key } = changes;
        if nick.is_none() && phrase.is_none() && key.is_none() {
            return Ok(());
        }
        self.db.execute(
            "UPDATE usuarios SET apodo=COALESCE(?, apodo), frase=COALESCE(?, frase),
             publica=COALESCE(?, publica) WHERE uid=?",
            (nick, phrase, key, uid),
        )?;
        note!("perfil", "uid": uid, "apodo": nick, "frase": phrase, "clave_age": key.as_ref().map(|_| true));
        Ok(())
    }

    /// Another picture is in its file: whoever has the old one will ask for it.
    pub fn new_avatar(&mut self, uid: &str) -> Answer<Value> {
        self.db
            .execute("UPDATE usuarios SET avatar=avatar+1 WHERE uid=?", [uid])?;
        self.tell_profile(uid)
    }

    fn tell_profile(&mut self, uid: &str) -> Answer<Value> {
        let profile = self.profile(uid)?;
        self.tell("perfil", &json!({ "usuario": profile }));
        Ok(profile)
    }

    pub fn profile(&self, uid: &str) -> Answer<Value> {
        let sql = "SELECT apodo, frase, publica, avatar FROM usuarios WHERE uid=?";
        let profile = self.db.query_row(sql, [uid], |row| {
            let text = |index| {
                let text: rusqlite::Result<Option<String>> = row.get(index);
                text.map(Option::unwrap_or_default)
            };
            Ok(json!({
                "uid": uid,
                "apodo": text(0)?,
                "marca": &uid[..4.min(uid.len())],
                "frase": text(1)?,
                "publica": text(2)?,
                "avatar": row.get::<_, Option<i64>>(3)?.unwrap_or(0),
            }))
        });
        Ok(profile.optional()?.unwrap_or_else(|| {
            json!({
                "uid": uid, "apodo": "anon", "marca": &uid[..4.min(uid.len())],
                "frase": "", "publica": "", "avatar": 0
            })
        }))
    }

    pub fn profiles<'a>(&self, uids: impl IntoIterator<Item = &'a String>) -> Answer<Vec<Value>> {
        uids.into_iter().map(|uid| self.profile(uid)).collect()
    }

    // Who does not want to know about whom.

    pub fn blocked(&self, uid: &str) -> Answer<Vec<String>> {
        Ok(self.list("SELECT otro FROM bloqueos WHERE uid=? ORDER BY otro", [uid])?)
    }

    pub fn block(&self, uid: &str, data: &Value) -> Answer<Value> {
        let other = data["uid"].as_str().unwrap_or_default();
        if other == uid || self.user(other)?.is_none() {
            return refuse(404, "no existe esa persona");
        }
        let on = data["bloquear"].as_bool().unwrap_or(false);
        let sql = if on {
            "INSERT OR IGNORE INTO bloqueos VALUES(?, ?)"
        } else {
            "DELETE FROM bloqueos WHERE uid=? AND otro=?"
        };
        self.db.execute(sql, [uid, other])?;
        note!(if on { "bloqueo" } else { "desbloqueo" }, "uid": uid, "otro": other);
        Ok(json!({ "bloqueados": self.blocked(uid)? }))
    }
}

/// The summary of the two has to start with so many zero bits.
fn solves(challenge: &str, solution: &str, bits: u32) -> bool {
    let summary = Sha256::digest(format!("{challenge}:{solution}"));
    let first = u32::from_be_bytes([summary[0], summary[1], summary[2], summary[3]]);
    first.leading_zeros() >= bits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::tests::Sandbox;

    #[test]
    fn a_challenge_works_once_and_only_if_it_is_ours() {
        let mut sandbox = Sandbox::new("challenge");
        let challenge = sandbox.0.challenge().unwrap()["reto"].clone();
        let text = challenge.as_str().unwrap();
        let solution = (0u64..)
            .map(|number| number.to_string())
            .find(|number| solves(text, number, limits::BITS))
            .unwrap();
        let mut check = |challenge: Value| {
            sandbox
                .0
                .check_challenge(&challenge, &json!(solution))
                .map_err(|refusal| refusal.reason)
        };
        assert_eq!(check(json!(null)).unwrap_err(), "falta la prueba");
        assert_eq!(check(json!("9e9.a.b")).unwrap_err(), "prueba no válida");
        check(challenge.clone()).unwrap();
        assert_eq!(check(challenge).unwrap_err(), "prueba caducada");
    }

    #[test]
    fn a_profile_is_cleaned() {
        let changes =
            Changes::read(&json!({ "apodo": "mi\u{202e}ke\n", "frase": "x".repeat(200) })).unwrap();
        assert_eq!(changes.nick.unwrap(), "mike");
        assert_eq!(changes.phrase.unwrap().len(), 80);
        assert!(Changes::read(&json!({ "publica": "no" })).is_err());
        assert!(Changes::read(&json!({ "publica": format!("age1{}", "q".repeat(58)) })).is_ok());
    }
}
