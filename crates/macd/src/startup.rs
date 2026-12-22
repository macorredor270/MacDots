//! What opens when the session starts.

use std::{fs, path::PathBuf};

use macdots_proto::{
    autostart,
    message::{Event, StartupEntry},
    paths,
};

pub fn event() -> Event {
    let entries = autostart::entries()
        .into_iter()
        .filter_map(|(path, entry)| {
            Some(StartupEntry {
                id: path.file_name()?.to_str()?.into(),
                name: entry.name,
                command: entry.command,
                icon: entry.icon,
                enabled: entry.enabled,
            })
        })
        .collect();
    let session = paths::config_home()
        .into_iter()
        .flat_map(|config| {
            ["hypr/macdots/autostart.lua", "hypr/personal.lua"].map(|file| config.join(file))
        })
        .filter_map(|file| fs::read_to_string(file).ok())
        .flat_map(|text| commands(&text))
        .collect();
    Event::Startup { entries, session }
}

pub fn set(id: &str, enabled: bool) -> Event {
    match switch(id, enabled) {
        Ok(()) => event(),
        Err(message) => Event::Error {
            message: format!("startup: {message}"),
        },
    }
}

fn switch(id: &str, enabled: bool) -> Result<(), String> {
    // A bare file name: it must not leave the folders of the applications.
    if !id.ends_with(".desktop") || id.contains('/') {
        return Err(format!("not an application: {id}"));
    }
    let dir = autostart::dir().ok_or("HOME is not set")?;
    let own = dir.join(id);
    let source = if own.is_file() {
        own.clone()
    } else {
        installed(id).ok_or_else(|| format!("not installed: {id}"))?
    };
    let text = fs::read_to_string(&source).map_err(|error| format!("{id}: {error}"))?;
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    fs::write(&own, autostart::switched(&text, enabled)).map_err(|error| format!("{id}: {error}"))
}

fn installed(id: &str) -> Option<PathBuf> {
    let home = paths::home().map(|home| home.join(".local/share"));
    home.into_iter()
        .chain([
            "/var/lib/flatpak/exports/share".into(),
            "/usr/local/share".into(),
            "/usr/share".into(),
        ])
        .map(|share: PathBuf| share.join("applications").join(id))
        .find(|path| path.is_file())
}

/// The strings given to `exec_cmd`, as written in the configuration.
fn commands(lua: &str) -> Vec<String> {
    lua.lines()
        .map(str::trim)
        .filter(|line| !line.starts_with("--"))
        .filter_map(|line| line.split_once("exec_cmd(")?.1.rsplit_once(')'))
        .filter_map(|(argument, _)| {
            let quoted = |open, close| argument.strip_prefix(open)?.strip_suffix(close);
            quoted("\"", "\"")
                .or_else(|| quoted("'", "'"))
                .or_else(|| quoted("[[", "]]"))
        })
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_commands_of_the_session() {
        let lua = "hl.exec_cmd(\"mac shell start\")\n-- hl.exec_cmd(\"old\")\n  hl.exec_cmd([[sh -c 'x']])\nhl.exec_cmd(name)\n";
        assert_eq!(super::commands(lua), ["mac shell start", "sh -c 'x'"]);
        assert!(super::switch("../x.desktop", true).is_err());
    }
}
