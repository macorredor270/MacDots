//! What identifies the user and what only the user can read. Files of 1.x.

use std::{
    fs::{self, DirBuilder, File},
    io::{Read, Write},
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::OnceLock,
};

use macdots_proto::paths;
use sha2::{Digest, Sha256};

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

/// The header with the key of the account, which is created the first time.
pub fn header() -> Result<PathBuf, String> {
    let dir = dir()?;
    let path = dir.join("clave");
    let hexadecimal =
        |text: &String| text.len() == 64 && text.bytes().all(|c| c.is_ascii_hexdigit());
    let saved = fs::read_to_string(&path).map(|text| text.trim().to_string());
    let key = match saved.ok().filter(hexadecimal) {
        Some(key) => key,
        None => {
            let key = random().map_err(|error| format!("/dev/urandom: {error}"))?;
            files::write_private(&path, &format!("{key}\n"))?;
            key
        }
    };
    let header = dir.join("cabecera");
    let text = format!("Authorization: Bearer {key}\n");
    if fs::read_to_string(&header).ok().as_deref() != Some(&text) {
        files::write_private(&header, &text)?;
    }
    Ok(header)
}

fn random() -> std::io::Result<String> {
    let mut bytes = [0; 32];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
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
    let path = identity()?;
    if !path.exists() {
        // The ones against quantum computers take 2000 characters. Older versions have no such option.
        let made = [&["-pq=false", "-o"][..], &["-o"]].iter().any(|options| {
            let mut command = Command::new("age-keygen");
            command.args(*options).arg(&path);
            output(&mut command, "").is_some()
        });
        if !made {
            return None;
        }
    }
    let key = output(Command::new("age-keygen").arg("-y").arg(&path), "")?;
    Some(KEY.get_or_init(|| key.trim().into()).clone())
}

fn identity() -> Option<PathBuf> {
    Some(dir().ok()?.join("age.txt"))
}

pub fn seal(text: &str, keys: &[String]) -> Option<String> {
    output(age(keys).arg("-a"), text)
}

pub fn open(sealed: &str) -> Option<String> {
    output(
        Command::new("age").args(["-d", "-i"]).arg(identity()?),
        sealed,
    )
}

pub fn seal_file(source: &Path, target: &Path, keys: &[String]) -> Option<()> {
    output(age(keys).arg("-o").arg(target).arg(source), "").map(drop)
}

pub fn open_file(source: &Path, target: &Path) -> Option<()> {
    let mut command = Command::new("age");
    command.args(["-d", "-i"]).arg(identity()?).arg("-o");
    output(command.arg(target).arg(source), "").map(drop)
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
