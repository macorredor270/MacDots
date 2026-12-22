//! The XDG autostart entries of the user: `macd` edits them and `mac shell start` opens them.

use std::{fs, path::PathBuf};

use crate::paths;

#[derive(Debug, Default, PartialEq)]
pub struct Entry {
    pub name: String,
    pub command: String,
    pub icon: String,
    pub enabled: bool,
}

/// `~/.config/autostart`.
pub fn dir() -> Option<PathBuf> {
    paths::config_home().map(|config| config.join("autostart"))
}

/// The entries of that folder, by file name.
pub fn entries() -> Vec<(PathBuf, Entry)> {
    let mut found: Vec<(PathBuf, Entry)> = dir()
        .and_then(|dir| fs::read_dir(dir).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|file| file.path())
        .filter(|path| path.extension().is_some_and(|end| end == "desktop"))
        .filter_map(|path| {
            let entry = parse(&fs::read_to_string(&path).ok()?)?;
            Some((path, entry))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Only the `[Desktop Entry]` group counts: the actions below have their own names.
pub fn parse(text: &str) -> Option<Entry> {
    let mut entry = Entry {
        enabled: true,
        ..Entry::default()
    };
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[Desktop Entry]";
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| inside) else {
            continue;
        };
        let value = value.trim();
        let listed = || value.split(';').any(|desktop| desktop == "Hyprland");
        match key.trim() {
            "Name" => entry.name = value.into(),
            "Exec" => entry.command = value.into(),
            "Icon" => entry.icon = value.into(),
            "Hidden" if value == "true" => entry.enabled = false,
            "X-GNOME-Autostart-enabled" if value == "false" => entry.enabled = false,
            "OnlyShowIn" if !listed() => entry.enabled = false,
            "NotShowIn" if listed() => entry.enabled = false,
            _ => {}
        }
    }
    (!entry.name.is_empty()).then_some(entry)
}

/// The same entry turned on or off; nothing else of the file changes.
pub fn switched(text: &str, on: bool) -> String {
    let mut lines = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with('[') {
            inside = line.trim() == "[Desktop Entry]";
            lines.push(line);
            if inside && !on {
                lines.push("Hidden=true");
            }
            continue;
        }
        let key = line.split_once('=').map(|(key, _)| key.trim());
        let switch = matches!(key, Some("Hidden" | "X-GNOME-Autostart-enabled"));
        // Turning it on also means it is wanted on this desktop.
        let elsewhere = on && matches!(key, Some("OnlyShowIn" | "NotShowIn"));
        if !(inside && (switch || elsewhere)) {
            lines.push(line);
        }
    }
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::{parse, switched};

    const APP: &str = "[Desktop Entry]\nName=Chat\nExec=chat --hidden\nOnlyShowIn=GNOME;\n\n[Desktop Action new]\nName=New\nHidden=true\n";

    #[test]
    fn switches_only_the_entry_group() {
        assert!(!parse(APP).unwrap().enabled);
        let on = switched(APP, true);
        let entry = parse(&on).unwrap();
        assert!(entry.enabled);
        assert_eq!(
            (entry.name.as_str(), entry.command.as_str()),
            ("Chat", "chat --hidden")
        );
        assert!(on.contains("[Desktop Action new]\nName=New\nHidden=true\n"));
        let off = switched(&on, false);
        assert!(!parse(&off).unwrap().enabled);
        assert_eq!(switched(&off, true), on);
        assert!(parse("Name=x").is_none());
    }
}
