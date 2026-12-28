//! Menú de portapapeles con rofi y cliphist.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::util;

fn require(program: &str) -> Result<(), String> {
    if util::has(program) {
        Ok(())
    } else {
        Err(format!("falta {program}"))
    }
}

pub fn clipboard() -> Result<(), String> {
    require("cliphist")?;
    require("wl-copy")?;
    require("rofi")?;
    let out = util::output("cliphist", &["list"])?;
    let lineas: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    if lineas.is_empty() {
        return Ok(());
    }
    // The first column is the number that `cliphist decode` needs, of no use to a person.
    let sel = match util::rofi_dmenu("clipboard", &lineas, &["-display-columns", "2"]) {
        Some(s) => s,
        None => return Ok(()),
    };
    copy(&sel)
}

/// Puts back an entry of `cliphist list`: the line, or only its number.
pub fn copy(entry: &str) -> Result<(), String> {
    let mut decode = Command::new("cliphist")
        .arg("decode")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("no pude abrir cliphist: {e}"))?;
    if let Some(mut stdin) = decode.stdin.take() {
        stdin
            .write_all(entry.as_bytes())
            .map_err(|e| format!("no pude enviar la entrada a cliphist: {e}"))?;
    }
    let stdout = decode
        .stdout
        .take()
        .ok_or_else(|| "cliphist no devolvió datos".to_string())?;
    let status = Command::new("wl-copy")
        .stdin(Stdio::from(stdout))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("no pude abrir wl-copy: {e}"))?;
    let _ = decode.wait();
    if status.success() {
        Ok(())
    } else {
        Err("no pude copiar la entrada".to_string())
    }
}
