//! The database, who is connected and the pace of each one.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use hmac::{Hmac, KeyInit, Mac};
use rusqlite::{Connection, OptionalExtension, Params, types::FromSql};
use serde_json::{Value, json};
use sha2::Sha256;
use tokio::sync::mpsc::{self, Receiver, Sender};

use crate::{
    limits, note,
    refusal::{Answer, refuse_for},
    text,
};

const SCHEMA: [&str; 2] = [
    include_str!("../migrations/0001_schema_1x.sql"),
    include_str!("../migrations/0002_reports_1x.sql"),
];
/// Entries of the tables in memory before removing the old ones.
const REMEMBERED: usize = 20_000;

pub struct Community {
    pub db: Connection,
    pub dir: PathBuf,
    /// Oldest version of the shell without a warning.
    pub oldest_client: String,
    salt: Vec<u8>,
    buckets: HashMap<String, (f64, f64)>,
    /// Last public text of each person.
    pub recent: HashMap<String, (String, f64)>,
    pub used_challenges: HashMap<String, f64>,
    pub registrations: HashMap<String, Vec<f64>>,
    pub uploads: HashMap<String, u32>,
    pub flows: BTreeMap<String, Vec<Flow>>,
    next_flow: u64,
}

/// An open connection that receives events.
pub struct Flow {
    id: u64,
    origin: String,
    /// Without it, the connection ends once it has sent what is left.
    sender: Option<Sender<Arc<str>>>,
}

pub fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

/// `bytes` random bytes, in hexadecimal.
pub fn random(bytes: usize) -> std::io::Result<String> {
    let mut buffer = vec![0; bytes];
    fs::File::open("/dev/urandom")?.read_exact(&mut buffer)?;
    Ok(text::hex(&buffer))
}

impl Community {
    pub fn open(dir: &Path, oldest_client: &str) -> Answer<Self> {
        for name in ["archivos", "avatares", "copias"] {
            fs::create_dir_all(dir.join(name))?;
        }
        let db = Connection::open(dir.join("comunidad.db"))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        // A power cut must not leave the database half written.
        db.pragma_update(None, "synchronous", "FULL")?;
        for schema in SCHEMA {
            db.execute_batch(schema)?;
        }
        let edited = "SELECT COUNT(*) FROM pragma_table_info('mensajes') WHERE name='editado'";
        if db.query_row(edited, [], |row| row.get::<_, i64>(0))? == 0 {
            db.execute_batch("ALTER TABLE mensajes ADD COLUMN editado REAL DEFAULT 0")?;
        }
        db.execute("INSERT OR IGNORE INTO meta VALUES('sal', ?)", [random(32)?])?;
        let salt: String =
            db.query_row("SELECT v FROM meta WHERE k='sal'", [], |row| row.get(0))?;
        Ok(Self {
            db,
            dir: dir.into(),
            oldest_client: oldest_client.into(),
            salt: salt.into_bytes(),
            buckets: HashMap::new(),
            recent: HashMap::new(),
            used_challenges: HashMap::new(),
            registrations: HashMap::new(),
            uploads: HashMap::new(),
            flows: BTreeMap::new(),
            next_flow: 0,
        })
    }

    pub fn value<T: FromSql>(&self, sql: &str, params: impl Params) -> rusqlite::Result<T> {
        self.db.query_row(sql, params, |row| row.get(0))
    }

    pub fn maybe<T: FromSql>(&self, sql: &str, params: impl Params) -> rusqlite::Result<Option<T>> {
        self.value(sql, params).optional()
    }

    pub fn list<T: FromSql>(&self, sql: &str, params: impl Params) -> rusqlite::Result<Vec<T>> {
        self.db
            .prepare_cached(sql)?
            .query_map(params, |row| row.get(0))?
            .collect()
    }

