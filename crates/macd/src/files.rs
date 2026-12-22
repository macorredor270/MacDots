use std::{
    fs::{self, DirBuilder, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
    process,
};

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
        DirBuilder::new().recursive(true).mode(folder).create(dir)?;
        let temporary = path.with_extension(format!("tmp{}", process::id()));
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(mode)
            .open(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    };
    attempt().map_err(|error| format!("{}: {error}", path.display()))
}
