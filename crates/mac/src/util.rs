//! Utilidades compartidas: buscar programas, ejecutar, rofi y escapar JSON.

use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

pub fn which(program: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let cand = dir.join(program);
        if let Ok(md) = fs::metadata(&cand) {
            if md.is_file() && md.permissions().mode() & 0o111 != 0 {
                return Some(cand);
            }
        }
    }
    None
}

pub fn has(program: &str) -> bool {
    which(program).is_some()
}

pub fn home() -> Result<PathBuf, String> {
    env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| "no encuentro la variable HOME".to_string())
}

pub fn output(program: &str, args: &[&str]) -> Result<Output, String> {
    Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("no pude ejecutar {program}: {e}"))
}

pub fn output_trim(program: &str, args: &[&str]) -> Option<String> {
    let out = output(program, args).ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Menú de rofi. Devuelve `None` si se cancela o no hay programa.
pub fn rofi_dmenu(prompt: &str, lines: &[String], extra: &[&str]) -> Option<String> {
    if !has("rofi") {
        return None;
    }
    let mut cmd = Command::new("rofi");
    cmd.arg("-dmenu")
        .arg("-i")
        .arg("-p")
        .arg(prompt)
        .args(extra)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let mut text = lines.join("\n");
        text.push('\n');
        let _ = stdin.write_all(text.as_bytes());
    }
    let out = child.wait_with_output().ok()?;
    if !out.status.success() {
        return None;
    }
    let sel = String::from_utf8_lossy(&out.stdout)
        .trim_end_matches('\n')
        .to_string();
    if sel.is_empty() {
        None
    } else {
        Some(sel)
    }
}

/// Contraseña escrita en rofi (no se escribe en disco).
pub fn rofi_password(prompt: &str) -> Option<String> {
    if !has("rofi") {
        return None;
    }
    let out = Command::new("rofi")
        .args(["-dmenu", "-password", "-p", prompt])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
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

/// Separa por `sep` respetando los escapes de nmcli (`\:` y `\\`).
pub fn split_escaped(line: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == sep {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    out.push(cur);
    out
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapa_json() {
        assert_eq!(json_escape("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
    }

    #[test]
    fn separa_escapes_de_nmcli() {
        assert_eq!(
            split_escaped("mi\\:red:80:WPA2", ':'),
            vec!["mi:red", "80", "WPA2"]
        );
    }
}
