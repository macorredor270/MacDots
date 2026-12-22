use std::{env, fs, io, path::Path};

use macdots_proto::{message::Event, paths, settings::Settings};
use serde_json::{Map, Value};

const LANGUAGES: [&str; 12] = [
    "es", "en", "pt", "fr", "de", "it", "ru", "pl", "tr", "zh", "ja", "ko",
];

pub fn event() -> Event {
    match load() {
        Ok(settings) => Event::Settings {
            settings: Box::new(settings),
            language: language(),
        },
        Err(message) => Event::Error { message },
    }
}

/// Reads the 2.0 file or, until there is one, the 1.x file.
fn load() -> Result<Settings, String> {
    let dir = paths::config_dir().ok_or("HOME is not set")?;
    let source = match read(&dir.join("settings.json"))? {
        Some(source) => source,
        None => read(&dir.with_file_name("typetest").join("settings.json"))?.unwrap_or_default(),
    };
    Settings::from_untrusted(&source).map_err(|error| error.to_string())
}

fn read(path: &Path) -> Result<Option<Map<String, Value>>, String> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|error| format!("{}: {error}", path.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

/// The language chosen in the settings; otherwise the one of the system.
fn language() -> String {
    let chosen = paths::config_dir().and_then(|dir| fs::read_to_string(dir.join("idioma")).ok());
    let system = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()));
    chosen
        .as_deref()
        .and_then(known)
        .or_else(|| system.as_deref().and_then(|locale| known(locale.get(..2)?)))
        .unwrap_or("en")
        .into()
}

fn known(language: &str) -> Option<&'static str> {
    LANGUAGES.into_iter().find(|id| *id == language.trim())
}
