//! Is everything working? Each check says so with a sentence of the translations.

use std::{
    fs,
    path::Path,
    process::{self, Command, Stdio},
    thread,
};

use macdots_proto::{
    message::{Check, Event, Level},
    paths,
};
use serde_json::Value;

use crate::equalizer;

const LINKS: [&str; 4] = [
    "hypr/hyprland.lua",
    "hypr/hypridle.conf",
    "kitty/kitty.conf",
    "mimeapps.list",
];
const SESSION: [&str; 2] = ["hypridle", "wl-paste"];
const OUTDATED_QT: &str = "Quickshell was built against Qt";
/// Said on every computer without them: nothing is broken.
const HARMLESS: [&str; 2] = ["UPower", "Failed to register with host portal"];

pub fn event() -> Event {
    let checks: [fn() -> Vec<Check>; 9] = [
        core,
        hyprland,
        audio,
        kernel,
        network,
        notifications,
        session,
        links,
        repository,
    ];
    // Almost all the time goes in waiting for other programs.
    let checks = thread::scope(|scope| {
        let running: Vec<_> = checks.map(|check| scope.spawn(check)).into();
        running
            .into_iter()
            .flat_map(|check| check.join().unwrap_or_default())
            .chain(log())
            .collect()
    });
    Event::Diagnostics { checks }
}

fn check(id: &str, level: Level, text: &str, values: &[String]) -> Vec<Check> {
    vec![Check {
        id: id.into(),
        level,
        text: text.into(),
        values: values.to_vec(),
    }]
}

fn core() -> Vec<Check> {
    let memory = fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            let line = status
                .lines()
                .find_map(|line| line.strip_prefix("VmRSS:"))?;
            line.trim().split(' ').next()?.parse::<f64>().ok()
        })
        .unwrap_or_default();
    let memory = format!("{:.1} MB", memory / 1024.0);
    check(
        "core",
        Level::Ok,
        "running",
        &[process::id().to_string(), memory],
    )
}

fn hyprland() -> Vec<Check> {
    let ask = |what| serde_json::from_str::<Value>(&output("hyprctl", &["-j", what])?).ok();
    let Some(version) = ask("version") else {
        return check("hyprland", Level::Error, "silent", &[]);
    };
    let version = version["version"].as_str().unwrap_or_default().to_string();
    // Without errors it answers with one that is empty.
    let errors = ask("configerrors")
        .and_then(|errors| Some(errors.as_array()?.iter().filter(|e| **e != "").count()))
        .unwrap_or_default();
    if errors == 0 {
        check("hyprland", Level::Ok, "good", &[version])
    } else {
        check(
            "hyprland",
            Level::Warning,
            "errors",
            &[version, errors.to_string()],
        )
    }
}

fn audio() -> Vec<Check> {
    let Some(sink) = output("pactl", &["get-default-sink"]) else {
        return check("audio", Level::Error, "silent", &[]);
    };
    let text = match equalizer::event() {
        Event::Equalizer { on: true, .. } => "equalized",
        _ => "plain",
    };
    check("audio", Level::Ok, text, &[sink])
}

fn kernel() -> Vec<Check> {
    let read = |path| {
        fs::read_to_string(path).map_or_else(|_| "—".to_string(), |text| text.trim().to_string())
    };
    let scheduler = read("/sys/kernel/sched_ext/root/ops");
    let governor = read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor");
    let tcp = read("/proc/sys/net/ipv4/tcp_congestion_control");
    let level = if scheduler != "—" && tcp == "bbr" {
        Level::Ok
    } else {
        Level::Warning
    };
    check("kernel", level, "state", &[scheduler, governor, tcp])
}

fn network() -> Vec<Check> {
    let state = output("nmcli", &["-t", "-f", "STATE", "general"]);
    match state.as_deref() {
        Some("connected") => check("network", Level::Ok, "connected", &[]),
        Some(_) => check("network", Level::Warning, "disconnected", &[]),
        None => check("network", Level::Warning, "silent", &[]),
    }
}

/// Only one program of the session can receive them: the first that asks.
fn notifications() -> Vec<Check> {
    let status = output(
        "busctl",
        &["--user", "status", "org.freedesktop.Notifications"],
    );
    match status.as_deref().and_then(owner) {
        Some("quickshell" | "qs") => check("notifications", Level::Ok, "good", &[]),
        Some(other) => check("notifications", Level::Error, "taken", &[other.to_string()]),
        None => check("notifications", Level::Error, "none", &[]),
    }
}

