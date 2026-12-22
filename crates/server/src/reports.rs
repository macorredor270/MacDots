//! Failures and compatibility that the computers send. They arrive clean and are cleaned again here.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

use regex::Regex;
use rusqlite::{OptionalExtension, Row};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    community::{Community, now},
    journal, limits,
    refusal::{Answer, refuse},
    text::{clean, hex, regex},
};

const SOURCES: [&str; 4] = ["shell", "instalador", "mac", "actualizador"];
const RESULTS: [&str; 3] = ["ok", "avisos", "fallos"];
const SYSTEM: [&str; 4] = ["distro", "kernel", "hyprland", "gpu"];
/// New issues a day: nobody can fill GitHub.
const ISSUES_A_DAY: i64 = 10;

/// What must not reach GitHub even if the client is wrong.
static PRIVATE: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    [
        (r"/home/[^/\s:]+", "~"),
        (r"/run/user/\d+", "/run/user/N"),
        (r"/var/home/[^/\s:]+", "~"),
        (r"[\w.+-]+@[\w-]+\.[\w.-]+", "<correo>"),
        (r"\b(?:\d{1,3}\.){3}\d{1,3}\b", "<ip>"),
        (r"\b(?:[0-9a-fA-F]{1,4}:){4,7}[0-9a-fA-F]{1,4}\b", "<ip>"),
        (r"\b(?:[0-9a-fA-F]{2}:){5}[0-9a-fA-F]{2}\b", "<mac>"),
        (r"\b[0-9a-fA-F]{32,}\b", "<clave>"),
        (
            r"(?i)(token|clave|password|contraseña|secret|bearer)[=: ]+\S+",
            "$1=<oculto>",
        ),
        (r"(?i)ssid[=: ]+\S+", "ssid=<oculto>"),
    ]
    .map(|(pattern, instead)| (regex(pattern), instead))
    .into()
});

fn without_private(text: &str) -> String {
    let mut text = text.to_string();
    for (pattern, instead) in PRIVATE.iter() {
        text = pattern.replace_all(&text, *instead).into_owned();
    }
    text
}

fn line(value: &Value, most: usize) -> String {
    let text = without_private(&clean(value, usize::MAX));
    text.chars().take(most).collect()
}

/// Several lines, as a stack trace.
fn block(value: &Value, most: usize) -> String {
    static HIDDEN: LazyLock<Regex> = LazyLock::new(|| regex(r"[\p{C}--\t]"));
    let lines: Vec<String> = value
        .as_str()
        .unwrap_or_default()
        .lines()
        .take(40)
        .map(|line| {
            let line = HIDDEN.replace_all(line, "");
            let line = without_private(line.trim_end());
            line.chars().take(300).collect()
        })
        .collect();
    lines.join("\n").chars().take(most).collect()
}

fn version(value: &Value) -> String {
    static VERSION: LazyLock<Regex> = LazyLock::new(|| regex(r"^v?\d{1,3}(\.\d{1,3}){0,3}$"));
    let version = line(value, 20);
    if VERSION.is_match(&version) {
        version
    } else {
        "?".into()
    }
}

/// The same failure in another version or line has the same one: no numbers, no paths.
fn signature(source: &str, message: &str, stack: &str) -> String {
    static DIGITS: LazyLock<Regex> = LazyLock::new(|| regex(r"\d+"));
    let frames: Vec<_> = stack
        .lines()
        .map(str::trim)
        .filter(|frame| !frame.is_empty())
        .take(4)
        .map(|frame| frame.split([':', '@']).next().unwrap_or_default())
        .collect();
    let base = format!(
        "{source}|{}|{}",
        DIGITS.replace_all(message, "N"),
        frames.join("|")
    );
    hex(&Sha256::digest(base))[..24].into()
}

struct Failure {
    signature: String,
    source: String,
    version: String,
    message: String,
    stack: String,
    system: String,
    times: i64,
    issue: String,
    told: i64,
}

impl Failure {
    const COLUMNS: &str = "firma, origen, version, mensaje, pila, sistema, veces, issue, avisado";

    fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            signature: row.get(0)?,
            source: row.get(1)?,
            version: row.get(2)?,
            message: row.get(3)?,
            stack: row.get(4)?,
            system: row.get(5)?,
            times: row.get(6)?,
            issue: row.get(7)?,
            told: row.get(8)?,
        })
    }
}

impl Community {
    /// A computer, without knowing which one: its own identifier or its address.
    pub fn computer(&self, data: &Value, address: &str) -> String {
        let own = data["equipo"]
            .as_str()
            .filter(|own| crate::text::hexadecimal(own, 64));
        let base = own.map_or_else(|| format!("ip{address}"), Into::into);
        self.fingerprint(&format!("eq{base}"))[..32].into()
    }