    /// Addresses and keys are never kept as they are.
    pub fn fingerprint(&self, value: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.salt).expect("any length is a key");
        mac.update(value.as_bytes());
        text::hex(&mac.finalize().into_bytes())
    }

    pub fn origin(&self, address: &str) -> String {
        self.fingerprint(&format!("ip{address}"))
    }

    /// A bucket: `burst` in a row and then one every `pace` seconds.
    pub fn throttle(&mut self, key: String, burst: f64, pace: f64) -> Answer<()> {
        self.throttle_at(now(), key, burst, pace)
    }

    fn throttle_at(&mut self, now: f64, key: String, burst: f64, pace: f64) -> Answer<()> {
        let (tokens, before) = self.buckets.get(&key).copied().unwrap_or((burst, now));
        let tokens = burst.min(tokens + (now - before) / pace);
        if tokens < 1.0 {
            let wait = ((1.0 - tokens) * pace).ceil().max(1.0) as u64;
            return refuse_for(429, "espera un poco", wait);
        }
        self.buckets.insert(key, (tokens - 1.0, now));
        if self.buckets.len() > REMEMBERED {
            self.buckets.retain(|_, (_, last)| now - *last < 600.0);
        }
        Ok(())
    }

    // Who is connected.

    pub fn connect(&mut self, uid: &str, address: &str) -> Answer<(u64, Receiver<Arc<str>>)> {
        let origin = self.origin(address);
        let all = || self.flows.values().flatten();
        if self.flows.get(uid).map_or(0, Vec::len) >= limits::FLOWS_PERSON
            || all().count() >= limits::FLOWS
            || all().filter(|flow| flow.origin == origin).count() >= limits::FLOWS_ADDRESS
        {
            return refuse_for(429, "demasiadas conexiones", 30);
        }
        let (sender, receiver) = mpsc::channel(limits::QUEUE);
        self.next_flow += 1;
        let id = self.next_flow;
        let flows = self.flows.entry(uid.into()).or_default();
        flows.push(Flow {
            id,
            origin: origin.clone(),
            sender: Some(sender),
        });
        let open = flows.len();
        note!("conexion", "uid": uid, "origen": origin[..8], "abiertas": open, "conectados": self.flows.len());
        if open == 1 {
            self.presence()?;
            self.save_peak()?;
        }
        Ok((id, receiver))
    }

    pub fn disconnect(&mut self, uid: &str, id: u64) -> Answer<()> {
        let Some(flows) = self.flows.get_mut(uid) else {
            return Ok(());
        };
        flows.retain(|flow| flow.id != id);
        let open = flows.len();
        if open == 0 {
            self.flows.remove(uid);
        }
        note!("desconexion", "uid": uid, "abiertas": open, "conectados": self.flows.len());
        if open == 0 {
            self.presence()?;
        }
        Ok(())
    }

    /// Ends the connections of a person, or everyone's.
    pub fn hang_up(&mut self, uid: Option<&str>) {
        for (other, flows) in &mut self.flows {
            if uid.is_none_or(|uid| uid == other) {
                flows.iter_mut().for_each(|flow| flow.sender = None);
            }
        }
    }

    fn presence(&mut self) -> Answer<()> {
        let people = self.profiles(self.flows.keys())?;
        self.tell("conectados", &json!({ "usuarios": people }));
        Ok(())
    }

    pub fn tell(&mut self, event: &str, data: &Value) {
        self.tell_some(event, data, |_| true);
    }

    /// To the two of a direct message or to all, except those who have blocked its author.
    pub fn tell_about(
        &mut self,
        event: &str,
        data: &Value,
        from: &str,
        to: Option<&str>,
    ) -> Answer<()> {
        let blocked: HashSet<String> = self
            .list("SELECT uid FROM bloqueos WHERE otro=?", [from])?
            .into_iter()
            .collect();
        self.tell_some(event, data, |uid| {
            to.is_none_or(|to| uid == to || uid == from) && !blocked.contains(uid)
        });
        Ok(())
    }

    fn tell_some(&mut self, event: &str, data: &Value, reaches: impl Fn(&str) -> bool) {
        let line: Arc<str> = sent(event, data).into();
        for (_, flows) in self.flows.iter_mut().filter(|(uid, _)| reaches(uid)) {
            for flow in flows {
                // Whoever does not read is disconnected instead of filling the memory.
                if let Some(sender) = &flow.sender
                    && sender.try_send(line.clone()).is_err()
                {
                    flow.sender = None;
                }
            }
        }
    }

    // What the server says about itself.

    pub fn announcement(&self) -> String {
        let text = fs::read_to_string(self.dir.join("aviso.txt")).unwrap_or_default();
        text.trim().chars().take(300).collect()
    }

    pub fn announce(&mut self, value: &Value) -> Answer<String> {
        let text = text::clean(value, 300);
        let path = self.dir.join("aviso.txt");
        if !text.is_empty() {
            fs::write(path, format!("{text}\n"))?;
        } else if path.exists() {
            fs::remove_file(path)?;
        }
        note!("aviso", "texto": text);
        self.tell("aviso", &json!({ "aviso": text }));
        Ok(text)
    }

    pub fn public_state(&self) -> Value {
        json!({ "ok": true, "aviso": self.announcement(), "cliente_minimo": self.oldest_client })
    }

    pub fn peak(&self) -> Answer<usize> {
        let peak: Option<String> = self.maybe("SELECT v FROM meta WHERE k='pico'", [])?;
        Ok(peak.and_then(|peak| peak.parse().ok()).unwrap_or(0))
    }

    fn save_peak(&self) -> Answer<()> {
        let connected = self.flows.len();
        if connected > self.peak()? {
            for (key, value) in [
                ("pico", connected.to_string()),
                ("pico_t", now().to_string()),
            ] {
                self.db
                    .execute("INSERT OR REPLACE INTO meta VALUES(?, ?)", [key, &value])?;
            }
        }
        Ok(())
    }

    /// Every hour, and at the start.
    pub fn tidy(&mut self) -> Answer<()> {
        self.expire()?;
        self.statistics()?;
        let now = now();
        self.recent.retain(|_, (_, at)| now - *at < 60.0);
        self.registrations.retain(|_, times| {
            times.retain(|at| now - at < limits::DAY);
            !times.is_empty()
        });
        self.back_up(7)
    }

    fn statistics(&self) -> Answer<()> {
        let summary = self.summary()?;
        let count = |table: &str| self.value::<i64>(&format!("SELECT COUNT(*) FROM {table}"), []);
        note!(
            "estado",
            "usuarios": count("usuarios")?,
            "conectados": self.flows.len(),
            "pico": self.peak()?,
            "equipos": summary["equipos_version_actual"],
            "version": summary["version_actual"],
            "mensajes": count("mensajes")?,
            "archivos": count("archivos")?,
            "bytes_archivos": self.occupied()?,
            "bytes_db": fs::metadata(self.dir.join("comunidad.db"))?.len(),
            "vetos": count("vetos")?,
        );
        Ok(())
    }

    /// A copy a day of the database; only the last ones stay.
    fn back_up(&self, keep: usize) -> Answer<()> {
        let dir = self.dir.join("copias");
        let name = format!(
            "comunidad-{}.db",
            crate::journal::day(now()).replace('-', "")
        );
        let target = dir.join(&name);
        if target.exists() {
            return Ok(());
        }
        let partial = target.with_extension("parcial");
        // Of a copy that was cut halfway: `VACUUM INTO` needs a new file.
        if partial.exists() {
            fs::remove_file(&partial)?;
        }
        self.db
            .execute("VACUUM INTO ?", [partial.to_string_lossy()])?;
        fs::rename(&partial, &target)?;
        let mut copies: Vec<_> = fs::read_dir(&dir)?
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| path.extension().is_some_and(|extension| extension == "db"))
            .collect();
        copies.sort();
        for old in copies.iter().rev().skip(keep) {
            fs::remove_file(old)?;
        }
        note!("copia", "archivo": name, "bytes": fs::metadata(&target)?.len());
        Ok(())
    }
}

