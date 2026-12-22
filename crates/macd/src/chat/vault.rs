//! What stays on the disk, encrypted with a password of the user: the key of the account, the one of
//! the direct messages and the names of the conversations. Messages are never written.
//!
//! The password opens a random key (Argon2id), which encrypts the files (XChaCha20-Poly1305), so
//! changing it does not write them again.

use std::{
    fs,
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305,
    aead::{Aead, Payload},
};
use serde::{Deserialize, Serialize};

use super::keys;
use crate::files;

pub const FILES: [&str; 4] = ["clave", "age.txt", "leido.json", "silencio.json"];
/// Of 1.x: the key of the account again, for `curl`.
const OLD_HEADER: &str = "cabecera";
const LOCK: &str = "cifrado.json";
const MARK: &str = "macdots-cifrado-1 ";
/// 64 MiB for each attempt, so that trying many is expensive.
const MEMORY: u32 = 64 * 1024;
const PASSES: u32 = 3;
pub const SHORTEST: usize = 8;

type Key = [u8; 32];

#[derive(Serialize, Deserialize)]
struct Lock {
    salt: String,
    key: String,
}

/// The one that encrypts the files, while it is open.
static OPEN: Mutex<Option<Key>> = Mutex::new(None);

fn open_key() -> MutexGuard<'static, Option<Key>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn protected() -> bool {
    keys::dir().is_ok_and(|dir| dir.join(LOCK).exists())
}

pub fn locked() -> bool {
    protected() && open_key().is_none()
}

/// Nothing: it does not exist yet.
pub fn read(name: &str) -> Result<Option<String>, String> {
    let path = keys::dir()?.join(name);
    let Some(text) = text(&path)? else {
        return Ok(None);
    };
    // Halfway through the encryption some still are as they were.
    let Some(sealed) = text.strip_prefix(MARK) else {
        return Ok(Some(text));
    };
    let key = open_key().ok_or("the chat is locked")?;
    let plain = unseal(&key, name, sealed).ok_or_else(|| format!("{name}: does not open"))?;
    String::from_utf8(plain)
        .map(Some)
        .map_err(|error| format!("{name}: {error}"))
}

pub fn write(name: &str, text: &str) -> Result<(), String> {
    let path = keys::dir()?.join(name);
    if !protected() {
        return files::write_private(&path, text);
    }
    let key = open_key().ok_or("the chat is locked")?;
    let sealed = seal(&key, name, text.as_bytes())?;
    files::write_private(&path, &format!("{MARK}{sealed}\n"))
}

/// `false`: it is not the password.
pub fn unlock(password: &str) -> Result<bool, String> {
    let Some(key) = key_of(&keys::dir()?, password)? else {
        return Ok(false);
    };
    *open_key() = Some(key);
    // Whatever was left halfway.
    seal_files()?;
    Ok(true)
}

/// Encrypts everything, or only changes the password.
pub fn protect(password: &str) -> Result<(), String> {
    let known = *open_key();
    let key = match known {
        Some(key) => key,
        None => random()?,
    };
    let salt: [u8; 32] = random()?;
    let lock = Lock {
        salt: hex(&salt),
        key: seal(&derive(password, &salt)?, LOCK, &key)?,
    };
    let text = serde_json::to_string(&lock).map_err(|error| error.to_string())?;
    files::write_private(&keys::dir()?.join(LOCK), &text)?;
    *open_key() = Some(key);
    seal_files()
}

/// Everything as it was. It has to be open.
pub fn unprotect() -> Result<(), String> {
    let dir = keys::dir()?;
    for name in FILES {
        if let Some(text) = read(name)? {
            files::write_private(&dir.join(name), &text)?;
        }
    }
    remove(&dir.join(LOCK))?;
    *open_key() = None;
    Ok(())
}

pub fn is_password(password: &str) -> Result<bool, String> {
    key_of(&keys::dir()?, password).map(|key| key.is_some())
}

fn seal_files() -> Result<(), String> {
    let dir = keys::dir()?;
    for name in FILES {
        let plain = text(&dir.join(name))?.filter(|text| !text.starts_with(MARK));
        if let Some(text) = plain {
            write(name, &text)?;
        }
    }
    remove(&dir.join(OLD_HEADER))
}

fn key_of(dir: &Path, password: &str) -> Result<Option<Key>, String> {
    let broken = || format!("{LOCK}: not valid");
    let text = text(&dir.join(LOCK))?.ok_or_else(broken)?;
    let lock: Lock = serde_json::from_str(&text).map_err(|_| broken())?;
    let salt = unhex(&lock.salt).ok_or_else(broken)?;
    let key = unseal(&derive(password, &salt)?, LOCK, &lock.key);
    Ok(key.and_then(|key| key.try_into().ok()))
}

fn derive(password: &str, salt: &[u8]) -> Result<Key, String> {
    let mut key = Key::default();
    let params = Params::new(MEMORY, PASSES, 1, None).map_err(|error| error.to_string())?;
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|error| error.to_string())?;
    Ok(key)
}

/// Tied to its name: one file does not pass for another.
fn seal(key: &Key, name: &str, plain: &[u8]) -> Result<String, String> {
    let nonce: [u8; 24] = random()?;
    let payload = Payload {
        msg: plain,
        aad: name.as_bytes(),
    };
    let sealed = XChaCha20Poly1305::new(&(*key).into())
        .encrypt(&nonce.into(), payload)
        .map_err(|error| error.to_string())?;
    Ok(hex(&nonce) + &hex(&sealed))
}

fn unseal(key: &Key, name: &str, sealed: &str) -> Option<Vec<u8>> {
    let bytes = unhex(sealed.trim())?;
    let (nonce, sealed) = bytes.split_first_chunk::<24>()?;
    let payload = Payload {
        msg: sealed,
        aad: name.as_bytes(),
    };
    XChaCha20Poly1305::new(&(*key).into())
        .decrypt(&(*nonce).into(), payload)
        .ok()
}

fn text(path: &PathBuf) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn remove(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(format!("{}: {error}", path.display()))
        }
        _ => Ok(()),
    }
}

pub fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut bytes = [0; N];
    fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .map_err(|error| format!("/dev/urandom: {error}"))?;
    Ok(bytes)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let pairs = text.as_bytes().chunks(2);
    pairs
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{derive, seal, unhex, unseal};

    #[test]
    fn only_opens_with_its_key_and_its_name() {
        let key = derive("a long password", b"a salt of the test").unwrap();
        let sealed = seal(&key, "clave", b"secret").unwrap();
        assert!(
            !unhex(&sealed)
                .unwrap()
                .windows(6)
                .any(|part| part == b"secret")
        );
        assert_eq!(unseal(&key, "clave", &sealed).unwrap(), b"secret");
        assert_eq!(unseal(&key, "age.txt", &sealed), None);
        let other = derive("a long passwore", b"a salt of the test").unwrap();
        assert_eq!(unseal(&other, "clave", &sealed), None);
        assert_ne!(seal(&key, "clave", b"secret").unwrap(), sealed);
        assert_eq!(unseal(&key, "clave", "00"), None);
    }
}
