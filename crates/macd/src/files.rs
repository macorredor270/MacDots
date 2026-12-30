use std::{
    ffi::OsString,
    fs::{self, DirBuilder, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
    process,
    sync::atomic::{AtomicU64, Ordering},
};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Replaces the file in one step: a power cut leaves the old one or the new one, never half.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    replace(path, text, 0o777, 0o666)
}

/// Only for the user: keys and conversations.
pub fn write_private(path: &Path, text: &str) -> Result<(), String> {
    replace(path, text, 0o700, 0o600)
}

fn replace(path: &Path, text: &str, folder: u32, mode: u32) -> Result<(), String> {
    let attempt = || -> io::Result<()> {
        let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
        DirBuilder::new().recursive(true).mode(folder).create(dir)?;
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let mut temp_name = OsString::from(".");
        temp_name.push(name);
        temp_name.push(format!(".tmp.{}.{seq}", process::id()));
        let temporary = dir.join(temp_name);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode)
            .open(&temporary)?;
        let write_result = file
            .write_all(text.as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
        if let Err(error) = fs::rename(&temporary, path) {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
        Ok(())
    };
    attempt().map_err(|error| format!("{}: {error}", path.display()))
}

/// RFC 4648, with padding.
pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let byte = |index: usize| u32::from(group.get(index).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for index in 0..4 {
            text.push(if index > group.len() {
                '='
            } else {
                char::from(LETTERS[(bits >> (18 - index * 6) & 63) as usize])
            });
        }
    }
    text
}
