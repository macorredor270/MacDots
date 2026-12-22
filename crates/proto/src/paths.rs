use std::{env, path::PathBuf};

/// `$XDG_CONFIG_HOME/macdots`, or `~/.config/macdots`.
pub fn config_dir() -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".config")))?;
    Some(base.join("macdots"))
}
