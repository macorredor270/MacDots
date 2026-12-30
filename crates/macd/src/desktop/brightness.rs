use std::{fs, path::Path, process::Command};

use macdots_proto::{message::Event, paths};

use crate::files;

const CLASS: &str = "/sys/class/backlight";
const SAVING: u8 = 50;

pub fn event() -> Event {
    Event::Brightness {
        percent: read(CLASS.as_ref()),
    }
}

pub fn dim(on: bool) -> Event {
    let change = || -> Result<(), String> {
        let now = read(CLASS.as_ref());
        let before = paths::state_dir()
            .ok_or("HOME is not set")?
            .join("brightness-before");
        if on {
            if let Some(percent) = now.filter(|percent| *percent > SAVING) {
                set(SAVING)?;
                files::write(&before, &percent.to_string())?;
            }
        } else if let Ok(saved) = fs::read_to_string(&before) {
            if let (Some(SAVING), Ok(percent)) = (now, saved.trim().parse()) {
                set(percent)?;
            }
            fs::remove_file(&before).map_err(|error| error.to_string())?;
        }
        Ok(())
    };
    match change() {
        Ok(()) => event(),
        Err(message) => Event::Error { message },
    }
}

fn set(percent: u8) -> Result<(), String> {
    let status = Command::new("brightnessctl")
        .args(["-q", "set", &format!("{percent}%")])
        .status()
        .map_err(|error| format!("brightnessctl: {error}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "brightnessctl failed".into())
}

/// `None` on computers without a backlight.
fn read(class: &Path) -> Option<u8> {
    let number = |path: &Path| fs::read_to_string(path).ok()?.trim().parse::<u64>().ok();
    let mut entries: Vec<_> = fs::read_dir(class).ok()?.flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());
    entries.into_iter().find_map(|entry| {
        let now = number(&entry.path().join("brightness"))?;
        let max = number(&entry.path().join("max_brightness"))?;
        if max == 0 {
            return None;
        }
        Some(((now * 100 + max / 2) / max).min(100) as u8)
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
