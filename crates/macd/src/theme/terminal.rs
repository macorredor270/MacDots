//! What the terminal takes from the wallpaper and from Settings: kitty's accent, opacity and
//! letter, and whether `.zshrc` prints the summary of the computer.

use std::{fs, io::ErrorKind, process::Command};

use macdots_proto::{paths, settings::Settings};

use super::palette::{self, Palette};
use crate::files;

pub fn kitty(palette: &Palette, settings: &Settings) -> Result<(), String> {
    let file = paths::cache_dir()
        .ok_or("HOME is not set")?
        .join("kitty_theme.conf");
    files::write(&file, &kitty_theme(palette, settings))?;
    // Open terminals read it again. It fails when there are none, and that is fine.
    match Command::new("pkill")
        .args(["-USR1", "-x", "kitty"])
        .status()
    {
        Err(error) if error.kind() == ErrorKind::NotFound => eprintln!("macd: pkill: {error}"),
        Err(error) => return Err(format!("pkill: {error}")),
        Ok(_) => {}
    }
    Ok(())
}

/// `kitty.conf` includes this at its end, so it wins over the defaults written there.
fn kitty_theme(palette: &Palette, settings: &Settings) -> String {
    let mut text = format!(
        "# Written by MacDots from the wallpaper and Settings.\n\
         background_opacity {:.2}\nfont_size {}\n",
        settings.terminal_opacity, settings.terminal_font_size
    );
    if settings.terminal_colors {
        let accent = palette::hex(palette.accent);
        text += &format!("url_color {accent}\ncolor4 {accent}\ncolor12 {accent}\n");
    }
    text
}

/// `.zshrc` prints the summary unless this file is there.
pub fn greeting(settings: &Settings) -> Result<(), String> {
    let quiet = paths::config_home()
        .ok_or("HOME is not set")?
        .join("macdots/no-greeting");
    if !settings.terminal_greeting {
        return files::write(&quiet, "");
    }
    match fs::remove_file(&quiet) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(format!("{}: {error}", quiet.display()))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_colours_keep_only_size_and_opacity() {
        let mut settings = Settings::default();
        let palette = Palette::default();
        assert!(kitty_theme(&palette, &settings).contains("color4 #5aa9e6"));
        settings.terminal_colors = false;
        let neutral = kitty_theme(&palette, &settings);
        assert!(neutral.contains("background_opacity 0.97\nfont_size 11.5\n"));
        assert!(!neutral.contains("color4"));
    }
}