    pub fn failure(&self, computer: &str, data: &Value) -> Answer<Value> {
        let source = line(&data["origen"], 20);
        if !SOURCES.contains(&source.as_str()) {
            return refuse(400, "origen no válido");
        }
        let message = line(&data["mensaje"], 300);
        if message.is_empty() {
            return refuse(400, "falta el mensaje");
        }
        let stack = block(&data["pila"], 4000);
        let system: serde_json::Map<_, _> = SYSTEM
            .iter()
            .map(|key| (key.to_string(), line(&data["sistema"][key], 80)))
            .filter(|(_, value)| !value.is_empty())
            .map(|(key, value)| (key, value.into()))
            .collect();
        let signature = signature(&source, &message, &stack);
        self.db.execute(
            "INSERT INTO fallos(firma, origen, version, mensaje, pila, sistema, veces, primero, ultimo)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?7)
             ON CONFLICT(firma) DO UPDATE SET veces=veces+1, ultimo=?7, version=?3",
            (
                &signature,
                &source,
                version(&data["version"]),
                &message,
                &stack,
                Value::from(system).to_string(),
                now(),
            ),
        )?;
        self.db.execute(
            "INSERT OR IGNORE INTO fallos_equipos VALUES(?, ?)",
            [&signature, computer],
        )?;
        Ok(json!({ "ok": true, "firma": signature }))
    }

    fn computers(&self, signature: &str) -> Answer<i64> {
        let sql = "SELECT COUNT(*) FROM fallos_equipos WHERE firma=?";
        Ok(self.value(sql, [signature])?)
    }

    fn failures(&self, rest: &str) -> Answer<Vec<Failure>> {
        let sql = format!("SELECT {} FROM fallos {rest}", Failure::COLUMNS);
        let mut statement = self.db.prepare_cached(&sql)?;
        let failures = statement.query_map([], Failure::read)?;
        Ok(failures.collect::<Result<_, _>>()?)
    }

    fn today() -> String {
        journal::day(now())
    }

    fn issues_left(&self) -> Answer<i64> {
        let sql = "SELECT COALESCE(SUM(n), 0) FROM incidencias_dia WHERE dia=?";
        let opened: i64 = self.value(sql, [Self::today()])?;
        Ok(ISSUES_A_DAY - opened)
    }

    /// For the notifier, the only one that can go out to the internet: failures without an
    /// issue that have been repeated, and issues that keep growing.
    pub fn pending(&self) -> Answer<Value> {
        let left = usize::try_from(self.issues_left()?.clamp(0, 5)).unwrap_or(0);
        let mut new = Vec::new();
        for failure in self.failures("WHERE issue='' ORDER BY ultimo DESC LIMIT 50")? {
            let computers = self.computers(&failure.signature)?;
            if new.len() < left && (failure.times >= 3 || computers >= 2) {
                let (title, body) = issue_text(&failure, computers);
                new.push(json!({ "firma": failure.signature, "titulo": title, "cuerpo": body }));
            }
        }
        let mut comments = Vec::new();
        for failure in self.failures("WHERE issue!=''")? {
            let crossed = [10, 50, 250, 1000]
                .into_iter()
                .find(|step| failure.times >= *step && *step > failure.told);
            if let Some(times) = crossed {
                comments.push(json!({
                    "firma": failure.signature,
                    "issue": failure.issue,
                    "veces": times,
                    "equipos": self.computers(&failure.signature)?,
                    "version": failure.version,
                }));
            }
        }
        Ok(json!({ "nuevos": new, "comentar": comments }))
    }

    pub fn issue_opened(&self, signature: &str, url: &str) -> Answer<()> {
        self.db.execute(
            "UPDATE fallos SET issue=?, avisado=veces WHERE firma=?",
            [url, signature],
        )?;
        self.db.execute(
            "INSERT INTO incidencias_dia VALUES(?, 1) ON CONFLICT(dia) DO UPDATE SET n=n+1",
            [Self::today()],
        )?;
        Ok(())
    }

    pub fn issue_commented(&self, signature: &str, times: i64) -> Answer<()> {
        self.db.execute(
            "UPDATE fallos SET avisado=? WHERE firma=?",
            (times, signature),
        )?;
        Ok(())
    }

    pub fn failure_list(&self) -> Answer<Vec<Value>> {
        let failures = self.failures("ORDER BY veces DESC LIMIT 20")?;
        failures
            .iter()
            .map(|failure| {
                Ok(json!({
                    "firma": failure.signature,
                    "origen": failure.source,
                    "mensaje": failure.message,
                    "veces": failure.times,
                    "equipos": self.computers(&failure.signature)?,
                    "version": failure.version,
                    "issue": failure.issue,
                }))
            })
            .collect()
    }

    // How the installation went on each model.