/// Name of the process in what `busctl status` answers.
fn owner(status: &str) -> Option<&str> {
    status.lines().find_map(|line| line.strip_prefix("Comm="))
}

fn session() -> Vec<Check> {
    let missing: Vec<_> = SESSION
        .into_iter()
        .filter(|name| output("pgrep", &["-x", name]).is_none())
        .collect();
    if missing.is_empty() {
        check("session", Level::Ok, "good", &[SESSION.join(", ")])
    } else {
        check("session", Level::Warning, "missing", &[missing.join(", ")])
    }
}

fn links() -> Vec<Check> {
    let missing: Vec<_> = LINKS
        .into_iter()
        .filter(|name| !paths::config_home().is_some_and(|dir| dir.join(name).exists()))
        .collect();
    if missing.is_empty() {
        check("links", Level::Ok, "good", &[LINKS.len().to_string()])
    } else {
        check("links", Level::Warning, "missing", &[missing.join(", ")])
    }
}

fn repository() -> Vec<Check> {
    let git = |args: &[&str]| {
        let project = paths::project_dir()?;
        output("git", &[&["-C", project.to_str()?], args].concat())
    };
    let Some((branch, commit)) =
        git(&["rev-parse", "--abbrev-ref", "HEAD"]).zip(git(&["rev-parse", "--short", "HEAD"]))
    else {
        return check("repository", Level::Warning, "none", &[]);
    };
    let clean = git(&["status", "--porcelain"]).is_some_and(|changes| changes.is_empty());
    let text = if clean { "clean" } else { "changed" };
    check("repository", Level::Ok, text, &[branch, commit])
}

fn log() -> Vec<Check> {
    let text = paths::shell_log()
        .and_then(|path| read_lossy(&path))
        .unwrap_or_default();
    let (outdated, warnings) = read_log(&text);
    let mut checks = if warnings == 0 {
        check("log", Level::Ok, "clean", &[])
    } else {
        check("log", Level::Warning, "warnings", &[warnings.to_string()])
    };
    if outdated {
        checks.extend(check("qt", Level::Warning, "outdated", &[]));
    }
    checks
}

fn read_lossy(path: &Path) -> Option<String> {
    Some(String::from_utf8_lossy(&fs::read(path).ok()?).into_owned())
}

/// The mismatch of Qt has a check of its own: it is solved by updating a package.
fn read_log(text: &str) -> (bool, usize) {
    // The log keeps older sessions: only what happened since the bar last started counts.
    let start = text
        .match_indices("Launching config:")
        .filter(|(at, _)| {
            let line = text[*at..].lines().next().unwrap_or_default();
            line.contains("shell.qml")
        })
        .last()
        .map_or(0, |(at, _)| at);
    let text = &text[start..];
    let warnings = text
        .lines()
        .filter(|line| {
            [" WARN", " ERROR", "panicked at "]
                .iter()
                .any(|mark| line.contains(mark))
        })
        .filter(|line| !line.contains(OUTDATED_QT))
        .filter(|line| !HARMLESS.iter().any(|known| line.contains(known)))
        .count();
    (text.contains(OUTDATED_QT), warnings)
}

fn output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_owner_of_the_notifications_is_read() {
        let status = "PID=1770\nPPID=1\nTTY=n/a\nComm=dunst\nCommandLine=dunst -print\n";
        assert_eq!(super::owner(status), Some("dunst"));
        assert_eq!(super::owner("PID=1\n"), None);
    }

    #[test]
    fn the_qt_warning_is_counted_apart() {
        let log = "\x1b[33m  WARN\x1b[0m: Quickshell was built against Qt 6.12.0 but\n\
                   \x1b[32m  INFO\x1b[0m: Configuration Loaded\n\
                   \x1b[31m ERROR\x1b[0m qml: macd: no\n";
        assert_eq!(super::read_log(log), (true, 1));
        assert_eq!(super::read_log("  INFO: x\n"), (false, 0));
        let old =
            " ERROR old\n INFO: Launching config: \"q/shell.qml\"\n WARN quickshell.dbus: UPower\n";
        assert_eq!(super::read_log(old), (false, 0));
    }
}
