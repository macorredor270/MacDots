use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    sync::{Mutex, PoisonError},
};

use macdots_proto::message::Event;

use crate::settings;

/// They answer with the zone of the address that asks, and nothing else.
const SOURCES: [&str; 2] = ["https://ipapi.co/timezone/", "https://ipinfo.io/timezone"];

/// Zones whose password was refused in this session.
static REFUSED: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn event() -> Event {
    Event::Timezone {
        zone: current(),
        previous: None,
        unknown: false,
    }
}

pub fn sync(manual: bool) -> Event {
    // Held to the end, so two questions at once do not ask for the password twice.
    let mut refused = REFUSED.lock().unwrap_or_else(PoisonError::into_inner);
    if !manual {
        match settings::load() {
            Ok(settings) if settings.auto_timezone => {}
            Ok(_) => return event(),
            Err(message) => return Event::Error { message },
        }
    }
    let before = current();
    let Some(found) = SOURCES.into_iter().find_map(ask) else {
        return Event::Timezone {
            zone: before,
            previous: None,
            unknown: true,
        };
    };
    if found == before || !manual && refused.contains(&found) {
        return event();
    }
    match change(&found) {
        Ok(()) => Event::Timezone {
            zone: found,
            previous: Some(before),
            unknown: false,
        },
        Err(message) => {
            // Closing the password window is an answer too: the zone stays as it was.
            eprintln!("macd: {message}");
            refused.push(found);
            event()
        }
    }
}

fn current() -> String {
    // Without the link, the system uses UTC.
    fs::read_link("/etc/localtime")
        .ok()
        .and_then(|link| Some(link.to_str()?.split_once("zoneinfo/")?.1.to_string()))
        .unwrap_or_else(|| "UTC".into())
}

fn ask(url: &str) -> Option<String> {
    let output = Command::new("curl")
        .args(["-fsS", "--max-time", "6", "--max-filesize", "100", url])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let zone = String::from_utf8(output.stdout).ok()?.trim().to_string();
    is_zone(&zone).then_some(zone)
}

/// The answer comes from outside: only a zone this system knows is good.
fn is_zone(zone: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "/_+-".contains(c);
    zone.starts_with(|c: char| c.is_ascii_alphabetic())
        && zone.chars().all(plain)
        && Path::new("/usr/share/zoneinfo").join(zone).is_file()
}

/// The Polkit window of the session asks for the password.
fn change(zone: &str) -> Result<(), String> {
    let output = Command::new("timedatectl")
        .args(["set-timezone", zone])
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("timedatectl: {error}"))?;
    output.status.success().then_some(()).ok_or_else(|| {
        let message = String::from_utf8_lossy(&output.stderr);
        format!("timedatectl: {}", message.trim())
    })
}

#[cfg(test)]
mod tests {
    use super::is_zone;

    #[test]
    fn only_known_zones() {
        assert!(is_zone("Europe/Madrid"));
        assert!(is_zone("America/Argentina/Buenos_Aires"));
        for bad in [
            "",
            "Europe",
            "Nowhere/City",
            "../../../etc/passwd",
            "/etc/passwd",
            "--help",
        ] {
            assert!(!is_zone(bad), "{bad}");
        }
    }
}
