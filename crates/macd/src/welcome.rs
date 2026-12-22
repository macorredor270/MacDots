//! What to open at the start, and what this computer is.

use std::{fs, process::Command};

use macdots_proto::{
    message::{Event, Opening},
    paths,
};

use crate::{files, settings, updates};

/// Files of 1.x, so that nobody goes through the setup again.
const SEEN: &str = "welcomed_sha";
const BOOT: &str = "welcome_boot";
const SETUP: &str = "primer-arranque";
const SETUP_DONE: &str = "hecho";
const CHANGES: usize = 12;

/// Asking counts as having started: restarting the shell must not open it again.
pub fn event() -> Event {
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default();
    let new_boot = !boot.is_empty() && read(BOOT).as_deref() != Some(boot.trim());
    if new_boot && let Err(message) = write(BOOT, boot.trim()) {
        return Event::Error { message };
    }
    let on_boot = settings::load().is_ok_and(|settings| settings.welcome_on_boot);
    Event::Welcome {
        open: opening(
            updates::head().as_deref(),
            read(SEEN).as_deref(),
            read(SETUP).as_deref(),
            new_boot && on_boot,
        ),
    }
}

fn opening(
    head: Option<&str>,
    seen: Option<&str>,
    setup: Option<&str>,
    boot: bool,
) -> Option<Opening> {
    let updated = head.is_some_and(|head| seen.is_some_and(|seen| seen != head));
    match setup {
        // Left halfway.
        Some(step) if step != SETUP_DONE => Some(Opening::Setup),
        // Whoever comes from a version without it sees it once.
        None if updated || (head.is_some() && seen.is_none()) => Some(Opening::Setup),
        _ if updated => Some(Opening::News),
        _ if boot => Some(Opening::Help),
        _ => None,
    }
}

/// The news of this version have been read and, with `setup`, the assistant is over.
pub fn seen(setup: bool) -> Event {
    let save = || {
        if setup {
            write(SETUP, SETUP_DONE)?;
        }
        updates::head().map_or(Ok(()), |head| write(SEEN, &head))
    };
    match save() {
        Ok(()) => Event::Welcome { open: None },
        Err(message) => Event::Error { message },
    }
}

fn read(name: &str) -> Option<String> {
    let text = fs::read_to_string(paths::state_dir()?.join(name)).ok()?;
    Some(text.trim().to_string()).filter(|text| !text.is_empty())
}

fn write(name: &str, text: &str) -> Result<(), String> {
    let path = paths::state_dir().ok_or("HOME is not set")?.join(name);
    files::write(&path, &format!("{text}\n"))
}

pub fn system() -> Event {
    let first = |path: &str, key: &str, separator: char| {
        fs::read_to_string(path).ok().and_then(|text| {
            let line = text.lines().find(|line| line.starts_with(key))?;
            let value = line.split_once(separator)?.1.trim().trim_matches('"');
            Some(value.to_string())
        })
    };
    let output = |program: &str, arguments: &[&str]| {
        Command::new(program)
            .args(arguments)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
            .unwrap_or_default()
    };
    let hyprland = output("hyprctl", &["version"]);
    let memory = first("/proc/meminfo", "MemTotal", ':')
        .and_then(|text| text.split(' ').next()?.parse::<u64>().ok())
        .unwrap_or_default();
    Event::System {
        os: first("/etc/os-release", "PRETTY_NAME", '=').unwrap_or_default(),
        kernel: fs::read_to_string("/proc/sys/kernel/osrelease")
            .unwrap_or_default()
            .trim()
            .into(),
        compositor: hyprland
            .split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" "),
        processor: first("/proc/cpuinfo", "model name", ':').unwrap_or_default(),
        graphics: graphics(&output("lspci", &["-mm"])),
        memory: memory * 1024,
        commit: updates::head().unwrap_or_default(),
        project: paths::project_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
        changes: updates::changes(CHANGES),
        failures: updates::failures(),
    }
}

/// `08:00.0 "VGA compatible controller" "NVIDIA Corporation" "GA107 [GeForce RTX 3050]" ...`
fn graphics(list: &str) -> String {
    let device = list.lines().find_map(|line| {
        let fields: Vec<_> = line.split('"').skip(1).step_by(2).collect();
        let class = fields.first()?;
        ["VGA", "3D", "Display"]
            .iter()
            .any(|kind| class.starts_with(kind))
            .then(|| fields.get(2).copied())?
    });
    // The commercial name goes between brackets, when it has one.
    let name = device.unwrap_or_default();
    name.split_once('[')
        .and_then(|(_, rest)| rest.split_once(']'))
        .map_or(name, |(name, _)| name)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_start_opens_the_right_thing() {
        let done = Some(SETUP_DONE);
        let head = Some("b");
        assert_eq!(opening(head, None, None, true), Some(Opening::Setup));
        assert_eq!(
            opening(head, head, Some("red"), false),
            Some(Opening::Setup)
        );
        assert_eq!(opening(head, Some("a"), None, false), Some(Opening::Setup));
        assert_eq!(opening(head, Some("a"), done, true), Some(Opening::News));
        assert_eq!(opening(head, head, done, true), Some(Opening::Help));
        assert_eq!(opening(head, head, done, false), None);
        // Without git nothing is new.
        assert_eq!(opening(None, None, None, false), None);
    }

    #[test]
    fn finds_the_graphics_card() {
        let list = "00:00.0 \"Host bridge\" \"AMD\" \"Root\" \"x\" \"y\"\n\
                    08:00.0 \"VGA compatible controller\" \"NVIDIA Corporation\" \"GA107 [GeForce RTX 3050 6GB]\" -ra1 \"A\" \"B\"";
        assert_eq!(graphics(list), "GeForce RTX 3050 6GB");
        assert_eq!(graphics(""), "");
    }
}
