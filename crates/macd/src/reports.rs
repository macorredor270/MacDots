//! Anonymous reports and the list of computers where MacDots is known to work.

use std::{
    fs,
    process::{Command, Stdio},
};

use macdots_proto::{
    message::{Event, Machine},
    paths, server,
};
use serde::Deserialize;

use crate::files;

const MOST: usize = 30;

/// Sent unless the user said no. `mac fallos` and the installer read the same file.
pub fn event() -> Event {
    let answer = paths::config_dir().and_then(|dir| fs::read_to_string(dir.join("informes")).ok());
    Event::Reports {
        on: answer.is_none_or(|answer| answer.trim() != "no"),
    }
}

pub fn set(on: bool) -> Event {
    let saved = paths::config_dir()
        .ok_or_else(|| "HOME is not set".to_string())
        .and_then(|dir| files::write(&dir.join("informes"), if on { "si\n" } else { "no\n" }));
    match saved {
        Ok(()) => event(),
        Err(message) => Event::Error { message },
    }
}

pub fn machines() -> Event {
    Event::Machines {
        machines: server::url().and_then(|url| ask(&url)),
    }
}

fn ask(url: &str) -> Option<Vec<Machine>> {
    let output = Command::new("curl")
        .args(["-fsS", "--max-time", "8", "--max-filesize", "1000000", "--"])
        .arg(format!("{url}/compat"))
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output.status.success().then(|| read(&output.stdout))?
}

fn read(answer: &[u8]) -> Option<Vec<Machine>> {
    #[derive(Deserialize)]
    struct Answer {
        equipos: Vec<Row>,
    }
    #[derive(Deserialize)]
    struct Row {
        modelo: String,
        instalaciones: u32,
        sin_fallos: u32,
    }
    let answer: Answer = serde_json::from_slice(answer).ok()?;
    let rows = answer.equipos.into_iter().take(MOST);
    Some(
        rows.map(|row| Machine {
            model: row.modelo,
            installs: row.instalaciones,
            clean: row.sin_fallos,
        })
        .collect(),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_list_of_the_server() {
        let answer = br#"{"equipos":[{"modelo":"X1","instalaciones":3,"sin_fallos":2,"ultima_version":"1.4"}]}"#;
        let machines = super::read(answer).unwrap();
        assert_eq!((machines[0].installs, machines[0].clean), (3, 2));
        assert_eq!(super::read(b"<html>"), None);
    }
}
