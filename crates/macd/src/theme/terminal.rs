//! What the terminal takes from the wallpaper and from Settings: kitty's colours, and the summary
//! that `.zshrc` prints when a terminal opens.

use std::{
    fmt::Write as _, fs, io::ErrorKind, os::unix::ffi::OsStrExt, path::Path, process::Command,
};

use macdots_proto::{paths, settings::Settings};
use serde_json::{Value, json};

use super::palette::{self, Palette, Rgb};
use crate::files;

/// Frames of the colour wave over the logo, and how long each one stays.
const FRAMES: usize = 60;
const FRAME_MS: u32 = 40;
/// The image id that `.zshrc` places (`_ff_id`).
const IMAGE: u32 = 7777;
// shortcut: soft above ~14 pt on a HiDPI screen; follow the font size if it shows.
const SIDE: usize = 240;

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
        let surface = palette::hex(palette.surface);
        let over = palette.accent_text;
        text += &format!(
            "background {surface}\ncursor {accent}\ncursor_text_color {over}\n\
             selection_background {accent}\nselection_foreground {over}\n\
             active_tab_background {accent}\nactive_tab_foreground {over}\n\
             url_color {accent}\ncolor4 {accent}\ncolor12 {accent}\n"
        );
    }
    text
}

/// The tinted copy of the fastfetch configuration and the frames of the logo. Without colours,
/// `.zshrc` uses the configuration and the logo as they are.
pub fn greeting(palette: &Palette, settings: &Settings) -> Result<(), String> {
    let config = paths::config_home().ok_or("HOME is not set")?;
    let quiet = config.join("macdots/no-greeting");
    if settings.terminal_greeting {
        match fs::remove_file(&quiet) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                return Err(format!("{}: {error}", quiet.display()));
            }
            _ => {}
        }
    } else {
        files::write(&quiet, "")?;
    }

    let dir = paths::cache_dir()
        .ok_or("HOME is not set")?
        .join("macdots/terminal");
    // Nothing of the previous wallpaper stays behind.
    match fs::remove_dir_all(&dir) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            return Err(format!("{}: {error}", dir.display()));
        }
        _ => {}
    }
    if !(settings.terminal_greeting && settings.terminal_colors) {
        return Ok(());
    }

    let ramp = palette.ramp();
    let source = config.join("fastfetch/config.jsonc");
    match fs::read_to_string(&source) {
        // A configuration that someone wrote by hand may not be plain JSON: it keeps its colours.
        Ok(text) => match tint(&text, ramp) {
            Ok(tinted) => files::write(&dir.join("fastfetch.jsonc"), &tinted)?,
            Err(error) => eprintln!("macd: {}: {error}", source.display()),
        },
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{}: {error}", source.display())),
    }

    let logo = config.join("fastfetch/logo.png");
    if settings.terminal_animation && logo.is_file() {
        frames(&logo, &dir, ramp)?;
    }
    Ok(())
}

/// Each label one step further along the colours.
fn tint(config: &str, [light, base, side]: [Rgb; 3]) -> Result<String, String> {
    let mut root: Value = serde_json::from_str(config).map_err(|error| error.to_string())?;
    let modules = root
        .get_mut("modules")
        .and_then(Value::as_array_mut)
        .ok_or("no modules")?;
    let labelled = modules.iter().filter(|m| m.get("key").is_some()).count();
    let last = labelled.saturating_sub(1).max(1) as f64;
    let mut index = 0.0;
    for module in modules.iter_mut().filter_map(Value::as_object_mut) {
        if module.contains_key("key") {
            let step = 2.0 * index / last;
            let colour = if step <= 1.0 {
                palette::mix(light, base, step)
            } else {
                palette::mix(base, side, step - 1.0)
            };
            module.insert("keyColor".into(), palette::hex(colour).into());
            index += 1.0;
        }
        match module.get("type").and_then(Value::as_str) {
            Some("title") => {
                let colours = json!({
                    "user": palette::hex(light),
                    "at": "#666666",
                    "host": palette::hex(side),
                });
                module.insert("color".into(), colours);
            }
            Some("separator") => {
                let dim = palette::mix(base, [0.0; 3], 0.35);
                module.insert("outputColor".into(), palette::hex(dim).into());
            }
            _ => {}
        }
    }
    serde_json::to_string_pretty(&root).map_err(|error| error.to_string())
}

