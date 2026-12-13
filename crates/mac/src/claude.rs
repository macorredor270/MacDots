//! Claude Code sessions: list, folder filter, preview, and selector.
//!
//! Each row uses tabs: `id \t cwd \t text`. The zsh function can split the id
//! and folder without ambiguity.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use serde_json::Value;

use crate::util;

struct Sesion {
    mtime: SystemTime,
    id: String,
    cwd: String,
    title: String,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let base = std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| util::home().unwrap_or_default().join(".claude"));
    let mut sesiones = leer(&base);
    let cwd = std::env::current_dir().unwrap_or_default();

    if args.iter().any(|a| a == "--here") {
        let cwd_s = cwd.to_string_lossy().to_string();
        sesiones.retain(|s| s.cwd == cwd_s);
    }
    sesiones.sort_by_key(|a| std::cmp::Reverse(a.mtime));

    if let Some(pos) = args.iter().position(|a| a == "--preview") {
        if let Some(id) = args.get(pos + 1) {
            return preview(&sesiones, id);
        }
    }
    if args.iter().any(|a| a == "--pick") {
        return pick(&sesiones, &cwd);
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

fn leer(base: &Path) -> Vec<Sesion> {
    let projects = base.join("projects");
    let dirs = match fs::read_dir(&projects) {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for dir in dirs.flatten() {
        let path = dir.path();
        if !path.is_dir() {
            continue;
        }
        let files = match fs::read_dir(&path) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for f in files.flatten() {
            let p = f.path();
            if p.extension().and_then(|e| e.to_str()) != Some("jsonl") {
                continue;
            }
            let mtime = f
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            if let Some((id, cwd, title)) = leer_archivo(&p) {
                out.push(Sesion {
                    mtime,
                    id,
                    cwd,
                    title,
                });
            }
        }
    }
    out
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
        if cwd.is_none() {
            if let Some(c) = v.get("cwd").and_then(Value::as_str) {
                cwd = Some(c.to_string());
            }
        }
        let tipo = v.get("type").and_then(Value::as_str).unwrap_or("");
        if tipo == "ai-title" || tipo == "custom-title" {
            if let Some(t) = v
                .get("customTitle")
                .or_else(|| v.get("aiTitle"))
                .and_then(Value::as_str)
            {
                let t = limpiar(t);
                if !t.is_empty() {
                    title = Some(t);
                }
            }
        }
        let side = v
            .get("isSidechain")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let meta = v.get("isMeta").and_then(Value::as_bool).unwrap_or(false);
        if (tipo == "user" || tipo == "assistant") && !side && !meta {
            if let Some(t) = texto(&v) {
                if !t.starts_with('<') && tipo == "user" && primero.is_none() {
                    primero = Some(limpiar(&t));
                }
            }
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
            if item.get("type").and_then(Value::as_str) == Some("text") {
                if let Some(t) = item.get("text").and_then(Value::as_str) {
                    return Some(t.to_string());
                }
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

fn casa(p: &str) -> String {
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

fn hace(t: SystemTime) -> String {
    let secs = t.elapsed().map(|d| d.as_secs()).unwrap_or(0);
    if secs < 60 {
        "now".to_string()
    } else if secs < 3600 {
        format!("{} min ago", secs / 60)
    } else if secs < 86400 {
        format!("{} h ago", secs / 3600)
    } else {
        format!("{} d ago", secs / 86400)
    }
}

fn pick(sesiones: &[Sesion], cwd: &Path) -> Result<(), String> {
    let cwd_s = cwd.to_string_lossy().to_string();
    let mut lineas = vec![format!(
        "NEW\t{}\t✨ New session  ·  {}",
        cwd_s,
        casa(&cwd_s)
    )];
    for s in sesiones.iter().take(300) {
        lineas.push(format!(
            "{}\t{}\t{}  {}  │  {}",
            s.id,
            s.cwd,
            hace(s.mtime),
            casa(&s.cwd),
            s.title
        ));
    }

    let sel = fzf(&lineas).or_else(|| util::rofi_dmenu("claude", &lineas, &[]));
    match sel {
        Some(s) => {
            println!("{s}");
            Ok(())
        }
        None => std::process::exit(1),
    }
}

fn fzf(lineas: &[String]) -> Option<String> {
    if !util::has("fzf") {
        return None;
    }
    let delim = format!("--delimiter={}", '\t');
    let mut child = Command::new("fzf")
        .args([
            "--height=90%",
            "--reverse",
            "--prompt=claude › ",
            &delim,
            "--with-nth=3",
            "--preview",
            "claude-sessions --preview {1}",
            "--preview-window=right:55%,border-left",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let mut text = lineas.join("\n");
        text.push('\n');
        let _ = stdin.write_all(text.as_bytes());
    }
    let out = child.wait_with_output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout)
        .trim_end_matches('\n')
        .to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn preview(sesiones: &[Sesion], id: &str) -> Result<(), String> {
    let s = sesiones
        .iter()
        .find(|s| s.id == id)
        .ok_or_else(|| format!("session not found: {id}"))?;
    println!("{}", s.title);
    println!("{}", casa(&s.cwd));
    println!("{}  ·  {}", s.id, hace(s.mtime));
    Ok(())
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
