//! Claude Code sessions: list, folder filter, preview, and selector.
//!
//! Each row uses tabs: `id \t cwd \t text`. The zsh function can split the id
//! and folder without ambiguity.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use crate::util;

pub(crate) struct Sesion {
    pub mtime: SystemTime,
    pub id: String,
    pub cwd: String,
    pub title: String,
    pub path: PathBuf,
}

pub(crate) fn base() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| util::home().unwrap_or_default().join(".claude"))
}

/// Every session, newest first.
pub(crate) fn todas() -> Vec<Sesion> {
    let mut sesiones = leer(&base());
    sesiones.sort_by_key(|a| std::cmp::Reverse(a.mtime));
    sesiones
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut sesiones = todas();
    let cwd = std::env::current_dir().unwrap_or_default();

    if args.iter().any(|a| a == "--here") {
        let cwd_s = cwd.to_string_lossy().to_string();
        sesiones.retain(|s| s.cwd == cwd_s);
    }

    if args.iter().any(|a| a == "--pick") {
        return match super::ui::pick(&sesiones, &cwd.to_string_lossy())? {
            Some((id, dir)) => {
                println!("{id}\t{dir}");
                Ok(())
            }
            None => std::process::exit(1),
        };
    }

    for s in sesiones.iter().take(300) {
        println!(
            "{}\t{}\t{}  {}  │  {}",
            s.id,
            s.cwd,
            hace(s.mtime),
            casa(&s.cwd),
            s.title
        );
    }
    Ok(())
}

/// Every transcript file with its modification time, without opening it.
fn archivos(base: &Path) -> Vec<(SystemTime, PathBuf)> {
    let Ok(dirs) = fs::read_dir(base.join("projects")) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for dir in dirs.flatten().filter(|d| d.path().is_dir()) {
        let Ok(files) = fs::read_dir(dir.path()) else {
            continue;
        };
        for f in files.flatten() {
            let p = f.path();
            if p.extension().and_then(|e| e.to_str()) == Some("jsonl") {
                let mtime = f
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                out.push((mtime, p));
            }
        }
    }
    out
}

fn abrir(mtime: SystemTime, path: PathBuf) -> Option<Sesion> {
    let (id, cwd, title) = leer_archivo(&path)?;
    Some(Sesion {
        mtime,
        id,
        cwd,
        title,
        path,
    })
}

fn leer(base: &Path) -> Vec<Sesion> {
    archivos(base)
        .into_iter()
        .filter_map(|(m, p)| abrir(m, p))
        .collect()
}

/// The newest `n` sessions; opens only as many files as it needs.
pub(crate) fn recientes(n: usize) -> Vec<Sesion> {
    let mut f = archivos(&base());
    f.sort_by_key(|a| std::cmp::Reverse(a.0));
    f.into_iter()
        .filter_map(|(m, p)| abrir(m, p))
        .take(n)
        .collect()
}

fn leer_archivo(path: &Path) -> Option<(String, String, String)> {
    let text = fs::read_to_string(path).ok()?;
    let id = path.file_stem()?.to_str()?.to_string();
    let mut cwd: Option<String> = None;
    let mut title: Option<String> = None;
    let mut primero: Option<String> = None;

    for line in text.lines() {
        let v: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        // Headless runs (`claude -p`) are scripts and tests, not chats to resume.
        if v.get("entrypoint").and_then(Value::as_str) == Some("sdk-cli") {
            return None;
        }
        if cwd.is_none()
            && let Some(c) = v.get("cwd").and_then(Value::as_str)
        {
            cwd = Some(c.to_string());
        }
        let tipo = v.get("type").and_then(Value::as_str).unwrap_or("");
        if (tipo == "ai-title" || tipo == "custom-title")
            && let Some(t) = v
                .get("customTitle")
                .or_else(|| v.get("aiTitle"))
                .and_then(Value::as_str)
        {
            let t = limpiar(t);
            if !t.is_empty() {
                title = Some(t);
            }
        }
        let side = v
            .get("isSidechain")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let meta = v.get("isMeta").and_then(Value::as_bool).unwrap_or(false);
        if (tipo == "user" || tipo == "assistant")
            && !side
            && !meta
            && let Some(t) = texto(&v)
            && !t.starts_with('<')
            && !t.starts_with("[Request interrupted")
            && tipo == "user"
            && primero.is_none()
        {
            primero = Some(limpiar(&t));
        }
    }

    let cwd = cwd?;
    let title = title.or(primero)?;
    Some((id, cwd, title))
}

