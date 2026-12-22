use std::process::{Command, Stdio};

use macdots_proto::{paths, settings::Settings};

use crate::files;

const LOCK: &str = "pidof hyprlock || hyprlock";

/// Tells hypridle when to lock and when to turn the screen off; zero is never.
pub fn apply(settings: &Settings) -> Result<(), String> {
    let path = paths::config_dir()
        .ok_or("HOME is not set")?
        .join("hypridle.conf");
    files::write(&path, &config(settings))?;
    // Fails when none was running, and that is fine.
    Command::new("pkill")
        .args(["-x", "hypridle"])
        .status()
        .map_err(|error| format!("pkill: {error}"))?;
    if settings.idle_off_min + settings.idle_lock_min == 0.0 {
        return Ok(());
    }
    // `setsid -f`: it must outlive the daemon.
    let status = Command::new("setsid")
        .args(["-f", "hypridle", "-c"])
        .arg(&path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("hypridle: {error}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "hypridle did not start".into())
}

fn config(settings: &Settings) -> String {
    let screen =
        |action| format!("hyprctl eval 'hl.dispatch(hl.dsp.dpms({{ action = \"{action}\" }}))'");
    let on = screen("enable");
    let mut text = format!(
        "# Written by MacDots from its settings: changes here are lost.\n\
         general {{\n    before_sleep_cmd = {LOCK}\n    after_sleep_cmd = {on}\n}}\n"
    );
    if settings.idle_lock_min > 0.0 {
        let seconds = settings.idle_lock_min * 60.0;
        text += &format!("listener {{\n    timeout = {seconds}\n    on-timeout = {LOCK}\n}}\n");
    }
    if settings.idle_off_min > 0.0 {
        let (seconds, off) = (settings.idle_off_min * 60.0, screen("disable"));
        text += &format!(
            "listener {{\n    timeout = {seconds}\n    on-timeout = {off}\n    on-resume = {on}\n}}\n"
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use macdots_proto::settings::Settings;

    #[test]
    fn writes_a_listener_for_each_time() {
        let mut settings = Settings::default();
        assert!(!super::config(&settings).contains("listener"));
        settings.idle_lock_min = 5.0;
        settings.idle_off_min = 10.0;
        let text = super::config(&settings);
        assert!(text.contains("timeout = 300\n    on-timeout = pidof hyprlock"));
        assert!(text.contains("timeout = 600\n    on-timeout = hyprctl eval 'hl.dispatch(hl.dsp.dpms({ action = \"disable\" }))'"));
    }
}
