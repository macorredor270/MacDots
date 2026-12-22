use std::{fs, process::Command};

use macdots_proto::message::{Event, Layout};

const RULES: &str = "/usr/share/X11/xkb/rules/evdev.lst";

pub fn event() -> Event {
    match fs::read_to_string(RULES) {
        Ok(rules) => Event::KeyboardLayouts {
            layouts: parse(&rules),
        },
        Err(error) => Event::Error {
            message: format!("{RULES}: {error}"),
        },
    }
}

fn parse(rules: &str) -> Vec<Layout> {
    let mut layouts: Vec<Layout> = rules
        .lines()
        .skip_while(|line| !line.starts_with("! layout"))
        .skip(1)
        .take_while(|line| !line.starts_with('!'))
        .filter_map(|line| line.trim().split_once(char::is_whitespace))
        .filter(|(id, _)| *id != "custom")
        .map(|(id, name)| Layout {
            id: id.into(),
            name: name.trim().into(),
        })
        .collect();
    layouts.sort_by(|a, b| a.name.cmp(&b.name));
    layouts
}

/// A layout without Latin letters cannot type commands or most passwords: English goes first
/// and Alt + Shift switches between them.
pub fn with_latin(layout: &str) -> Result<String, String> {
    if layout.is_empty() || layout.contains(',') {
        return Ok(layout.into());
    }
    let output = Command::new("xkbcli")
        .args(["compile-keymap", "--layout", layout])
        .output()
        .map_err(|error| format!("xkbcli: {error}"))?;
    if !output.status.success() {
        return Err(format!("unknown keyboard layout: {layout}"));
    }
    Ok(match is_latin(&String::from_utf8_lossy(&output.stdout)) {
        Some(false) => format!("us,{layout}"),
        _ => layout.into(),
    })
}

/// Looks at the key that is A on an American keyboard.
fn is_latin(keymap: &str) -> Option<bool> {
    let key = keymap.split_once("key <AC01>")?.1.split_once(';')?.0;
    let symbols = key.rsplit_once('[')?.1;
    let first = symbols.split([',', ']']).next()?.trim();
    Some(first.len() == 1 && first.as_bytes()[0].is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::{is_latin, parse};

    #[test]
    fn reads_only_the_layouts() {
        let layouts = parse(
            "! model\n  pc101 PC\n\n! layout\n  es  Spanish\n  custom X\n  us  English (US)\n\n! variant\n  a b\n",
        );
        let ids: Vec<&str> = layouts.iter().map(|layout| layout.id.as_str()).collect();
        assert_eq!(ids, ["us", "es"]);
        assert_eq!(layouts[0].name, "English (US)");
    }

    #[test]
    fn tells_latin_layouts_apart() {
        assert_eq!(is_latin("key <AC01> { [ a, A ] };"), Some(true));
        let russian =
            "key <AC01> {\n type= \"ALPHABETIC\",\n symbols[1]= [ Cyrillic_ef, Cyrillic_EF ]\n};";
        assert_eq!(is_latin(russian), Some(false));
        assert_eq!(is_latin(""), None);
    }
}
