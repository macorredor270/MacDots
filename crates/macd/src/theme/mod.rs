use std::{path::Path, process::Command};

use macdots_proto::{message::Event, paths};

use crate::{files, hyprland, wallpapers};

mod palette;

use palette::Palette;

pub fn event() -> Event {
    match current() {
        Ok((wallpaper, palette)) => answer(wallpaper.as_deref(), &palette),
        Err(message) => Event::Error { message },
    }
}

/// Takes the colours of a new wallpaper to the windows and the terminal.
pub fn change(image: &Path) -> Result<Event, String> {
    let palette = palette::extract(image)?;
    border(&palette)?;
    kitty(&palette)?;
    Ok(answer(Some(image), &palette))
}

pub fn apply_border() -> Result<(), String> {
    border(&current()?.1)
}

fn current() -> Result<(Option<std::path::PathBuf>, Palette), String> {
    match wallpapers::current() {
        Some(image) => palette::extract(&image).map(|palette| (Some(image), palette)),
        None => Ok((None, Palette::default())),
    }
}

fn answer(wallpaper: Option<&Path>, palette: &Palette) -> Event {
    Event::Palette {
        wallpaper: wallpaper.map(|path| path.display().to_string()),
        screens: wallpapers::screens(),
        accent: palette::hex(palette.accent),
        accent_text: palette.accent_text.into(),
        surface: palette::hex(palette.surface),
        monochrome: palette.monochrome,
    }
}

fn border(palette: &Palette) -> Result<(), String> {
    if !hyprland::is_running() {
        return Ok(());
    }
    let colour = if palette.monochrome {
        "#ededed".into()
    } else {
        palette::hex(palette.accent)
    };
    let colour = &colour[1..];
    hyprland::eval(&format!(
        "hl.config({{ general = {{ col = {{ active_border = \"rgb({colour})\" }} }} }})"
    ))
}

fn kitty(palette: &Palette) -> Result<(), String> {
    let accent = palette::hex(palette.accent);
    let surface = palette::hex(palette.surface);
    let text = palette.accent_text;
    let file = paths::cache_dir()
        .ok_or("HOME is not set")?
        .join("kitty_theme.conf");
    files::write(
        &file,
        &format!(
            "# Written by MacDots from the wallpaper.\n\
             background {surface}\ncursor {accent}\ncursor_text_color {text}\n\
             selection_background {accent}\nselection_foreground {text}\n\
             active_tab_background {accent}\nactive_tab_foreground {text}\n\
             url_color {accent}\ncolor4 {accent}\ncolor12 {accent}\n"
        ),
    )?;
    // Open terminals read it again. Fails when there are none, and that is fine.
    Command::new("pkill")
        .args(["-USR1", "-x", "kitty"])
        .status()
        .map(drop)
        .map_err(|error| format!("pkill: {error}"))
}
