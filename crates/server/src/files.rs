//! Shared files: how much fits, and who can have them.

use std::fs;

use rusqlite::OptionalExtension;
use serde_json::Value;

use crate::{
    accounts::User,
    community::{Community, now},
    limits::{self, MIB},
    messages::Content,
    note,
    refusal::{Answer, refuse, refuse_for},
    text::file_name,
};

pub struct Stored {
    pub name: String,
    pub image: bool,
}

/// A file that has arrived whole and waits in its place with another name.
pub struct Arrived<'a> {
    pub id: &'a str,
    pub name: &'a str,
    /// Its real name, encrypted. Only in a direct message.
    pub sealed: String,
    pub bytes: u64,
    pub image: bool,
}

impl Community {
    pub fn occupied(&self) -> Answer<u64> {
        let bytes: i64 = self.value("SELECT COALESCE(SUM(bytes), 0) FROM archivos", [])?;
        Ok(bytes.unsigned_abs())
    }

    fn uploaded_today(&self, column: &str, value: &str) -> Answer<u64> {
        let sql = format!("SELECT COALESCE(SUM(bytes), 0) FROM subidas WHERE {column}=? AND t > ?");
        let bytes: i64 = self.value(&sql, (value, now() - limits::DAY))?;
        Ok(bytes.unsigned_abs())
    }

    /// Before reading it, so that it does not travel for nothing.
    pub fn admit(
        &self,
        user: &User,
        to: &str,
        bytes: u64,
        address: &str,
    ) -> Answer<Option<String>> {
        if user.missing() > 0 {
            let reason = "cuenta nueva: los archivos se activan enseguida";
            return refuse_for(403, reason, user.missing());
        }
        let to = self.recipient(user, to)?;
        if bytes > most(to.is_some()) {
            let reason = format!("el archivo supera los {} MB", limits::FILE / MIB);
            return refuse(413, &reason);
        }
        if self.uploaded_today("uid", &user.uid)? + bytes > limits::DAILY {
            return refuse_for(429, "has llegado a tu límite de hoy", 3600);
        }
        if self.uploaded_today("origen", &self.origin(address))? + bytes > limits::DAILY_ADDRESS {
            return refuse_for(429, "demasiadas subidas desde tu red", 3600);
        }
        if self.occupied()? + bytes > limits::TOTAL {
            return refuse(507, "el espacio de archivos está lleno");
        }
        Ok(to)
    }

    /// A place among the files that are on their way; `end_upload` gives it back.
    pub fn begin_upload(&mut self, uid: &str) -> Answer<()> {
        let own = self.uploads.get(uid).copied().unwrap_or(0);
        if own >= limits::UPLOADS || self.uploads.values().sum::<u32>() >= limits::ALL_UPLOADS {
            return refuse_for(429, "demasiadas subidas a la vez", 10);
        }
        self.uploads.insert(uid.into(), own + 1);
        Ok(())
    }

    pub fn end_upload(&mut self, uid: &str) {
        if let Some(own) = self.uploads.get_mut(uid) {
            *own -= 1;
            if *own == 0 {
                self.uploads.remove(uid);
            }
        }
    }

    pub fn keep(
        &mut self,
        user: &User,
        to: Option<&str>,
        file: Arrived,
        address: &str,
    ) -> Answer<Value> {
        // Another one may have arrived meanwhile.
        self.admit(user, to.unwrap_or_default(), file.bytes, address)?;
        self.pace(&user.uid, address)?;
        let name = file_name(file.name);
        self.db.execute(
            "INSERT INTO archivos VALUES(?, ?, ?, ?, ?, ?, ?)",
            (
                file.id,
                &user.uid,
                to,
                &name,
                file.bytes.cast_signed(),
                file.image,
                now(),
            ),
        )?;
        self.db.execute(
            "INSERT INTO subidas VALUES(?, ?, ?, ?)",
            (
                &user.uid,
                self.origin(address),
                file.bytes.cast_signed(),
                now(),
            ),
        )?;
        let content = Content {
            sealed: file.sealed,
            file: Some(file.id.into()),
            ..Content::default()
        };
        let message = self.add(&user.uid, to, &content)?;
        let name = to.is_none().then_some(name);
        note!(
            "archivo",
            "n": message["n"],
            "id": file.id,
            "uid": user.uid,
            "para": to,
            "bytes": file.bytes,
            "imagen": file.image,
            "nombre": name,
        );
        Ok(message)
    }

    pub fn file(&self, uid: &str, id: &str) -> Answer<Stored> {
        let sql = "SELECT nombre, imagen FROM archivos WHERE id=?1 AND (para IS NULL OR ?2 IN (de, para))";
        let file = self.db.query_row(sql, [id, uid], |row| {
            Ok(Stored {
                name: row.get(0)?,
                image: row.get(1)?,
            })
        });
        file.optional()?
            .map_or_else(|| refuse(404, "no existe"), Ok)
    }

    pub fn delete_file(&self, id: &str) -> Answer<()> {
        self.db.execute("DELETE FROM archivos WHERE id=?", [id])?;
        let dir = self.dir.join("archivos");
        for path in [dir.join(id), dir.join(format!("{id}.mini"))] {
            if path.exists() {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }
}

pub fn most(direct: bool) -> u64 {
    limits::FILE + if direct { limits::SEALED_EXTRA } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::tests::Sandbox;

    #[test]
    fn each_limit_has_its_answer() {
        let mut sandbox = Sandbox::new("quota");
        sandbox.person("old", 100.0);
        sandbox.person("new", 0.0);
        let community = &mut sandbox.0;
        let old = community.user("old").unwrap().unwrap();
        let new = community.user("new").unwrap().unwrap();
        let code = |community: &Community, user, bytes| {
            community
                .admit(user, "", bytes, "ip")
                .map_or_else(|refusal| refusal.code, |_| 200)
        };
        assert_eq!(code(community, &new, 1), 403);
        assert_eq!(code(community, &old, limits::FILE), 200);
        assert_eq!(code(community, &old, limits::FILE + 1), 413);

        let sql = "INSERT INTO subidas VALUES('old', 'x', ?, ?)";
        let today = (limits::DAILY.cast_signed(), now());
        community.db.execute(sql, today).unwrap();
        assert_eq!(code(community, &old, 1), 429);
        community.db.execute("DELETE FROM subidas", []).unwrap();
        let sql = "INSERT INTO archivos VALUES('f', 'old', NULL, 'n', ?, 0, ?)";
        let full = (limits::TOTAL.cast_signed(), now());
        community.db.execute(sql, full).unwrap();
        assert_eq!(code(community, &old, 1), 507);
    }

    #[test]
    fn slow_uploads_do_not_stop_the_others() {
        let mut sandbox = Sandbox::new("uploads");
        let community = &mut sandbox.0;
        for _ in 0..limits::UPLOADS {
            community.begin_upload("a").unwrap();
        }
        assert!(community.begin_upload("a").is_err());
        community.begin_upload("b").unwrap();
        community.end_upload("a");
        community.begin_upload("a").unwrap();
    }
}
