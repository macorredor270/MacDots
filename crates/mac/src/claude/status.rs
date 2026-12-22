//! Claude Code status line: reads the session JSON on stdin, prints one line.
//! It also keeps the last plan usage in `state/usage-cache.json`.

use std::io::Read;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};

use super::sessions::base;

const CORAL: &str = "217;119;87";
const TEXTO: &str = "240;236;230";
const GRIS: &str = "145;136;129";
const TENUE: &str = "74;63;57";
const VERDE: &str = "126;198;153";
const AMBAR: &str = "229;192;123";
const ROJO: &str = "224;108;117";

fn c(color: &str, t: &str) -> String {
    format!("\x1b[38;2;{color}m{t}\x1b[0m")
}

fn level(p: i64) -> &'static str {
    if p < 50 {
        VERDE
    } else if p < 80 {
        AMBAR
    } else {
        ROJO
    }
}

pub(crate) fn tok(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1e6)
    } else if n >= 1000 {
        format!("{}k", n / 1000)
    } else {
        n.to_string()
    }
}

/// Visible width: skips colour escapes. shortcut: counts chars, wide CJK names drift, upgrade with unicode-width.
fn width(t: &str) -> usize {
    let mut n = 0;
    let mut esc = false;
    for ch in t.chars() {
        match (esc, ch) {
            (false, '\x1b') => esc = true,
            (true, 'm') => esc = false,
            (true, _) => {}
            _ => n += 1,
        }
    }
    n
}

fn pct(label: &str, p: i64) -> String {
    format!(
        "{} {}",
        c(GRIS, label),
        c(if p < 50 { GRIS } else { level(p) }, &format!("{p}%"))
    )
}

fn ahora() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// (branch, dirty files) of the folder; empty branch when it is not a repo or HEAD is detached.
pub(crate) fn git(path: &str) -> (String, usize) {
    let out = Command::new("git")
        .args([
            "--no-optional-locks",
            "-C",
            path,
            "status",
            "--porcelain=v2",
            "--branch",
        ])
        .output();
    let Ok(out) = out else {
        return (String::new(), 0);
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let branch = text
        .lines()
        .find_map(|l| l.strip_prefix("# branch.head "))
        .filter(|b| *b != "(detached)")
        .unwrap_or("")
        .to_string();
    let dirty = if branch.is_empty() {
        0
    } else {
        text.lines().filter(|l| !l.starts_with('#')).count()
    };
    (branch, dirty)
}

pub fn run() -> Result<(), String> {
    let mut raw = String::new();
    std::io::stdin()
        .read_to_string(&mut raw)
        .map_err(|e| e.to_string())?;
    let d: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let s = |p: &str| {
        d.pointer(p)
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
    };
    let n = |p: &str| d.pointer(p).and_then(Value::as_f64).unwrap_or(0.0);

    let columns = std::env::var("COLUMNS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(160)
        .saturating_sub(4);

    // Claude Code sends plan usage only after the first reply; before that use the last cache.
    let state = base().join("state");
    let cache = state.join("usage-cache.json");
    let mut limits: Map<String, Value> = std::fs::read_to_string(&cache)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.get("rate_limits").and_then(Value::as_object).cloned())
        .unwrap_or_default();
    if let Some(now) = d
        .get("rate_limits")
        .and_then(Value::as_object)
        .filter(|m| !m.is_empty())
    {
        limits.extend(now.clone());
        let tmp = state.join(format!("usage-cache.{}.tmp", std::process::id()));
        let body = json!({"ts": ahora(), "rate_limits": limits, "cost": d.pointer("/cost/total_cost_usd")});
        let _ = std::fs::create_dir_all(&state)
            .and_then(|_| std::fs::write(&tmp, body.to_string()))
            .and_then(|_| std::fs::rename(&tmp, &cache));
    }

    let path = s("/workspace/project_dir")
        .or_else(|| s("/workspace/current_dir"))
        .or_else(|| s("/cwd"))
        .map(String::from)
        .or_else(|| {
            std::env::current_dir()
                .ok()
                .map(|p| p.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    let home = crate::util::home()
        .map(|h| h.to_string_lossy().into_owned())
        .unwrap_or_default();
    let project = if path == home {
        "~"
    } else {
        path.rsplit('/').next().unwrap_or("")
    };
    let (branch, dirty) = git(&path);

    let size = n("/context_window/context_window_size") as u64;
    let used = n("/context_window/used_percentage") as i64;
    // input of the last request = what the context holds right now
    let tokens: u64 = [
        "input_tokens",
        "cache_creation_input_tokens",
        "cache_read_input_tokens",
    ]
    .iter()
    .map(|k| n(&format!("/context_window/current_usage/{k}")) as u64)
    .sum();
    let filled = ((used + 9) / 10).clamp(0, 10) as usize;
    let context = format!(
        "{}{} {}{}",
        c(
            if used >= 50 { level(used) } else { CORAL },
            &"▰".repeat(filled)
        ),
        c(TENUE, &"▱".repeat(10 - filled)),
        c(TEXTO, &tok(tokens)),
        c(GRIS, &format!("/{}  {used}%", tok(size))),
    );
    let mut left = c(
        GRIS,
        &format!(
            "{project}{}",
            if branch.is_empty() {
                String::new()
            } else {
                format!(":{branch}")
            }
        ),
    );
    if dirty > 0 {
        left += &c(AMBAR, &format!(" ●{dirty}"));
    }
    let effort = s("/effort/level")
        .map(|e| c(GRIS, &format!(" {e}")))
        .unwrap_or_default();
    let mut right = vec![
        context,
        c(CORAL, s("/model/display_name").unwrap_or("Claude")) + &effort,
    ];
    for (label, key) in [("5h", "five_hour"), ("7d", "seven_day")] {
        if let Some(w) = limits
            .get(key)
            .and_then(Value::as_object)
            .filter(|m| !m.is_empty())
        {
            let fresh = w.get("resets_at").and_then(Value::as_f64).unwrap_or(0.0) > ahora() as f64;
            let p = if fresh {
                w.get("used_percentage")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0) as i64
            } else {
                0
            };
            right.push(pct(label, p));
        }
    }
    let sep = c(TENUE, "  ·  ");
    while right.len() > 1 && width(&right.join(&sep)) + width(&left) + 2 > columns {
        right.pop();
    }
    let right = right.join(&sep);
    println!(
        "{left}{}{right}",
        " ".repeat(columns.saturating_sub(width(&left) + width(&right)).max(2))
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{tok, width};

    #[test]
    fn formats_tokens_and_ignores_colour_in_width() {
        assert_eq!(
            (tok(999), tok(80_000), tok(1_500_000)),
            ("999".into(), "80k".into(), "1.5M".into())
        );
        assert_eq!(width("\x1b[38;2;1;2;3mab\x1b[0m"), 2);
    }
}
