//! Messages between the shell and `macd`: one JSON object per line.

use serde::{Deserialize, Serialize};

use crate::settings::Settings;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    Ping,
    GetProcesses,
    GetSettings,
    GetPalette,
    GetWallpapers,
    GetDesktop,
    GetBrightness,
    GetChat,
    GetUpdates,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Pong {
        version: String,
    },
    /// Sent on its own every two seconds.
    Metrics {
        cpu_percent: u8,
        temperature: Option<u8>,
        memory_used: u64,
        memory_total: u64,
        disk_percent: u8,
        download_per_second: u64,
    },
    Processes {
        names: Vec<String>,
    },
    Settings {
        settings: Box<Settings>,
        language: String,
    },
    Palette {
        accent: String,
    },
    Wallpapers {
        paths: Vec<String>,
    },
    Desktop {
        night_light: bool,
        idle: bool,
        timezone: String,
        battery: Option<u8>,
    },
    Brightness {
        percent: Option<u8>,
    },
    Chat {
        enabled: bool,
    },
    Updates {
        latest: Option<String>,
        packages: u32,
        crash_reports: u32,
    },
    Error {
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use serde::{Serialize, de::DeserializeOwned};
    use serde_json::Value;

    use super::{Event, Request};

    /// Every fixture must survive a round trip unchanged. Returns the message types seen.
    fn round_trip<T: Serialize + DeserializeOwned>(dir: &str) -> usize {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join(dir);
        let mut count = 0;
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let json: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            let message: T = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(serde_json::to_value(message).unwrap(), json, "{path:?}");
            assert_eq!(json["type"], path.file_stem().unwrap().to_str().unwrap());
            count += 1;
        }
        count
    }

    #[test]
    fn fixtures_match_the_types() {
        assert_eq!(round_trip::<Request>("requests"), 9);
        assert_eq!(round_trip::<Event>("events"), 11);
    }
}