/// The logo filled with a gradient that moves down, and the kitty commands that play it.
fn frames(logo: &Path, dir: &Path, [light, base, side]: [Rgb; 3]) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let frame = |index: usize| dir.join(format!("{index:02}.png"));
    let band = SIDE / 3;
    let square = format!("{SIDE}x{SIDE}");

    let mut magick = Command::new("magick");
    // Light → accent → neighbour → light, twice, so any window of the strip wraps around.
    magick.arg("(");
    for (from, to) in [(light, base), (base, side), (side, light)] {
        let gradient = format!("gradient:{}-{}", palette::hex(from), palette::hex(to));
        magick.args(["(", "-size", &format!("{SIDE}x{band}"), &gradient, ")"]);
    }
    magick.args(["-append", ")", "(", "+clone", ")", "-append"]);
    magick.args(["-write", "mpr:strip", "+delete", "("]);
    magick.arg(logo);
    magick.args([
        "-resize",
        &square,
        "-background",
        "none",
        "-gravity",
        "center",
    ]);
    magick.args(["-extent", &square, "+gravity", "-alpha", "extract"]);
    magick.args(["-write", "mpr:shape", "+delete", ")"]);
    for index in 0..FRAMES {
        let crop = format!("{square}+0+{}", index * SIDE / FRAMES);
        magick.args(["(", "mpr:strip", "-crop", &crop, "+repage", "mpr:shape"]);
        magick.args([
            "-alpha",
            "off",
            "-compose",
            "CopyOpacity",
            "-composite",
            "-write",
        ]);
        let mut target = std::ffi::OsString::from("PNG32:");
        target.push(frame(index));
        magick.arg(target).arg(")");
    }
    let output = magick
        .arg("null:")
        .output()
        .map_err(|error| format!("magick: {error}"))?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(format!("magick: {}", reason.trim()));
    }

    let mut play = String::new();
    for index in 1..FRAMES {
        let path = files::base64(frame(index).as_os_str().as_bytes());
        let _ = write!(
            play,
            "\x1b_Ga=f,t=f,f=100,i={IMAGE},z={FRAME_MS},q=2;{path}\x1b\\"
        );
    }
    // The time of the first frame, then loop for ever.
    let _ = write!(
        play,
        "\x1b_Ga=a,i={IMAGE},r=1,z={FRAME_MS},q=2\x1b\\\x1b_Ga=a,i={IMAGE},s=3,v=1,q=2\x1b\\"
    );
    // Written last: `.zshrc` takes it as the sign that the frames are there.
    files::write(&dir.join("loop.esc"), &play)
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
        assert!(neutral.contains("background_opacity 0.80\nfont_size 11.5\n"));
        assert!(!neutral.contains("color4"));
    }

    #[test]
    fn tints_each_label_along_the_colours() {
        let ramp = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let config = r#"{"modules":[{"type":"title"},{"type":"os","key":"OS"},"break",
            {"type":"cpu","key":"CPU"},{"type":"disk","key":"Disk"}]}"#;
        let tinted: Value = serde_json::from_str(&tint(config, ramp).unwrap()).unwrap();
        let colours: Vec<_> = tinted["modules"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|module| module.get("keyColor"))
            .collect();
        assert_eq!(colours, ["#ff0000", "#00ff00", "#0000ff"]);
        assert_eq!(tinted["modules"][0]["color"]["host"], "#0000ff");
        assert!(tint("{ // by hand\n}", ramp).is_err());
    }
}