    pub fn compatibility(&self, computer: &str, data: &Value) -> Answer<Value> {
        let result = line(&data["resultado"], 10);
        if !RESULTS.contains(&result.as_str()) {
            return refuse(400, "resultado no válido");
        }
        let model = match line(&data["modelo"], 80) {
            model if model.is_empty() => "Desconocido".into(),
            model => model,
        };
        let phases: BTreeSet<String> = data["fases"]
            .as_array()
            .into_iter()
            .flatten()
            .take(20)
            .map(|phase| line(phase, 30))
            .filter(|phase| !phase.is_empty())
            .collect();
        self.db.execute(
            "INSERT OR REPLACE INTO compat VALUES(?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (
                computer,
                version(&data["version"]),
                model,
                line(&data["cpu"], 80),
                line(&data["gpu"], 120),
                line(&data["distro"], 40),
                line(&data["arranque"], 20),
                result,
                json!(phases).to_string(),
                now(),
            ),
        )?;
        Ok(json!({ "ok": true }))
    }

    /// The public list, by model: the most common first.
    pub fn models(&self, model: &str) -> Answer<Vec<Value>> {
        let model = line(&model.into(), 80);
        let sql = "SELECT modelo, version, gpu, distro, resultado, fases, t FROM compat
                   WHERE ?1='' OR modelo=?1 ORDER BY t DESC LIMIT 5000";
        let mut statement = self.db.prepare_cached(sql)?;
        let mut rows = statement.query([model])?;
        let mut models: Vec<Model> = Vec::new();
        while let Some(row) = rows.next()? {
            let name: String = row.get(0)?;
            let index = models.iter().position(|model| model.name == name);
            let index = index.unwrap_or_else(|| {
                models.push(Model {
                    name,
                    ..Model::default()
                });
                models.len() - 1
            });
            models[index].add(row)?;
        }
        models.sort_by_key(|model| std::cmp::Reverse(model.installations));
        Ok(models.into_iter().take(300).map(Model::json).collect())
    }

    /// Each computer counts once per version, so each version starts from zero.
    pub fn summary(&self) -> Answer<Value> {
        let sql = "SELECT version, COUNT(*) FROM compat GROUP BY version";
        let mut statement = self.db.prepare_cached(sql)?;
        let versions: BTreeMap<String, i64> = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        let current = versions.keys().max_by_key(|version| numbers(version));
        let count = |sql: &str| self.value::<i64>(sql, []);
        Ok(json!({
            "version_actual": current.map_or("", String::as_str),
            "equipos_version_actual": current.map_or(0, |current| versions[current]),
            "equipos_total": count("SELECT COUNT(DISTINCT equipo) FROM compat")?,
            "por_version": versions,
            "modelos": count("SELECT COUNT(DISTINCT modelo) FROM compat")?,
            "ultimas_24h": self.value::<i64>("SELECT COUNT(*) FROM compat WHERE t > ?", [now() - limits::DAY])?,
            "fallos": count("SELECT COUNT(*) FROM fallos")?,
            "fallos_con_incidencia": count("SELECT COUNT(*) FROM fallos WHERE issue != ''")?,
        }))
    }

    /// When there were the most people at once, for the eyes of a person.
    pub fn peak_time(&self) -> Answer<String> {
        let sql = "SELECT strftime('%Y-%m-%d %H:%M', v, 'unixepoch', 'localtime') FROM meta WHERE k='pico_t'";
        let time = self
            .db
            .query_row(sql, [], |row| row.get::<_, Option<String>>(0));
        Ok(time.optional()?.flatten().unwrap_or_default())
    }
}

/// `1.0.10` goes after `1.0.9`.
pub fn numbers(version: &str) -> Vec<u32> {
    version
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|number| number.parse().ok())
        .collect()
}

fn issue_text(failure: &Failure, computers: i64) -> (String, String) {
    let title = format!("[fallo automático] {}: {}", failure.source, failure.message);
    let system: Value = serde_json::from_str(&failure.system).unwrap_or_default();
    let mut lines = vec![
        "Informe automático y anónimo enviado por MacDots.".to_string(),
        String::new(),
        format!("- **Componente:** {}", failure.source),
        format!("- **Versión:** {}", failure.version),
        format!("- **Veces:** {} en {computers} equipos", failure.times),
    ];
    for (key, name) in SYSTEM.iter().zip(["Distro", "Kernel", "Hyprland", "Gpu"]) {
        if let Some(value) = system[key].as_str() {
            lines.push(format!("- **{name}:** {value}"));
        }
    }
    let stack = if failure.stack.is_empty() {
        "(sin pila)"
    } else {
        &failure.stack
    };
    lines.extend([
        format!("- **Firma:** `{}`", failure.signature),
        String::new(),
        "```".into(),
        failure.message.clone(),
        stack.into(),
        "```".into(),
    ]);
    (title.chars().take(200).collect(), lines.join("\n"))
}

