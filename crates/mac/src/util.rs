//! Utilidades compartidas: buscar programas, ejecutar comandos y menús rofi.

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
        if let Ok(md) = fs::metadata(&cand)
            && md.is_file()
            && md.permissions().mode() & 0o111 != 0
        {
            return Some(cand);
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

pub fn notify(titulo: &str, texto: &str) {
    let _ = Command::new("notify-send")
        .args(["-a", "MacDots", titulo, texto])
        .status();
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
    if sel.is_empty() { None } else { Some(sel) }
}
