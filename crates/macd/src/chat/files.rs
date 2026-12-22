//! Files that go and come.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{self, Command},
    sync::atomic::{AtomicU32, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use macdots_proto::{chat::Notice, paths};

use super::{
    http::{self, Body, notice},
    keys, recipients, state,
};

/// Cloudflare cuts at 100 MB.
pub const MAX_FILE: u64 = 90 * 1024 * 1024;
/// What the encryption adds.
const EXTRA: u64 = 1024 * 1024;
const PROGRAMS: [&str; 25] = [
    "sh", "bash", "zsh", "fish", "py", "pl", "rb", "js", "jar", "run", "bin", "appimage",
    "desktop", "exe", "msi", "bat", "cmd", "ps1", "vbs", "scr", "apk", "deb", "rpm", "so", "elf",
];

pub fn is_program(name: &str) -> bool {
    let extension = Path::new(name).extension().and_then(|text| text.to_str());
    extension.is_some_and(|text| PROGRAMS.contains(&text.to_lowercase().as_str()))
}

pub fn send(to: &str, path: &Path) -> Result<(), Option<Notice>> {
    let unreadable = || Some(notice("unreadable", &[]));
    let metadata = fs::metadata(path).map_err(|_| unreadable())?;
    if !metadata.is_file() {
        return Err(unreadable());
    }
    if metadata.len() > MAX_FILE {
        let most = (MAX_FILE / 1024 / 1024).to_string();
        return Err(Some(notice("large", &[&most])));
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if to.is_empty() {
        let route = format!("/archivos?nombre={}", http::encoded(&name));
        return super::post(&route, &Body::File(path, None)).map(drop);
    }
    let keys = recipients(to)?;
    let sealed = keys::seal(&name, &keys).ok_or_else(unreadable)?;
    let temporary = temporary("envio").ok_or_else(unreadable)?;
    let sent = match keys::seal_file(path, &temporary, &keys) {
        Some(()) => {
            let body = Body::File(&temporary, Some(&base64(sealed.as_bytes())));
            super::post(&format!("/archivos?para={to}"), &body).map(drop)
        }
        None => Err(unreadable()),
    };
    // If it was not created, there is nothing to remove.
    let _ = fs::remove_file(&temporary);
    sent
}

/// The files, or the picture, that are in the clipboard. `false`: neither.
pub fn paste(to: &str) -> Result<bool, Option<Notice>> {
    let read = |arguments: &[&str]| {
        let output = Command::new("wl-paste").args(arguments).output().ok()?;
        output.status.success().then_some(output.stdout)
    };
    let types = read(&["--list-types"]).unwrap_or_default();
    let types = String::from_utf8_lossy(&types);
    let has = |kind: &str| types.lines().any(|line| line == kind);
    if has("text/uri-list") {
        let list = read(&["--no-newline", "--type", "text/uri-list"]).unwrap_or_default();
        let paths: Vec<_> = String::from_utf8_lossy(&list)
            .lines()
            .filter_map(local)
            .collect();
        for path in &paths {
            send(to, path)?;
        }
        return Ok(!paths.is_empty());
    }
    let Some(kind) = ["png", "jpeg", "webp", "gif"]
        .into_iter()
        .find(|kind| has(&format!("image/{kind}")))
    else {
        return Ok(false);
    };
    let picture = read(&["--type", &format!("image/{kind}")]).ok_or(None)?;
    let name = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    let dir = temporary("pegado").ok_or(None)?;
    let path = dir.join(format!("imagen-{name}.{kind}"));
    let sent = fs::create_dir(&dir)
        .and_then(|()| fs::write(&path, picture))
        .map_err(|error| {
            eprintln!("macd: chat: {}: {error}", path.display());
            None
        })
        .and_then(|()| send(to, &path));
    if let Err(error) = fs::remove_dir_all(&dir) {
        eprintln!("macd: chat: {}: {error}", dir.display());
    }
    sent.map(|()| true)
}

/// `file:///a%20b` as a path.
fn local(address: &str) -> Option<PathBuf> {
    let text = address.trim().strip_prefix("file://")?;
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        bytes.push(if byte == b'%' {
            let digits = [rest.next()?, rest.next()?];
            u8::from_str_radix(std::str::from_utf8(&digits).ok()?, 16).ok()?
        } else {
            byte
        });
    }
    Some(PathBuf::from(String::from_utf8(bytes).ok()?)).filter(|path| path.is_absolute())
}

/// Leaves it in the downloads; the second time it is already there.
pub fn download(number: u64) -> Result<PathBuf, Option<Notice>> {
    let (file, direct, saved) = {
        let state = state::lock();
        let message = state.find(number).ok_or(None)?;
        let file = message.file.clone().ok_or(None)?;
        let saved = state.saved.get(&file.id).cloned();
        (file, !message.to.is_empty(), saved)
    };
    if let Some(path) = saved.filter(|path| path.exists()) {
        return Ok(path);
    }
    let failed = |error: std::io::Error| {
        eprintln!("macd: chat: {}: {error}", file.name);
        Some(notice("save", &[]))
    };
    let target = destination(&file.name).map_err(failed)?;
    let temporary = target.with_file_name(format!(".{}.parcial", file.id));
    let route = format!("/archivos/{}", file.id);
    let done = http::download(&route, &temporary, MAX_FILE + EXTRA)
        .map_err(|refusal| super::refused(&refusal))
        .and_then(|()| {
            if direct {
                keys::open_file(&temporary, &target).ok_or_else(|| Some(notice("sealed", &[])))
            } else {
                fs::rename(&temporary, &target).map_err(failed)
            }
        });
    // When it goes well it is no longer there.
    let _ = fs::remove_file(&temporary);
    done?;
    state::lock().saved.insert(file.id, target.clone());
    Ok(target)
}

/// Never out of the folder of the downloads, never on top of another file.
fn destination(name: &str) -> std::io::Result<PathBuf> {
    let output = Command::new("xdg-user-dir").arg("DOWNLOAD").output();
    let downloads = output
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| PathBuf::from(text.trim()))
        .filter(|dir| dir.is_absolute())
        .or_else(|| Some(paths::home()?.join("Downloads")))
        .ok_or(std::io::ErrorKind::NotFound)?;
    let dir = downloads.join("MacDots");
    fs::create_dir_all(&dir)?;
    let name = safe(name);
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, format!(".{extension}")),
        _ => (name.as_str(), String::new()),
    };
    let mut path = dir.join(&name);
    let mut copy = 1;
    while path.symlink_metadata().is_ok() {
        path = dir.join(format!("{stem} ({copy}){extension}"));
        copy += 1;
    }
    Ok(path)
}

