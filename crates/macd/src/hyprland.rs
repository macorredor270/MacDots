use std::{env, process::Command};

/// Runs Lua inside Hyprland, whose `keyword` command does not work with a Lua configuration.
pub fn eval(lua: &str) -> Result<(), String> {
    run(&["eval", lua]).map(drop)
}

pub fn reload() -> Result<(), String> {
    run(&["reload"]).map(drop)
}

pub fn keyboard_layout() -> Result<String, String> {
    let output = run(&["getoption", "input:kb_layout", "-j"])?;
    let option: serde_json::Value =
        serde_json::from_str(&output).map_err(|error| error.to_string())?;
    Ok(option["str"].as_str().unwrap_or_default().into())
}

pub fn monitors() -> Result<serde_json::Value, String> {
    serde_json::from_str(&run(&["monitors", "-j"])?).map_err(|error| error.to_string())
}

pub fn is_running() -> bool {
    env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
}

fn run(arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("hyprctl")
        .args(arguments)
        .output()
        .map_err(|error| format!("hyprctl: {error}"))?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    // `eval` reports a mistake in the text and still ends well.
    if output.status.success() && !text.to_ascii_lowercase().starts_with("error") {
        Ok(text)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let detail = if text.is_empty() { stderr } else { text };
        Err(format!("hyprctl {}: {detail}", arguments[0]))
    }
}
