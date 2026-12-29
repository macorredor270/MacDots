//! Finds the sessions of every agent: Claude's transcripts, Freebuff's folders and, for the
//! rest, what the agent itself answers over ACP. Slow answers are kept for the next start.

use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::agents::{Agente, FREEBUFF};
use super::charts::epoch;
use super::sessions::{self, Sesion, limpiar};
use super::text::limpio;
use crate::util;

/// How long an answer counts as fresh.
const FRESCO: u64 = 300;
const LIMITE: Duration = Duration::from_secs(20);

pub struct Hallazgo {
    pub agente: String,
    /// None when the agent does not say
    pub vinculado: Option<bool>,
    pub sesiones: Vec<Sesion>,
}

fn ahora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn copia() -> Option<PathBuf> {
    Some(util::home().ok()?.join(".cache/mac/agent-sessions.json"))
}

fn leer_copia() -> Value {
    copia()
        .and_then(|c| std::fs::read_to_string(c).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({}))
}

fn sesion(agente: &str, v: &Value) -> Option<Sesion> {
    let hora = match &v["updatedAt"] {
        Value::Number(n) => n.as_u64(),
        // fractions of a second are dropped, UTC is what agents send
        Value::String(t) => epoch(&format!("{}Z", t.get(..19)?)).and_then(|s| s.try_into().ok()),
        _ => None,
    };
    let titulo = limpiar(&limpio(v["title"].as_str().unwrap_or("")));
    Some(Sesion {
        mtime: UNIX_EPOCH + Duration::from_secs(hora.unwrap_or(0)),
        id: v["sessionId"].as_str()?.to_string(),
        cwd: v["cwd"].as_str().unwrap_or("").to_string(),
        title: if titulo.is_empty() {
            "Sin título".into()
        } else {
            titulo
        },
        path: PathBuf::new(),
        agente: agente.to_string(),
    })
}

fn hallazgo(agente: &str, v: &Value) -> Hallazgo {
    Hallazgo {
        agente: agente.into(),
        vinculado: v["vinculado"].as_bool(),
        sesiones: v["sesiones"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| sesion(agente, s))
            .collect(),
    }
}

/// What the agents answered last time.
pub fn guardado() -> Vec<Hallazgo> {
    leer_copia()
        .as_object()
        .into_iter()
        .flatten()
        .map(|(id, v)| hallazgo(id, v))
        .collect()
}

/// Sessions of every agent, newest first, without starting any of them.
pub fn todas() -> Vec<Sesion> {
    let mut out = sessions::todas();
    out.extend(freebuff());
    out.extend(guardado().into_iter().flat_map(|h| h.sesiones));
    ordenar(&mut out);
    out
}

/// The agent a session belongs to; the ones nobody claims are Claude's.
pub fn agente_de(id: &str) -> String {
    freebuff()
        .into_iter()
        .chain(guardado().into_iter().flat_map(|h| h.sesiones))
        .find(|s| s.id == id)
        .map_or_else(|| super::agents::CLAUDE.into(), |s| s.agente)
}

pub fn ordenar(s: &mut [Sesion]) {
    s.sort_by_key(|a| std::cmp::Reverse(a.mtime));
}

