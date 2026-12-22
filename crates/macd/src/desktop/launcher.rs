use std::{fs, io};

use macdots_proto::paths;

use crate::files;

const OURS: [&str; 3] = [
    "macdots-chat.desktop",
    "macdots-monitor.desktop",
    "macdots-wallpapers.desktop",
];
const MARGIN: u64 = 1000;

/// Rofi sorts by times used: this keeps the applications of `MacDots` first.
pub fn pin() -> Result<(), String> {
    let path = paths::cache_dir()
        .ok_or("HOME is not set")?
        .join("rofi3.druncache");
    let uses = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let text = pinned(&uses);
    if text == uses {
        return Ok(());
    }
    files::write(&path, &text)
}

fn pinned(uses: &str) -> String {
    let others: Vec<(u64, &str)> = uses
        .lines()
        .filter_map(|line| {
            let (times, name) = line.split_once(' ')?;
            Some((times.parse().ok()?, name)).filter(|(_, name)| !OURS.contains(name))
        })
        .collect();
    let most = others.iter().map(|(times, _)| *times).max().unwrap_or(0);
    let ours = (0..)
        .zip(OURS)
        .map(|(index, name)| (most.saturating_add(MARGIN - index), name));
    ours.chain(others.iter().copied())
        .map(|(times, name)| format!("{times} {name}\n"))
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn ours_go_first_and_the_rest_keep_their_count() {
        let text =
            super::pinned("7 kitty.desktop\n9999 macdots-chat.desktop\nnoise\n2 b c.desktop\n");
        assert_eq!(
            text,
            "1007 macdots-chat.desktop\n1006 macdots-monitor.desktop\n1005 macdots-wallpapers.desktop\n\
             7 kitty.desktop\n2 b c.desktop\n"
        );
        assert_eq!(super::pinned(&text), text);
    }
}
