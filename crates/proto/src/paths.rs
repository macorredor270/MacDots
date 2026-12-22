use std::{env, path::PathBuf};

pub fn home() -> Option<PathBuf> {
    env::var_os("HOME").map(PathBuf::from)
}

/// `$XDG_CONFIG_HOME/macdots`, or `~/.config/macdots`.
pub fn config_dir() -> Option<PathBuf> {
    Some(config_home()?.join("macdots"))
}

/// Where the other programs keep theirs.
pub fn config_home() -> Option<PathBuf> {
    xdg("XDG_CONFIG_HOME", ".config")
}

/// Shared with 1.x and its `fondo` command, so both see the same wallpaper.
pub fn wallpaper_state_dir() -> Option<PathBuf> {
    Some(xdg("XDG_STATE_HOME", ".local/state")?.join("fondos"))
}

pub fn cache_dir() -> Option<PathBuf> {
    xdg("XDG_CACHE_HOME", ".cache")
}

fn xdg(variable: &str, fallback: &str) -> Option<PathBuf> {
    env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| Some(home()?.join(fallback)))
}
