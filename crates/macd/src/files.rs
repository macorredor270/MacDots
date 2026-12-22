use std::{fs, io, path::Path, process};

/// Replaces the file in one step: a power cut leaves the old one or the new one, never half.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    let attempt = || -> io::Result<()> {
        let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        fs::create_dir_all(dir)?;
        let temporary = path.with_extension(format!("tmp{}", process::id()));
        fs::write(&temporary, text)?;
        fs::File::open(&temporary)?.sync_all()?;
        fs::rename(&temporary, path)
    };
    attempt().map_err(|error| format!("{}: {error}", path.display()))
}
