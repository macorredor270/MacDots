//! Messages between the shell and `macd`: one JSON object per line.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{
    chat::{Chat, Message as ChatMessage, Notice},
    settings::Settings,
};

/// Of the equalizer: 60, 95 and 250 Hz, 1, 3.2 and 10 kHz.
pub const BANDS: usize = 6;
/// Decibels of each band.
pub type Gains = [f64; BANDS];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    Ping,
    /// Usage is measured since the previous question: the first answer has none.
    GetProcesses,
    /// What the performance page shows besides the processes. Rates since the previous question.
    GetPerformance,
    GetStartup,
    /// An application that is not in the list yet is added from the installed ones.
    SetStartup {
        id: String,
        enabled: bool,
    },
    SignalProcess {
        pid: i32,
        signal: Signal,
    },
    GetSettings,
    /// Only the values that change; the answer is the whole `Settings`.
    SetSettings {
        settings: Map<String, Value>,
    },
    /// Back to the default value.
    ResetSettings {
        keys: Vec<String>,
    },
    SetLanguage {
        language: String,
    },
    GetKeyboardLayouts,
    GetPalette,
    GetWallpapers,
    /// Answers with the new `Palette`. Without a screen, on all of them.
    SetWallpaper {
        path: String,
        screen: Option<String>,
    },
    /// Answers with the new `Palette`.
    RandomWallpaper,
    GetLockPicture,
    /// Puts back what each screen should have: at the start and when one is plugged in.
    RestoreWallpapers,
    SetWallpaperFit {
        fit: Fit,
    },
    SetWallpaperSubfolders {
        on: bool,
    },
    SetWallpaperFolders {
        folders: Vec<String>,
    },
    GetMonitors,
    /// Until the session ends, unless `SaveMonitor` follows.
    SetMonitor {
        name: String,
        mode: String,
        scale: f64,
    },
    /// Keeps the mode and scale it has now.
    SaveMonitor {
        name: String,
    },
    /// Back to what the Hyprland configuration says.
    ResetMonitors,
    GetNetworks,
    ForgetNetwork {
        uuid: String,
    },
    SetNetworkAutoconnect {
        uuid: String,
        on: bool,
    },
    JoinHiddenNetwork {
        name: String,
        password: String,
    },
    GetTimezone,
    /// Finds out where the computer is from its IP address. Not `manual`: only if Settings
    /// allows it, and without asking again for what was refused.
    SyncTimezone {
        manual: bool,
    },
    GetBrightness,
    GetEqualizer,
    SetEqualizer {
        on: bool,
    },
    SetEqualizerProfile {
        profile: Profile,
    },
    /// Changes the custom profile. Without `keep` it is only heard: a drag sends many.
    SetEqualizerGains {
        gains: Gains,
        keep: bool,
    },
    /// The part of `side` pixels that starts at `x`, `y`, all from 0 to 1. Answers with `Settings`.
    SetFace {
        path: String,
        x: f64,
        y: f64,
        side: f64,
    },
    GetAdmin,
    /// This one and the next two ask for the password and answer with `Admin`.
    SetSecurity {
        layer: Layer,
        on: bool,
    },
    InstallPowerProfiles,
    /// SDDM with the look of the lock screen.
    StyleLogin,
    GetDiagnostics,
    GetReports,
    SetReports {
        on: bool,
    },
    GetMachines,
    /// Down to 50 % when saving power, and back afterwards if nobody touched it.
    DimForSaving {
        on: bool,
    },
    /// The server and the packages, so it takes a while.
    GetUpdates,
    /// Sends `UpdateProgress` with each line; the answer is the last one.
    StartUpdate,
    /// Only at the start: it counts as having seen it.
    GetWelcome,
    /// With `setup`, the assistant is over.
    MarkWelcome {
        setup: bool,
    },
    GetSystem,
    GetChat,
    /// The conversation on screen; none with the window closed.
    ViewChat {
        conversation: Option<String>,
    },
    /// This one and the next ones answer with `ChatDone`.
    SendChat {
        to: String,
        text: String,
    },
    EditChat {
        number: u64,
        text: String,
    },
    SendChatFile {
        to: String,
        path: String,
    },
    /// The files or the picture of the clipboard.
    PasteChat {
        to: String,
    },
    /// Answers with where it was left.
    DownloadChat {
        number: u64,
    },
    BlockChat {
        uid: String,
        on: bool,
    },
    ReportChat {
        number: u64,
    },
    TypingChat {
        to: String,
    },
    UnlockChat {
        password: String,
    },
    /// Encrypts what stays on the disk; without a new password it is no longer encrypted.
    ProtectChat {
        /// Empty if it had none.
        current: String,
        password: String,
    },
    /// Until those seconds since 1970, 0 for ever, nothing to hear it again. Answers with `Chat`.
    MuteChat {
        conversation: String,
        until: Option<u64>,
    },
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
        upload_per_second: u64,
        disk_read_per_second: u64,
        disk_write_per_second: u64,
    },
    /// Memory in bytes.
    Processes {
        cpu_percent: u8,
        cores: Vec<u8>,
        memory_used: u64,
        memory_total: u64,
        memory_cached: u64,
        swap_used: u64,
        swap_total: u64,
        count: u32,
        processes: Vec<ProcessInfo>,
    },
    /// Sizes in bytes, rates in bytes per second.
    Performance {
        frequency_mhz: u32,
        uptime_seconds: u64,
        temperature: Option<u8>,
        disk_used: u64,
        disk_total: u64,
        gpu: Option<Gpu>,
    },
    Startup {
        entries: Vec<StartupEntry>,
        /// Commands of the Hyprland configuration, only to be read.
        session: Vec<String>,
    },
    Signalled {
        pid: i32,
        signal: Signal,
        sent: bool,
    },
    Settings {
        settings: Box<Settings>,
        language: String,
        /// Address of the picture of the user; another one each time it changes.
        face: Option<String>,
    },
    KeyboardLayouts {
        layouts: Vec<Layout>,
    },
    /// Colours taken from the wallpaper, as `#rrggbb`.
    Palette {
        wallpaper: Option<String>,
        /// Screens that have a different one.
        screens: BTreeMap<String, String>,
        accent: String,
        accent_text: String,
        surface: String,
        /// The wallpaper has no colour of its own.
        monochrome: bool,
    },
    LockPicture {
        path: Option<String>,
    },
    Wallpapers {
        folders: Vec<String>,
        paths: Vec<String>,
        subfolders: bool,
        fit: Fit,
    },
    Networks {
        connection: Option<Connection>,
        saved: Vec<SavedNetwork>,
        /// What was asked could not be done.
        failed: bool,
    },
    Monitors {
        monitors: Vec<Monitor>,
    },
    Timezone {
        zone: String,
        /// The one there was, when it has just changed.
        previous: Option<String>,
        /// It was not possible to find out.
        unknown: bool,
    },
    Brightness {
        percent: Option<u8>,
    },
    Admin {
        /// `None`: it is not installed. One that is missing is unknown.
        layers: BTreeMap<Layer, Option<bool>>,
        /// Those of the processor change on restarting.
        mitigations_now: Option<bool>,
        power_profiles: bool,
        failed: bool,
    },
    Diagnostics {
        checks: Vec<Check>,
    },
    Reports {
        on: bool,
    },
    /// Where MacDots has been installed. `None`: the server does not answer.
    Machines {
        machines: Option<Vec<Machine>>,
    },
    Chat(Chat),
    /// All of them, when it connects.
    ChatMessages {
        messages: Vec<ChatMessage>,
    },
    /// A new one, or another version of one that was there.
    ChatMessage {
        message: ChatMessage,
        new: bool,
    },
    ChatRemoved {
        numbers: Vec<u64>,
    },
    ChatTyping {
        uid: String,
        to: String,
    },
    /// How a request ended. The server can also refuse the account (`connect`).
    ChatDone {
        action: String,
        ok: bool,
        notice: Option<Notice>,
        path: Option<String>,
    },
    Equalizer {
        on: bool,
        profile: Profile,
        gains: Gains,
        /// Decibels taken from everything so that the curve does not change the volume.
        preamp: f64,
        /// Decibels from 20 Hz to 20 kHz, at equal steps of a logarithmic scale.
        curve: Vec<f64>,
    },
    Updates {
        current: String,
        /// The new version, if there is one.
        latest: Option<String>,
        reachable: bool,
        /// Those of the system that have a newer version.
        packages: u32,
        /// The last one was interrupted.
        unfinished: bool,
    },
    UpdateProgress {
        running: bool,
        failed: bool,
        /// There is another version: the shell has to restart.
        changed: bool,
        steps: Vec<Step>,
        activity: String,
        totals: Option<Totals>,
        /// Those written since the previous one.
        lines: Vec<String>,
    },
    Welcome {
        open: Option<Opening>,
    },
    System {
        os: String,
        kernel: String,
        compositor: String,
        processor: String,
        graphics: String,
        memory: u64,
        commit: String,
        project: String,
        /// The latest of MacDots, the newest first.
        changes: Vec<String>,
        /// What the installer could not do.
        failures: Vec<String>,
    },
    Error {
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gpu {
    pub percent: u8,
    pub memory_used: u64,
    pub memory_total: u64,
    pub temperature: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StartupEntry {
    /// File name of the entry.
    pub id: String,
    pub name: String,
    pub command: String,
    pub icon: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: i32,
    pub name: String,
    pub command: String,
    pub user: String,
    pub state: char,
    /// 100 is one whole core.
    pub cpu: f64,
    pub memory: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Signal {
    Stop,
    Cont,
    Term,
    Kill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layer {
    Firewall,
    Ssh,
    Kernel,
    Keyring,
    Mitigations,
}

/// The sentence is `diagnostics.ID.TEXT`, with these values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Check {
    pub id: String,
    pub level: Level,
    pub text: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Ok,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Opening {
    Setup,
    News,
    Help,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Step {
    /// Empty: the download.
    pub title: String,
    pub state: StepState,
    pub done: u32,
    pub notes: Vec<Note>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    Running,
    Done,
    Warning,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub text: String,
    pub bad: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Totals {
    pub ok: u32,
    pub warnings: u32,
    pub failures: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    pub model: String,
    pub installs: u32,
    /// Those that ended without failures.
    pub clean: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Monitor {
    pub name: String,
    pub description: String,
    /// Like `1920x1080@74.97`.
    pub mode: String,
    pub scale: f64,
    /// The largest first.
    pub modes: Vec<String>,
    /// Those that leave whole pixels in the current mode.
    pub scales: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    Fill,
    Fit,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    Musical,
    Flat,
    Bass,
    Voice,
    Game,
    Custom,
}

/// The connection that carries the traffic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Connection {
    pub name: String,
    pub wifi: bool,
    pub address: Option<String>,
    pub gateway: Option<String>,
    pub dns: Vec<String>,
    /// Band and speed.
    pub link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedNetwork {
    pub uuid: String,
    pub name: String,
    pub autoconnect: bool,
    pub active: bool,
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
        assert_eq!(round_trip::<Request>("requests"), 63);
        assert_eq!(round_trip::<Event>("events"), 31);
    }
}
