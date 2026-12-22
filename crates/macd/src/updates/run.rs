use std::{
    io::{self, BufRead, BufReader},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
};

use macdots_proto::{message::Event, paths};

use super::{head, progress::Progress};
use crate::bus;

static RUNNING: AtomicBool = AtomicBool::new(false);

/// Sends each advance; the answer is the last one.
pub fn run() -> Event {
    if RUNNING.swap(true, Ordering::AcqRel) {
        return Event::Error {
            message: "already updating".into(),
        };
    }
    let before = head();
    let mut progress = Progress::new();
    let result = follow(&mut progress);
    if let Err(error) = &result {
        eprintln!("macd: actualizar.sh: {error}");
    }
    let failed = !matches!(result, Ok(true));
    progress.finish(failed);
    RUNNING.store(false, Ordering::Release);
    event(&progress, false, failed, head() != before, Vec::new())
}

fn follow(progress: &mut Progress) -> io::Result<bool> {
    let project = paths::project_dir().ok_or(io::ErrorKind::NotFound)?;
    let (reader, writer) = io::pipe()?;
    let mut child = Command::new("sh")
        .arg(project.join("actualizar.sh"))
        .current_dir(&project)
        .env("NO_COLOR", "1")
        .env("TERM", "dumb")
        .env("MACDOTS_NONINTERACTIVE", "1")
        .env("MACDOTS_GUI", "1")
        .env("SUDO_ASKPASS", project.join("scripts/askpass"))
        // Nobody can answer there.
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes")
        .stdin(Stdio::null())
        .stdout(writer.try_clone()?)
        .stderr(writer)
        .spawn()?;
    for line in BufReader::new(reader).split(b'\n') {
        let line = plain(&String::from_utf8_lossy(&line?));
        // The drawing of the start.
        if !line.trim().is_empty() && line.chars().all(|c| "█▀▄ ".contains(c)) {
            continue;
        }
        progress.feed(&line);
        // Without the shell the update goes on: it is worse to leave it half done.
        if let Err(error) = bus::send(&event(progress, true, false, false, vec![line])) {
            eprintln!("macd: {error}");
        }
    }
    Ok(child.wait()?.success())
}

fn event(
    progress: &Progress,
    running: bool,
    failed: bool,
    changed: bool,
    lines: Vec<String>,
) -> Event {
    Event::UpdateProgress {
        running,
        failed,
        changed,
        steps: progress.steps.clone(),
        activity: progress.activity.clone(),
        totals: progress.totals.clone(),
        lines,
    }
}

/// Without colours or cursor movements.
fn plain(line: &str) -> String {
    let mut text = String::with_capacity(line.len());
    let mut characters = line.chars().peekable();
    while let Some(character) = characters.next() {
        if character == '\u{1b}' {
            if characters.next_if_eq(&'[').is_some() {
                for part in characters.by_ref() {
                    if part.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else if character != '\r' {
            text.push(character);
        }
    }
    text.truncate(text.trim_end().len());
    text
}

#[cfg(test)]
mod tests {
    #[test]
    fn removes_the_escapes() {
        assert_eq!(
            super::plain("\u{1b}[1;32mOK\u{1b}[0m  hecho \r"),
            "OK  hecho"
        );
    }
}