fn safe(name: &str) -> String {
    let name: String = name
        .chars()
        .filter(|c| !matches!(c, '/' | '\\') && !c.is_control())
        .collect();
    let name = name.trim_start_matches(|c: char| c == '.' || c.is_whitespace());
    if name.is_empty() { "archivo" } else { name }.into()
}

pub fn temporary(kind: &str) -> Option<PathBuf> {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let count = COUNT.fetch_add(1, Ordering::Relaxed);
    Some(
        keys::cache()
            .ok()?
            .join(format!("{kind}-{}-{count}", process::id())),
    )
}

fn base64(bytes: &[u8]) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_stays_in_its_folder() {
        assert_eq!(safe("../../.bashrc"), "bashrc");
        assert_eq!(safe("..\\a\nb.png"), "ab.png");
        assert_eq!(safe(" . "), "archivo");
        assert!(is_program("a.SH") && is_program("b.tar.run") && !is_program("sh.png"));
    }

    #[test]
    fn reads_addresses_of_files() {
        assert_eq!(local("file:///a%20b/%C3%B1\r"), Some("/a b/ñ".into()));
        assert_eq!(local("https://a.b/c"), None);
        assert_eq!(local("file:///a%2"), None);
    }

    #[test]
    fn writes_base64() {
        let texts = ["", "f", "fo", "foo", "foob"].map(|text| base64(text.as_bytes()));
        assert_eq!(texts, ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
    }
}
