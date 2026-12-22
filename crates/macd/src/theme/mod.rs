use std::{fs, io::ErrorKind, path::Path};

use macdots_proto::{message::Event, paths, settings::Settings};

use crate::{files, hyprland, settings, wallpapers};

mod palette;
mod terminal;

use palette::Palette;

const HEADER: &str = "/* Written by MacDots from the wallpaper. */\n";

pub fn event() -> Event {
    match current() {
        Ok((wallpaper, palette)) => answer(wallpaper.as_deref(), &palette),
        Err(message) => Event::Error { message },
    }
}

/// Takes the colours of a new wallpaper to the windows and the programs.
pub fn change(image: &Path) -> Result<Event, String> {
    let palette = palette::extract(image)?;
    border(&palette)?;
    terminal::kitty(&palette, &settings::load()?)?;
    let config = paths::config_home().ok_or("HOME is not set")?;
    files::write(&config.join("rofi/macdots-colors.rasi"), &rofi(&palette))?;
    for (version, css) in [("gtk-3.0", gtk(&palette)), ("gtk-4.0", gtk4(&palette))] {
        write_unless_foreign(&config.join(version).join("gtk.css"), &css)?;
    }
    Ok(answer(Some(image), &palette))
}

/// The terminal after Settings change; without the previous ones, all of it.
pub fn terminal(previous: Option<&Settings>, next: &Settings) -> Result<(), String> {
    let kitty = |s: &Settings| (s.terminal_colors, s.terminal_opacity, s.terminal_font_size);
    let greeting = |s: &Settings| (s.terminal_colors, s.terminal_greeting, s.terminal_animation);
    let kitty_changed = previous.is_none_or(|old| kitty(old) != kitty(next));
    let greeting_changed = previous.is_none_or(|old| greeting(old) != greeting(next));
    if !(kitty_changed || greeting_changed) {
        return Ok(());
    }
    let palette = current()?.1;
    if kitty_changed {
        terminal::kitty(&palette, next)?;
    }
    if greeting_changed {
        terminal::greeting(&palette, next)?;
    }
    Ok(())
}

/// The summary of a new terminal, after a change of wallpaper.
pub fn greeting() -> Result<(), String> {
    terminal::greeting(&current()?.1, &settings::load()?)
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
    let (colour, _) = action(palette);
    let colour = &colour[1..];
    hyprland::eval(&format!(
        "hl.config({{ general = {{ col = {{ active_border = \"rgb({colour})\" }} }} }})"
    ))
}

/// Buttons and focus, and the text over them. The same as in the shell.
fn action(palette: &Palette) -> (String, &'static str) {
    if palette.monochrome {
        ("#ededed".into(), "#0a0a0a")
    } else {
        (palette::hex(palette.accent), palette.accent_text)
    }
}

fn rofi(palette: &Palette) -> String {
    let (accent, _) = action(palette);
    let surface = palette::hex(palette.surface);
    // f0: the 94 % of the windows of the shell.
    format!(
        "{HEADER}* {{\n    surface: {surface}f0;\n    accent: {accent};\n}}\n\
         element-text {{\n    highlight: bold {accent};\n}}\n"
    )
}

/// The names that adw-gtk3 and libadwaita share. The rest derive from these.
fn gtk(palette: &Palette) -> String {
    // adw-gtk3 writes this text in white, whatever the accent is.
    format!(
        "{HEADER}{}{}button.suggested-action:not(.flat):not(:disabled) {{ color: @accent_fg_color; }}\n",
        gtk_accent(palette),
        gtk_surfaces(palette)
    )
}

/// An application can ask for the light style, where the dark surfaces are unreadable.
fn gtk4(palette: &Palette) -> String {
    format!(
        "{HEADER}{}@media (prefers-color-scheme: dark) {{\n{}}}\n",
        gtk_accent(palette),
        gtk_surfaces(palette)
    )
}

fn gtk_accent(palette: &Palette) -> String {
    let (accent, text) = action(palette);
    format!("@define-color accent_bg_color {accent};\n@define-color accent_fg_color {text};\n")
}

fn gtk_surfaces(palette: &Palette) -> String {
    let surface = palette::hex(palette.surface);
    // How much white goes over the surface: the higher the layer, the lighter.
    [
        ("window", 0.0),
        ("view", 0.0),
        ("headerbar", 0.04),
        ("sidebar", 0.04),
        ("secondary_sidebar", 0.02),
        ("dialog", 0.07),
        ("popover", 0.07),
        ("thumbnail", 0.09),
    ]
    .map(|(name, white)| format!("@define-color {name}_bg_color mix({surface}, white, {white});\n"))
    .concat()
        + &format!(
            "@define-color sidebar_backdrop_color {surface};\n\
             @define-color secondary_sidebar_backdrop_color {surface};\n"
        )
}

/// The user may have a `gtk.css` of their own: that one stays.
fn write_unless_foreign(file: &Path, text: &str) -> Result<(), String> {
    match fs::read(file) {
        Ok(old) if !old.starts_with(HEADER.as_bytes()) => return Ok(()),
        Err(error) if error.kind() != ErrorKind::NotFound => {
            return Err(format!("{}: {error}", file.display()));
        }
        _ => {}
    }
    files::write(file, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_stylesheet_of_the_user() {
        let dir = std::env::temp_dir().join(format!("macd-gtk-{}", std::process::id()));
        let file = dir.join("gtk.css");
        let first = gtk(&Palette::default());
        write_unless_foreign(&file, &first).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), first);
        let second = gtk4(&Palette::default());
        write_unless_foreign(&file, &second).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), second);
        fs::write(&file, "window { color: red; }").unwrap();
        write_unless_foreign(&file, &first).unwrap();
        let kept = fs::read_to_string(&file).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(kept, "window { color: red; }");
    }
}