/// As the events of the server travel.
pub fn sent(event: &str, data: &Value) -> String {
    format!("event: {event}\ndata: {data}\n\n")
}

#[cfg(test)]
pub mod tests {
    use std::{env, process};

    use super::*;

    /// A community of its own, in a folder that disappears with it.
    pub struct Sandbox(pub Community);

    impl Sandbox {
        pub fn new(name: &str) -> Self {
            let dir = env::temp_dir().join(format!("macdots-server-{name}-{}", process::id()));
            fs::create_dir_all(&dir).unwrap();
            Self(Community::open(&dir, "1.0").unwrap())
        }

        pub fn person(&self, uid: &str, age: f64) {
            self.0
                .db
                .execute(
                    "INSERT INTO usuarios(uid, apodo, creado, visto, origen) VALUES(?1, ?1, ?2, ?3, 'o')",
                    (uid, now() - age, now()),
                )
                .unwrap();
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0.dir).unwrap();
        }
    }

    #[test]
    fn eight_in_a_row_and_then_one_every_two_seconds() {
        let mut sandbox = Sandbox::new("pace");
        let mut go = |time| sandbox.0.throttle_at(time, "m".into(), 8.0, 2.0);
        assert!((0..8).all(|_| go(100.0).is_ok()));
        assert_eq!(go(100.0).unwrap_err().wait, 2);
        assert!(go(102.0).is_ok());
        assert!(go(102.0).is_err());
    }

    #[test]
    fn whoever_does_not_read_is_disconnected() {
        let mut sandbox = Sandbox::new("slow");
        sandbox.person("a", 0.0);
        let (id, mut events) = sandbox.0.connect("a", "1.2.3.4").unwrap();
        for _ in 0..limits::QUEUE + 5 {
            sandbox.0.tell("aviso", &json!({}));
        }
        let mut read = 0;
        while events.try_recv().is_ok() {
            read += 1;
        }
        assert_eq!(read, limits::QUEUE);
        assert!(events.is_closed());
        sandbox.0.disconnect("a", id).unwrap();
        assert!(sandbox.0.flows.is_empty());
        assert_eq!(sandbox.0.peak().unwrap(), 1);
    }

    #[test]
    fn copies_the_database_once_a_day_and_keeps_the_last_ones() {
        let sandbox = Sandbox::new("copies");
        let copies = sandbox.0.dir.join("copias");
        for day in 10..19 {
            fs::write(copies.join(format!("comunidad-202001{day}.db")), "").unwrap();
        }
        sandbox.person("a", 0.0);
        sandbox.0.back_up(7).unwrap();
        sandbox.0.back_up(7).unwrap();
        let mut names: Vec<_> = fs::read_dir(&copies)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        names.sort();
        assert_eq!(names.len(), 7);
        let copy = Connection::open(names.last().unwrap()).unwrap();
        let people: i64 = copy
            .query_row("SELECT COUNT(*) FROM usuarios", [], |row| row.get(0))
            .unwrap();
        assert_eq!(people, 1);
    }
}
