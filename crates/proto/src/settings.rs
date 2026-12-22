use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Same keys as the 1.x `settings.json`, so that file loads unchanged.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub blur: bool,
    pub blur_size: f64,
    pub blur_passes: f64,
    pub gaps_in: f64,
    pub gaps_out: f64,
    pub rounding: f64,
    pub border_size: f64,
    pub animations: bool,
    pub high_opacity: bool,
    pub reduced_motion: bool,
    pub osd_enabled: bool,
    pub show_media_chip: bool,
    pub show_cpu: bool,
    pub show_temp: bool,
    pub show_mem: bool,
    pub show_net: bool,
    pub clock24h: bool,
    /// Empty: the keyboard layout of the system.
    pub kb_layout: String,
    pub mouse_sens: f64,
    pub natural_scroll: bool,
    pub game_mode: bool,
    pub dnd: bool,
    pub night_light: bool,
    pub idle_off_min: f64,
    pub idle_lock_min: f64,
    pub community: bool,
    pub nick: String,
    pub frase: String,
    pub welcome_on_boot: bool,
    /// Empty: the desktop wallpaper, blurred.
    pub lock_wallpaper: String,
    pub lock_font: String,
    pub lock_clock_size: f64,
    pub lock_clock_weight: f64,
    pub lock_notifs: String,
    pub auto_timezone: bool,
    /// Empty: leave the current profile alone.
    pub power_profile: String,
    /// The terminal takes its colours from the wallpaper.
    pub terminal_colors: bool,
    /// The summary of the computer when a terminal opens, and the wave over its logo.
    pub terminal_greeting: bool,
    pub terminal_animation: bool,
    pub terminal_opacity: f64,
    pub terminal_font_size: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            blur: true,
            blur_size: 6.0,
            blur_passes: 2.0,
            gaps_in: 4.0,
            gaps_out: 8.0,
            rounding: 10.0,
            border_size: 1.0,
            animations: true,
            high_opacity: false,
            reduced_motion: false,
            osd_enabled: true,
            show_media_chip: true,
            show_cpu: true,
            show_temp: true,
            show_mem: true,
            show_net: true,
            clock24h: true,
            kb_layout: String::new(),
            mouse_sens: 0.0,
            natural_scroll: false,
            game_mode: false,
            dnd: false,
            night_light: false,
            idle_off_min: 0.0,
            idle_lock_min: 0.0,
            community: false,
            nick: String::new(),
            frase: String::new(),
            welcome_on_boot: true,
            lock_wallpaper: String::new(),
            lock_font: "Inter".into(),
            lock_clock_size: 160.0,
            lock_clock_weight: 300.0,
            lock_notifs: "titulo".into(),
            auto_timezone: true,
            power_profile: String::new(),
            terminal_colors: true,
            terminal_greeting: true,
            terminal_animation: true,
            terminal_opacity: 0.8,
            terminal_font_size: 11.5,
        }
    }
}

impl Settings {
    /// Builds valid settings from a file people edit by hand: a value of the wrong type falls
    /// back to its default, and the rest are clamped, because they end up in Lua and SDDM.
    pub fn from_untrusted(source: &Map<String, Value>) -> serde_json::Result<Self> {
        let mut merged = serde_json::to_value(Self::default())?;
        if let Some(defaults) = merged.as_object_mut() {
            for (key, value) in defaults {
                if let Some(given) = source.get(key).filter(|given| same_type(given, value)) {
                    *value = given.clone();
                }
            }
        }
        let mut settings: Self = serde_json::from_value(merged)?;
        settings.sanitize();
        Ok(settings)
    }

    fn sanitize(&mut self) {
        for (value, min, max) in [
            (&mut self.blur_size, 1.0, 16.0),
            (&mut self.blur_passes, 1.0, 5.0),
            (&mut self.gaps_in, 0.0, 20.0),
            (&mut self.gaps_out, 0.0, 28.0),
            (&mut self.rounding, 0.0, 20.0),
            (&mut self.border_size, 0.0, 4.0),
            (&mut self.mouse_sens, -1.0, 1.0),
            (&mut self.idle_off_min, 0.0, 240.0),
            (&mut self.idle_lock_min, 0.0, 240.0),
            (&mut self.lock_clock_size, 72.0, 240.0),
            (&mut self.lock_clock_weight, 100.0, 900.0),
            (&mut self.terminal_opacity, 0.3, 1.0),
            (&mut self.terminal_font_size, 8.0, 24.0),
        ] {
            *value = value.clamp(min, max);
        }
        self.lock_clock_weight = (self.lock_clock_weight / 100.0).round() * 100.0;

        self.nick = self.nick.chars().take(16).collect();
        self.frase = self.frase.chars().take(80).collect();
        self.kb_layout
            .retain(|c| c.is_ascii_alphanumeric() || ",_-".contains(c));
        self.lock_font = self
            .lock_font
            .chars()
            .filter(|c| c.is_alphanumeric() || " ._-".contains(*c))
            .take(60)
            .collect();
        if self.lock_font.is_empty() {
            self.lock_font = "Inter".into();
        }
        if !["titulo", "todo", "numero", "nada"].contains(&self.lock_notifs.as_str()) {
            self.lock_notifs = "titulo".into();
        }
        if !self.lock_wallpaper.starts_with('/') || self.lock_wallpaper.contains(['"', '\n', '\\'])
        {
            self.lock_wallpaper.clear();
        }
        if !["power-saver", "balanced", "performance"].contains(&self.power_profile.as_str()) {
            self.power_profile.clear();
        }
    }
}

fn same_type(a: &Value, b: &Value) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::Settings;

    fn load(value: Value) -> Settings {
        Settings::from_untrusted(value.as_object().unwrap()).unwrap()
    }

    #[test]
    fn keeps_valid_values_and_repairs_the_rest() {
        assert_eq!(load(json!({})), Settings::default());

        let settings = load(json!({
            "clock24h": false,
            "blurSize": 99,
            "gapsIn": "4",
            "lockClockWeight": 340,
            "kbLayout": "es\"}) os.execute()",
            "lockWallpaper": "/tmp/a\"b",
            "powerProfile": "turbo",
            "unknown": 1,
        }));
        assert!(!settings.clock24h);
        assert_eq!(settings.blur_size, 16.0);
        assert_eq!(settings.gaps_in, 4.0);
        assert_eq!(settings.lock_clock_weight, 300.0);
        assert_eq!(settings.kb_layout, "esosexecute");
        assert_eq!(settings.lock_wallpaper, "");
        assert_eq!(settings.power_profile, "");
    }
}
