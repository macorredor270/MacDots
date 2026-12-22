//! What identifies the user and what only the user can read. Files of 1.x.

use std::{
    fs::{self, DirBuilder},
    io::Write,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::OnceLock,
};

use macdots_proto::paths;
use sha2::{Digest, Sha256};

use super::vault;
use crate::files;

/// A server cannot keep the computer busy for ever.
const MAX_BITS: u32 = 26;

pub fn dir() -> Result<PathBuf, String> {
    let dir = paths::state_dir()
        .ok_or("HOME is not set")?
        .join("comunidad");
    private(&dir).map(|()| dir)
}

pub fn cache() -> Result<PathBuf, String> {
    let dir = paths::cache_dir()
        .ok_or("HOME is not set")?
        .join("macdots/comunidad");
    private(&dir).map(|()| dir)
}

fn private(dir: &Path) -> Result<(), String> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(|error| format!("{}: {error}", dir.display()))
}

/// The key of the account, which is created the first time.
pub fn account() -> Result<String, String> {
    let hexadecimal =
        |text: &String| text.len() == 64 && text.bytes().all(|c| c.is_ascii_hexdigit());
    let saved = vault::read("clave")?.map(|text| text.trim().to_string());
    if let Some(key) = saved.filter(hexadecimal) {
        return Ok(key);
    }
    let key = vault::hex(&vault::random::<32>()?);
    vault::write("clave", &format!("{key}\n"))?;
    Ok(key)
}

pub fn has_age() -> bool {
    public().is_some()
}

/// Of the direct messages. Nothing without `age`.
pub fn public() -> Option<String> {
    static KEY: OnceLock<String> = OnceLock::new();
    if let Some(key) = KEY.get() {
        return Some(key.clone());
    }
    let identity = match identity() {
        Some(identity) => identity,
        None => {
            // The ones against quantum computers take 2000 characters. Older versions have no such option.
            let made = [&["-pq=false"][..], &[]].iter().find_map(|options| {
                let made = output(Command::new("age-keygen").args(*options), "");
                made.filter(|text| text.contains("AGE-SECRET-KEY-"))
            })?;
            vault::write("age.txt", &made)
                .inspect_err(|error| eprintln!("macd: chat: {error}"))
                .ok()?;
            made
        }
    };
    let key = output(Command::new("age-keygen").arg("-y"), &identity)?;
    Some(KEY.get_or_init(|| key.trim().into()).clone())
}

/// Nothing if there is none; one that cannot be read is not replaced.
fn identity() -> Option<String> {
    vault::read("age.txt")
        .inspect_err(|error| eprintln!("macd: chat: {error}"))
        .ok()?
}

pub fn seal(text: &str, keys: &[String]) -> Option<String> {
    output(age(keys).arg("-a"), text)
}

/// The identity goes through its input and never to the disk, so what is encrypted goes in a file.
pub fn open(sealed: &str) -> Option<String> {
    let path = super::files::temporary("sobre")?;
    let opened = files::write_private(&path, sealed)
        .ok()
        .and_then(|()| output(decrypt().arg(&path), &identity()?));
    // If it was not created, there is nothing to remove.
    let _ = fs::remove_file(&path);
    opened
}

pub fn seal_file(source: &Path, target: &Path, keys: &[String]) -> Option<()> {
    output(age(keys).arg("-o").arg(target).arg(source), "").map(drop)
}

pub fn open_file(source: &Path, target: &Path) -> Option<()> {
    output(decrypt().arg("-o").arg(target).arg(source), &identity()?).map(drop)
}

fn decrypt() -> Command {
    let mut command = Command::new("age");
    command.args(["-d", "-i", "-"]);
    command
}

fn age(keys: &[String]) -> Command {
    let mut command = Command::new("age");
    for key in keys {
        command.args(["-r", key]);
    }
    command
}

fn output(command: &mut Command, input: &str) -> Option<String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    // If it does not want it, how it ends tells.
    let _ = child.stdin.take()?.write_all(input.as_bytes());
    let output = child.wait_with_output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8(output.stdout).ok())?
}

/// The work that the server asks for to register: a number whose hash starts with zeros.
pub fn solve(challenge: &str, bits: u32) -> Option<String> {
    if !(1..=MAX_BITS).contains(&bits) {
        return None;
    }
    let start = Sha256::new_with_prefix(format!("{challenge}:"));
    (0_u64..).map(|number| number.to_string()).find(|number| {
        let hash = start.clone().chain_update(number).finalize();
        let first = u32::from_be_bytes([hash[0], hash[1], hash[2], hash[3]]);
        first.leading_zeros() >= bits
    })
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    #[test]
    fn solves_the_challenge() {
        let number = super::solve("abc", 12).unwrap();
        let hash = Sha256::digest(format!("abc:{number}"));
        assert!(hash[0] == 0 && hash[1] < 16);
        assert_eq!(super::solve("abc", 40), None);
    }
}