/// Freebuff keeps one folder per project, named like the project, with its chats inside.
pub fn freebuff() -> Vec<Sesion> {
    let Ok(base) = util::home().map(|h| h.join(".config/manicode")) else {
        return vec![];
    };
    let json = |p: PathBuf| -> Value {
        std::fs::read_to_string(p)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    };
    let recientes = json(base.join("recent-projects.json"));
    let entradas = |p: PathBuf| std::fs::read_dir(p).into_iter().flatten().flatten();
    let mut out = vec![];
    for proyecto in entradas(base.join("projects")) {
        let nombre = proyecto.file_name();
        // the folder only has the last part of the path; the full one is in the recent list
        let Some(cwd) = recientes
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| r["path"].as_str())
            .find(|p| PathBuf::from(p).file_name() == Some(&nombre))
        else {
            continue;
        };
        for chat in entradas(proyecto.path().join("chats")) {
            let meta = chat.path().join("chat-meta.json");
            let primero = json(meta.clone());
            let titulo = std::fs::read_to_string(chat.path().join("chat-title.txt"))
                .ok()
                .filter(|t| !t.trim().is_empty())
                .or_else(|| primero["firstPrompt"].as_str().map(String::from));
            if let (Some(titulo), Ok(mtime)) = (titulo, meta.metadata().and_then(|m| m.modified()))
            {
                out.push(Sesion {
                    mtime,
                    id: chat.file_name().to_string_lossy().into_owned(),
                    cwd: cwd.to_string(),
                    title: limpiar(&limpio(&titulo)),
                    path: PathBuf::new(),
                    agente: FREEBUFF.into(),
                });
            }
        }
    }
    out
}

/// Asks the agents whose answer is old, each in its own thread. Returns how many were asked;
/// every one of them sends exactly one result, None when it failed.
pub fn preguntar(agentes: &[Agente], tx: &mpsc::Sender<Option<(String, Value)>>) -> usize {
    let copia = leer_copia();
    let viejos: Vec<Agente> = agentes
        .iter()
        .filter(|a| !a.es_claude() && a.id != FREEBUFF && a.listo())
        .filter(|a| ahora().saturating_sub(copia[&a.id]["hora"].as_u64().unwrap_or(0)) > FRESCO)
        .cloned()
        .collect();
    let n = viejos.len();
    for a in viejos {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let r = consultar(&a).map(|v| (a.id, v));
            // the start screen may already be closed
            let _ = tx.send(r);
        });
    }
    n
}

/// Keeps an answer for the next start and returns it ready to show.
pub fn recordar(id: &str, v: &Value) -> Hallazgo {
    let mut v = v.clone();
    if v["vinculado"].is_null() {
        // it does not say; the last chat may have found out
        v["vinculado"] = leer_copia()[id]["vinculado"].clone();
    }
    guardar(id, &v);
    hallazgo(id, &v)
}

/// Notes whether an agent has an account, as seen when opening a chat.
pub fn vincular(id: &str, si: bool) {
    let mut v = leer_copia()[id].clone();
    v["vinculado"] = json!(si);
    guardar(id, &v);
}

fn guardar(id: &str, v: &Value) {
    let mut todo = leer_copia();
    todo[id] = v.clone();
    if let Some(c) = copia() {
        let tmp = c.with_extension(format!("{}.tmp", std::process::id()));
        // only a cache: a failed write costs asking again
        let _ = c
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(&tmp, todo.to_string()))
            .and_then(|_| std::fs::rename(&tmp, &c));
    }
}

