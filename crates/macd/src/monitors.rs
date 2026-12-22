use std::{
    fs, io,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use macdots_proto::{
    message::{Event, Monitor},
    paths,
};
use serde_json::{Value, json};

use crate::{files, hyprland, settings, theme};

const SCALES: [f64; 4] = [1.0, 1.25, 1.5, 2.0];
/// Longest a screen may take to change.
const CHANGE_TIMEOUT: Duration = Duration::from_secs(1);

pub fn event() -> Event {
    answer(connected())
}

pub fn set(name: &str, mode: &str, scale: f64) -> Event {
    let change = || {
        if !hyprland::is_running() {
            return connected();
        }
        hyprland::eval(&rule(name, mode, scale)?)?;
        let start = Instant::now();
        loop {
            thread::sleep(Duration::from_millis(100));
            let monitors = connected()?;
            let changed = monitors.iter().any(|monitor| {
                monitor.name == name && monitor.mode == mode && (monitor.scale - scale).abs() < 0.01
            });
            // A screen can refuse: the answer says how it was left.
            if changed || start.elapsed() > CHANGE_TIMEOUT {
                return Ok(monitors);
            }
        }
    };
    answer(change())
}

pub fn save(name: &str) -> Event {
    let keep = || {
        let monitors = connected()?;
        if let Some(monitor) = monitors.iter().find(|monitor| monitor.name == name) {
            let mut rules = saved()?;
            rules.retain(|rule| rule["name"] != name);
            rules.push(json!({ "name": name, "mode": monitor.mode, "scale": monitor.scale }));
            files::write(&file()?, &format!("{:#}\n", Value::Array(rules)))?;
        }
        Ok(monitors)
    };
    answer(keep())
}

pub fn reset() -> Event {
    let forget = || {
        match fs::remove_file(file()?) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(format!("monitors.json: {error}"));
            }
            _ => {}
        }
        if hyprland::is_running() {
            hyprland::reload()?;
            theme::apply_border()?;
            settings::start()?;
        }
        connected()
    };
    answer(forget())
}

/// The Hyprland configuration does not know what was chosen in Settings.
pub fn apply_saved() -> Result<(), String> {
    if !hyprland::is_running() {
        return Ok(());
    }
    for saved in saved()? {
        let text = |key: &str| saved[key].as_str().unwrap_or_default();
        let scale = saved["scale"].as_f64().unwrap_or(1.0);
        hyprland::eval(&rule(text("name"), text("mode"), scale)?)?;
    }
    Ok(())
}

pub fn names() -> Result<Vec<String>, String> {
    Ok(connected()?
        .into_iter()
        .map(|monitor| monitor.name)
        .collect())
}

fn answer(result: Result<Vec<Monitor>, String>) -> Event {
    match result {
        Ok(monitors) => Event::Monitors { monitors },
        Err(message) => Event::Error { message },
    }
}

fn file() -> Result<PathBuf, String> {
    Ok(paths::config_dir()
        .ok_or("HOME is not set")?
        .join("monitors.json"))
}

fn saved() -> Result<Vec<Value>, String> {
    match fs::read_to_string(file()?) {
        Ok(text) => serde_json::from_str(&text).map_err(|error| format!("monitors.json: {error}")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("monitors.json: {error}")),
    }
}

/// The values end up inside Lua code, so nothing else gets through.
fn rule(name: &str, mode: &str, scale: f64) -> Result<String, String> {
    let plain = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
    if name.is_empty() || !name.chars().all(plain) {
        return Err(format!("not a screen: {name}"));
    }
    if parse(mode).is_none() {
        return Err(format!("not a mode: {mode}"));
    }
    if !(0.5..=4.0).contains(&scale) {
        return Err(format!("not a scale: {scale}"));
    }
    Ok(format!(
        "hl.monitor({{ output = \"{name}\", mode = \"{mode}\", position = \"auto\", scale = {scale} }})"
    ))
}

/// `1920x1080@74.97` as width, height and hundredths of Hz.
fn parse(mode: &str) -> Option<(u32, u32, u32)> {
    let (size, rate) = mode.split_once('@')?;
    let (width, height) = size.split_once('x')?;
    let (hertz, hundredths) = rate.split_once('.')?;
    let number = |text: &str| {
        let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
        digits.then(|| text.parse::<u32>().ok()).flatten()
    };
    if hundredths.len() != 2 {
        return None;
    }
    let rate = number(hertz)?.checked_mul(100)? + number(hundredths)?;
    Some((number(width)?, number(height)?, rate))
}

fn connected() -> Result<Vec<Monitor>, String> {
    if !hyprland::is_running() {
        return Ok(Vec::new());
    }
    Ok(read(&hyprland::monitors()?))
}

fn read(monitors: &Value) -> Vec<Monitor> {
    let monitors = monitors.as_array().map(Vec::as_slice).unwrap_or_default();
    monitors
        .iter()
        .filter_map(|monitor| {
            let (width, height) = (monitor["width"].as_u64()?, monitor["height"].as_u64()?);
            let mode = format!("{width}x{height}@{:.2}", monitor["refreshRate"].as_f64()?);
            let mut modes: Vec<String> = monitor["availableModes"]
                .as_array()?
                .iter()
                .filter_map(|mode| Some(mode.as_str()?.trim_end_matches("Hz").to_string()))
                .filter(|mode| parse(mode).is_some())
                .collect();
            if !modes.contains(&mode) {
                modes.push(mode.clone());
            }
            modes.sort_by_key(|mode| {
                let (width, height, rate) = parse(mode).unwrap_or_default();
                std::cmp::Reverse((u64::from(width) * u64::from(height), width, rate))
            });
            modes.dedup();
            let whole = |size: u64, scale: f64| (size as f64 / scale).fract() == 0.0;
            Some(Monitor {
                name: monitor["name"].as_str()?.into(),
                description: monitor["description"].as_str()?.into(),
                mode,
                scale: (monitor["scale"].as_f64()? * 100.0).round() / 100.0,
                modes,
                scales: SCALES
                    .into_iter()
                    .filter(|scale| whole(width, *scale) && whole(height, *scale))
                    .collect(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{read, rule};

    #[test]
    fn reads_modes_from_large_to_small() {
        let monitors = read(&json!([{
            "name": "DP-1", "description": "Example", "width": 1366, "height": 768,
            "refreshRate": 59.99801, "scale": 1.0,
            "availableModes": ["800x600@60.32Hz", "1920x1080@60.00Hz", "1920x1080@74.97Hz", "800x600@60.32Hz"],
        }]));
        let modes = [
            "1920x1080@74.97",
            "1920x1080@60.00",
            "1366x768@60.00",
            "800x600@60.32",
        ];
        assert_eq!(monitors[0].modes, modes);
        assert_eq!(monitors[0].mode, modes[2]);
        assert_eq!(monitors[0].scales, [1.0, 2.0]);
    }

    #[test]
    fn only_plain_values_reach_lua() {
        assert_eq!(
            rule("DP-1", "1920x1080@74.97", 1.25).unwrap(),
            "hl.monitor({ output = \"DP-1\", mode = \"1920x1080@74.97\", position = \"auto\", scale = 1.25 })"
        );
        assert!(rule("DP-1\" })", "1920x1080@74.97", 1.0).is_err());
        assert!(rule("DP-1", "1920x1080@7\".97", 1.0).is_err());
        assert!(rule("DP-1", "1920x1080@74.97", f64::NAN).is_err());
    }
}
