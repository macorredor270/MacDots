//! New versions of MacDots and packages waiting. `update.sh` does the work.

mod progress;
mod run;

use std::{
    fs,
    process::{Command, Stdio},
};

use macdots_proto::{message::Event, paths};

pub use run::run;

/// Asks the servers, so it takes a while.
pub fn event() -> Event {
    let (latest, reachable) = match remote_head() {
        Some(head) => (new(&head).then(|| short(&head)), true),
        None => (None, false),
    };
    Event::Updates {
        current: head().unwrap_or_default(),
        latest,
        reachable,
        packages: packages(),
        // The installer deletes it when it ends well.
        unfinished: paths::state_dir().is_some_and(|dir| dir.join("progress").exists()),
    }
}

/// Short name of the version in use.
pub fn head() -> Option<String> {
    git(&["rev-parse", "--short", "HEAD"])
}

pub fn changes(count: usize) -> Vec<String> {
    let count = format!("-{count}");
    git(&["log", &count, "--pretty=format:%h · %s"])
        .map(|log| log.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

fn short(head: &str) -> String {
    head.chars().take(7).collect()
}

/// What is already inside this copy is not new. One that is not known makes git fail: it is.
fn new(head: &str) -> bool {
    git(&["merge-base", "--is-ancestor", head, "HEAD"]).is_none()
}

fn remote_head() -> Option<String> {
    let answer = git(&["ls-remote", "origin", "refs/heads/main"])?;
    let head = answer.split_whitespace().next()?;
    (head.len() >= 40 && head.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| head.into())
}

fn git(arguments: &[&str]) -> Option<String> {
    let output = Command::new("timeout")
        .args(["10", "git", "-C"])
        .arg(paths::project_dir()?)
        .args(arguments)
        // It asks on its own: it must never open a window for a password.
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// `checkupdates` works on a copy of the database: neither a password nor changes.
fn packages() -> u32 {
    let output = Command::new("timeout")
        .args(["60", "checkupdates", "--nocolor"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    output.map_or(0, |output| {
        let list = String::from_utf8_lossy(&output.stdout);
        let count = list.lines().filter(|line| !line.trim().is_empty()).count();
        u32::try_from(count).unwrap_or(u32::MAX)
    })
}

/// Parts of the installation that failed and were not repaired. The first column is only
/// for the installer.
pub fn failures() -> Vec<String> {
    paths::state_dir()
        .and_then(|dir| fs::read_to_string(dir.join("install.tsv")).ok())
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split_once('\t').map_or(line, |(_, text)| text).into())
        .collect()
}