/// Starts the agent just to ask whether it is signed in and which sessions it has.
fn consultar(a: &Agente) -> Option<Value> {
    let orden = a.orden();
    let mut hijo = Command::new(&orden[0])
        .args(&orden[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let (mut entrada, salida) = (hijo.stdin.take()?, hijo.stdout.take()?);
    let (tx, rx) = mpsc::channel::<Value>();
    std::thread::spawn(move || {
        for l in BufReader::new(salida).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str(&l)
                && tx.send(v).is_err()
            {
                return;
            }
        }
    });
    let limite = Instant::now() + LIMITE;
    let mut id = 0;
    let mut pedir = |metodo: &str, params: Value| -> Option<Value> {
        id += 1;
        let m = json!({"jsonrpc": "2.0", "id": id, "method": metodo, "params": params});
        writeln!(entrada, "{m}").ok()?;
        entrada.flush().ok()?;
        loop {
            let v = rx
                .recv_timeout(limite.saturating_duration_since(Instant::now()))
                .ok()?;
            // an agent numbers its own requests too; those carry a method
            if v["id"] == id && v["method"].is_null() {
                return Some(v);
            }
        }
    };
    let r = (|| {
        let cap =
            pedir("initialize", super::acp::presentacion())?["result"]["agentCapabilities"].clone();
        let mut vinculado = Value::Null;
        if cap["auth"]["status"].is_object() {
            let e = pedir("auth/status", json!({}))?;
            vinculado = match e["result"]["state"].as_str() {
                Some("authenticated") => json!(true),
                Some("unauthenticated") => json!(false),
                _ => Value::Null,
            };
        }
        let mut sesiones: Vec<Value> = vec![];
        let mut pagina = json!({});
        // a few pages are plenty for a list sorted by date
        for _ in 0..4 {
            if !cap["sessionCapabilities"]["list"].is_object() {
                break;
            }
            let r = pedir("session/list", pagina)?;
            // asking for sessions is another way to find out nobody is signed in
            if r["error"]["code"] == -32000 {
                vinculado = json!(false);
            }
            sesiones.extend(r["result"]["sessions"].as_array().into_iter().flatten().map(
                |s| json!({"sessionId": s["sessionId"], "cwd": s["cwd"], "title": s["title"], "updatedAt": s["updatedAt"]}),
            ));
            match r["result"]["nextCursor"].as_str() {
                Some(c) => pagina = json!({"cursor": c}),
                None => break,
            }
        }
        Some(json!({"hora": ahora(), "vinculado": vinculado, "sesiones": sesiones}))
    })();
    drop(entrada);
    cerrar(&mut hijo);
    r
}

/// Agents leave when their input closes; one that does not is stopped.
pub fn cerrar(hijo: &mut std::process::Child) {
    for _ in 0..30 {
        if !matches!(hijo.try_wait(), Ok(None)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = hijo.kill();
    let _ = hijo.wait();
}

fn marcas() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("mac-chats"))
}

/// Notes that this process has a session open, so the start screen can say so.
pub fn marcar(sesion: &str) {
    if let Some(d) = marcas() {
        // only a hint on screen, so a failed write is not reported
        let _ = std::fs::create_dir_all(&d)
            .and_then(|_| std::fs::write(d.join(std::process::id().to_string()), sesion));
    }
}

pub fn desmarcar() {
    if let Some(d) = marcas() {
        let _ = std::fs::remove_file(d.join(std::process::id().to_string()));
    }
}

/// Of these sessions, the ones some process has open now.
pub fn vivas(sesiones: &[Sesion]) -> HashSet<String> {
    let mut abiertas: HashSet<String> = marcas()
        .and_then(|d| std::fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|f| PathBuf::from("/proc").join(f.file_name()).is_dir())
        .filter_map(|f| std::fs::read_to_string(f.path()).ok())
        .collect();
    // sessions resumed in another terminal have their id among the arguments
    let args: HashSet<String> = std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|p| std::fs::read(p.path().join("cmdline")).ok())
        .flat_map(|c| {
            String::from_utf8_lossy(&c)
                .split(['\0', '='])
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .collect();
    abiertas.extend(args);
    sesiones
        .iter()
        .filter(|s| abiertas.contains(&s.id))
        .map(|s| s.id.clone())
        .collect()
}

/// Agents worth a place on the main row even if they are not famous.
pub fn a_mano(a: &Agente) -> bool {
    a.listo()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_agents_list() {
        let h = hallazgo(
            "x",
            &json!({"vinculado": false, "sesiones": [
                {"sessionId": "s1", "cwd": "/a", "title": "uno\u{1b}[2J", "updatedAt": "1970-01-01T00:01:00.250Z"},
                {"sessionId": "s2", "cwd": "/a"},
                {"cwd": "/no-id"}]}),
        );
        assert_eq!(h.vinculado, Some(false));
        assert_eq!(h.sesiones.len(), 2);
        assert_eq!(h.sesiones[0].mtime, UNIX_EPOCH + Duration::from_secs(60));
        assert!(!h.sesiones[0].title.contains('\u{1b}'));
        assert_eq!(h.sesiones[1].title, "Sin título");
    }
}
