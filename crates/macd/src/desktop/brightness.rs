use std::{fs, path::Path};

use macdots_proto::message::Event;

pub fn event() -> Event {
    Event::Brightness {
        percent: read("/sys/class/backlight".as_ref()),
    }
}

/// `None` on computers without a backlight.
fn read(class: &Path) -> Option<u8> {
    let number = |path: &Path| fs::read_to_string(path).ok()?.trim().parse::<u64>().ok();
    fs::read_dir(class).ok()?.flatten().find_map(|entry| {
        let now = number(&entry.path().join("brightness"))?;
        let max = number(&entry.path().join("max_brightness"))?;
        Some((now * 100).checked_div(max)?.min(100) as u8)
    })
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    #[test]
    fn reads_the_first_backlight() {
        let class = env::temp_dir().join(format!("macd-backlight-{}", process::id()));
        fs::create_dir_all(class.join("intel_backlight")).unwrap();
        assert_eq!(super::read(&class), None);
        fs::write(class.join("intel_backlight/brightness"), "300\n").unwrap();
        fs::write(class.join("intel_backlight/max_brightness"), "1200\n").unwrap();
        let percent = super::read(&class);
        fs::remove_dir_all(&class).unwrap();
        assert_eq!(percent, Some(25));
    }
}