#[derive(Default)]
struct Model {
    name: String,
    installations: u32,
    without_failures: u32,
    cards: BTreeSet<String>,
    distros: BTreeSet<String>,
    phases: BTreeMap<String, u32>,
    version: String,
    time: f64,
}

impl Model {
    /// The newest first.
    fn add(&mut self, row: &Row) -> rusqlite::Result<()> {
        if self.installations == 0 {
            self.version = row.get(1)?;
            self.time = row.get(6)?;
        }
        self.installations += 1;
        self.without_failures += u32::from(row.get::<_, String>(4)? != "fallos");
        self.cards.insert(row.get(2)?);
        self.distros.insert(row.get(3)?);
        let phases: Vec<String> =
            serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default();
        for phase in phases {
            *self.phases.entry(phase).or_default() += 1;
        }
        Ok(())
    }

    fn json(self) -> Value {
        let some = |names: BTreeSet<String>| -> Vec<String> {
            let names = names.into_iter().filter(|name| !name.is_empty());
            names.take(4).collect()
        };
        let mut phases: Vec<_> = self.phases.into_iter().collect();
        phases.sort_by_key(|(_, times)| std::cmp::Reverse(*times));
        let phases: Vec<_> = phases.into_iter().take(3).map(|(name, _)| name).collect();
        json!({
            "modelo": self.name,
            "instalaciones": self.installations,
            "sin_fallos": self.without_failures,
            "gpus": some(self.cards),
            "distros": some(self.distros),
            "ultima_version": self.version,
            "ultima": self.time,
            "fases_con_fallos": phases,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::tests::Sandbox;

    #[test]
    fn takes_out_what_identifies_someone() {
        let text = "x en /home/pepe/a pepe@correo.es 192.168.1.20 token=abc ssid: Casa fe80:1:2:3:4 \
                    0123456789abcdef0123456789abcdef";
        let clean = line(&json!(text), 300);
        for private in [
            "pepe",
            "correo.es",
            "192.168",
            "abc",
            "Casa",
            "fe80",
            "01234",
        ] {
            assert!(!clean.contains(private), "{private}: {clean}");
        }
        assert_eq!(block(&json!("a\u{7}\tb  \n/home/ana/c"), 99), "a\tb\n~/c");
    }

    #[test]
    fn the_same_failure_in_another_line_is_the_same() {
        let one = signature("shell", "error 12", "f@file:///a:120:5\n@b:4");
        assert_eq!(
            one,
            signature("shell", "error 7", "f@file:///a:130:9\n@b:5")
        );
        assert_ne!(one, signature("mac", "error 12", "f@file:///a:120:5\n@b:4"));
        // The one that the 1.x server gives: both use the same table.
        assert_eq!(one, "029755757381d33d947abad6");
    }

    #[test]
    fn github_only_hears_what_is_repeated_and_not_too_much() {
        let sandbox = Sandbox::new("issues");
        let community = &sandbox.0;
        let tell = |computer: &str, message: &str| {
            let data = json!({ "origen": "mac", "mensaje": message });
            community.failure(computer, &data).unwrap();
        };
        let new = || {
            community.pending().unwrap()["nuevos"]
                .as_array()
                .unwrap()
                .len()
        };
        tell("a", "one");
        assert_eq!(new(), 0);
        tell("b", "one");
        assert_eq!(new(), 1);
        let pending = community.pending().unwrap();
        let signature = pending["nuevos"][0]["firma"].as_str().unwrap();
        community
            .issue_opened(signature, "https://github.com/x/y/issues/7")
            .unwrap();
        assert_eq!(new(), 0);
        for _ in 0..8 {
            tell("a", "one");
        }
        let pending = community.pending().unwrap();
        assert_eq!(pending["comentar"][0]["veces"], 10);
        community.issue_commented(signature, 10).unwrap();
        assert_eq!(community.pending().unwrap()["comentar"], json!([]));

        community
            .db
            .execute("UPDATE incidencias_dia SET n=?", [ISSUES_A_DAY])
            .unwrap();
        tell("a", "two");
        tell("b", "two");
        assert_eq!(new(), 0);
    }

    #[test]
    fn each_version_starts_from_zero() {
        let sandbox = Sandbox::new("summary");
        let install = |computer: &str, version: &str| {
            let data = json!({ "resultado": "ok", "version": version, "modelo": "X" });
            sandbox.0.compatibility(computer, &data).unwrap();
        };
        for computer in ["a", "b", "a"] {
            install(computer, "1.0.9");
        }
        install("a", "1.0.10");
        let summary = sandbox.0.summary().unwrap();
        assert_eq!(summary["version_actual"], "1.0.10");
        assert_eq!(summary["equipos_version_actual"], 1);
        assert_eq!(summary["equipos_total"], 2);
        assert_eq!(summary["por_version"]["1.0.9"], 2);
    }
}