fn texto(v: &Value) -> Option<String> {
    let content = v.get("message")?.get("content")?;
    if let Some(s) = content.as_str() {
        return Some(s.to_string());
    }
    if let Some(arr) = content.as_array() {
        for item in arr {
            if item.get("type").and_then(Value::as_str) == Some("text")
                && let Some(t) = item.get("text").and_then(Value::as_str)
            {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn limpiar(t: &str) -> String {
    let mut s = t.replace(['\n', '\r', '\t'], " ");
    for mark in ["**", "__", "`"] {
        s = s.replace(mark, "");
    }
    s = s.trim().trim_start_matches('#').trim().to_string();
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !space {
                out.push(' ');
                space = true;
            }
        } else {
            out.push(c);
            space = false;
        }
    }
    if out.chars().count() > 100 {
        out = out.chars().take(99).collect::<String>();
        out.push('…');
    }
    out
}

pub(crate) fn casa(p: &str) -> String {
    let home = util::home().ok();
    match home {
        Some(h) => {
            let hs = h.to_string_lossy();
            if p == hs {
                "~".to_string()
            } else if let Some(rest) = p.strip_prefix(&format!("{hs}/")) {
                format!("~/{rest}")
            } else {
                p.to_string()
            }
        }
        None => p.to_string(),
    }
}

pub(crate) fn hace(t: SystemTime) -> String {
    let secs = t.elapsed().map(|d| d.as_secs()).unwrap_or(0);
    if secs < 60 {
        "ahora".to_string()
    } else if secs < 3600 {
        format!("hace {} min", secs / 60)
    } else if secs < 86400 {
        format!("hace {} h", secs / 3600)
    } else {
        format!("hace {} d", secs / 86400)
    }
}

pub(crate) enum Linea {
    Titulo(String),
    Meta(String),
    Quien(bool),
    Texto(String),
}

/// Header plus the last messages of a session, for the preview pane.
pub(crate) fn preview(s: &Sesion) -> Vec<Linea> {
    let mut out = vec![
        Linea::Titulo(s.title.clone()),
        Linea::Meta(format!("{}  ·  {}", casa(&s.cwd), hace(s.mtime))),
    ];
    let Ok(text) = fs::read_to_string(&s.path) else {
        return out;
    };
    let mut last: Vec<(bool, String)> = text
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v.get("isMeta").and_then(Value::as_bool) != Some(true))
        .filter(|v| v.get("isSidechain").and_then(Value::as_bool) != Some(true))
        .filter_map(|v| {
            let user = match v.get("type")?.as_str()? {
                "user" => true,
                "assistant" => false,
                _ => return None,
            };
            let t = texto(&v)
                .filter(|t| !t.starts_with('<') && !t.starts_with("[Request interrupted"))?;
            Some((user, limpiar(&t)))
        })
        .take(6)
        .collect();
    last.reverse();
    for (user, t) in last {
        out.push(Linea::Quien(user));
        out.push(Linea::Texto(t));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{limpiar, texto};
    use serde_json::Value;

    #[test]
    fn cleans_markdown_and_spaces() {
        assert_eq!(limpiar("**Title**\n\nbody"), "Title body");
    }

    #[test]
    fn reads_text_blocks() {
        let v: Value =
            serde_json::from_str(r#"{"message":{"content":[{"type":"text","text":"hello"}]}}"#)
                .unwrap();
        assert_eq!(texto(&v).as_deref(), Some("hello"));
    }
}
