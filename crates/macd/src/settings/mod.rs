use std::{
    env,
    fs::{self, File},
    io,
    path::Path,
    sync::{Mutex, PoisonError},
    time::UNIX_EPOCH,
};

use macdots_proto::{message::Event, paths, settings::Settings};
use serde_json::{Map, Value};

use crate::{chat, desktop::idle, files, theme};

mod face;
mod hyprland;
pub mod keyboard;

const LANGUAGES: [&str; 12] = [
    "es", "en", "pt", "fr", "de", "it", "ru", "pl", "tr", "zh", "ja", "ko",
];

/// The shell asks again when an application has saved something: the chat, which only runs with
/// the bar, shows some of it.
pub fn event() -> Event {
    static SEEN: Mutex<Option<(Settings, Option<String>)>> = Mutex::new(None);
    let settings = load();
    if let Ok(settings) = &settings {
        let face = face_address();
        let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((before, old_face)) = seen.replace((settings.clone(), face.clone())) {
            tell_chat(&before, settings);
            if old_face != face {
                chat::face_changed();
            }
        }
    }
    answer(settings)
}

/// Held from reading the file to writing it: the bar and an application may save at once.
fn exclusive() -> Result<File, String> {
    let dir = paths::config_dir().ok_or("HOME is not set")?;
    let lock = || {
        fs::create_dir_all(&dir)?;
        let folder = File::open(&dir)?;
        folder.lock()?;
        Ok(folder)
    };
    lock().map_err(|error: io::Error| format!("{}: {error}", dir.display()))
}

fn answer(result: Result<Settings, String>) -> Event {
    match result {
        Ok(settings) => Event::Settings {
            settings: Box::new(settings),
            language: language(),
            face: face_address(),
        },
        Err(message) => Event::Error { message },
    }
}

/// The same picture that SDDM and GNOME use.
fn face_address() -> Option<String> {
    let path = paths::home()?.join(".face");
    let changed = fs::metadata(&path).ok()?.modified().ok()?;
    let version = changed.duration_since(UNIX_EPOCH).ok()?.as_millis();
    Some(format!("file://{}?{version}", path.display()))
}

/// A session has just started: Hyprland only knows what its own configuration says.
pub fn start() -> Result<(), String> {
    let settings = load()?;
    hyprland::apply(None, &settings)?;
    theme::terminal(None, &settings)
}

pub fn set(patch: &Map<String, Value>) -> Event {
    let change = || {
        let _lock = exclusive()?;
        let current = load()?;
        save(&current, merge(&current, patch)?)
    };
    answer(change())
}

pub fn set_face(path: &str, x: f64, y: f64, side: f64) -> Event {
    let saved = face::set(Path::new(path), x, y, side);
    if saved.is_ok() {
        chat::face_changed();
    }
    answer(saved.and_then(|()| load()))
}

pub fn reset(keys: &[String]) -> Event {
    let restore = || {
        let _lock = exclusive()?;
        let current = load()?;
        let defaults = to_map(&Settings::default())?;
        let patch = keys
            .iter()
            .filter_map(|key| Some((key.clone(), defaults.get(key)?.clone())))
            .collect();
        save(&current, merge(&current, &patch)?)
    };
    answer(restore())
}

pub fn set_language(id: &str) -> Event {
    let save = || {
        let id = known(id).ok_or_else(|| format!("unknown language: {id}"))?;
        let dir = paths::config_dir().ok_or("HOME is not set")?;
        files::write(&dir.join("language"), &format!("{id}\n"))?;
        load()
    };
    answer(save())
}

fn merge(current: &Settings, patch: &Map<String, Value>) -> Result<Settings, String> {
    let mut merged = to_map(current)?;
    for (key, value) in patch {
        let old = merged
            .get_mut(key)
            .ok_or_else(|| format!("unknown setting: {key}"))?;
        if std::mem::discriminant(old) != std::mem::discriminant(value) {
            return Err(format!("wrong value for {key}"));
        }
        *old = value.clone();
    }
    Settings::from_untrusted(&merged).map_err(|error| error.to_string())
}

fn to_map(settings: &Settings) -> Result<Map<String, Value>, String> {
    let value = serde_json::to_value(settings).map_err(|error| error.to_string())?;
    serde_json::from_value(value).map_err(|error| error.to_string())
}

/// Saves first: if the desktop rejects a value, the next session still has it.
fn save(current: &Settings, mut next: Settings) -> Result<Settings, String> {
    if next.kb_layout != current.kb_layout {
        next.kb_layout = keyboard::with_latin(&next.kb_layout)?;
    }
    let text = serde_json::to_string_pretty(&next).map_err(|error| error.to_string())?;
    let dir = paths::config_dir().ok_or("HOME is not set")?;
    files::write(&dir.join("settings.json"), &(text + "\n"))?;
    hyprland::apply(Some(current), &next)?;
    theme::terminal(Some(current), &next)?;
    if (next.idle_off_min, next.idle_lock_min) != (current.idle_off_min, current.idle_lock_min) {
        idle::apply(&next)?;
    }
    tell_chat(current, &next);
    Ok(next)
}

fn tell_chat(before: &Settings, now: &Settings) {
    if (now.community, &now.nick, &now.frase) != (before.community, &before.nick, &before.frase) {
        chat::settings_changed();
    }
}

/// Reads the 2.0 file or, until there is one, the 1.x file.
pub fn load() -> Result<Settings, String> {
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
    let chosen = paths::config_dir().and_then(|dir| fs::read_to_string(dir.join("language")).ok());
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

#[cfg(test)]
mod tests {
    use macdots_proto::settings::Settings;
    use serde_json::json;

    use super::merge;

    #[test]
    fn a_patch_changes_only_its_keys_and_rejects_mistakes() {
        let current = Settings {
            gaps_in: 7.0,
            ..Settings::default()
        };
        let patch = |value: serde_json::Value| merge(&current, value.as_object().unwrap());
        let next = patch(json!({ "gapsOut": 99, "dnd": true })).unwrap();
        assert_eq!((next.gaps_in, next.gaps_out, next.dnd), (7.0, 28.0, true));
        assert!(patch(json!({ "gapsOut": "9" })).is_err());
        assert!(patch(json!({ "nope": 1 })).is_err());
    }
}
