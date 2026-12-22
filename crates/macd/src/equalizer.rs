use std::{f64::consts::TAU, fmt::Write, fs, path::PathBuf, process::Command};

use macdots_proto::{
    message::{BANDS, Event, Gains, Profile},
    paths,
};
use serde::{Deserialize, Serialize};

use crate::files;

const HEADER: &str = "# Written by MacDots from Settings: changes here are lost.\n";
const SERVICE: &str = "filter-chain.service";
const NODE: &str = "mac_eq";
const RATE: f64 = 48000.0;
const MAX_GAIN: f64 = 12.0;
/// Decibels left free over the highest point of the curve.
const MARGIN: f64 = 0.3;
const CURVE_POINTS: u32 = 96;
const PEAK_POINTS: u32 = 600;

enum Shape {
    Peak,
    LowShelf,
    HighShelf,
}

struct Band {
    name: &'static str,
    shape: Shape,
    frequency: f64,
    q: f64,
}

const fn band(name: &'static str, shape: Shape, frequency: f64, q: f64) -> Band {
    Band {
        name,
        shape,
        frequency,
        q,
    }
}

const FILTERS: [Band; BANDS] = [
    band("sub", Shape::Peak, 60.0, 1.1),
    band("bass", Shape::LowShelf, 95.0, 0.707),
    band("mud", Shape::Peak, 250.0, 1.1),
    band("mid", Shape::Peak, 1000.0, 0.9),
    band("presence", Shape::Peak, 3200.0, 1.2),
    band("air", Shape::HighShelf, 10000.0, 0.707),
];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Choice {
    profile: Profile,
    /// Those of the custom profile, also while another one is in use.
    custom: Gains,
}

impl Choice {
    fn gains(&self) -> Gains {
        match self.profile {
            Profile::Musical => [2.5, 1.5, -2.5, -0.5, 1.5, 1.5],
            Profile::Flat => [0.0; BANDS],
            Profile::Bass => [4.0, 3.0, -2.0, 0.0, 0.5, 1.0],
            Profile::Voice => [-3.0, -2.0, -1.5, 2.5, 3.0, 0.5],
            Profile::Game => [-2.0, -1.5, -1.0, 1.0, 3.5, 2.5],
            Profile::Custom => self.custom,
        }
    }
}

pub fn event() -> Event {
    answer(load())
}

pub fn set_enabled(on: bool) -> Event {
    let change = || {
        let choice = load()?;
        if on {
            save(&choice)?;
            systemctl(&["enable", SERVICE])?;
            // It may be running with the configuration of 1.x.
            systemctl(&["restart", SERVICE])?;
        } else {
            systemctl(&["disable", "--now", SERVICE])?;
        }
        Ok(choice)
    };
    answer(change())
}

pub fn set_profile(profile: Profile) -> Event {
    let change = || {
        let mut choice = load()?;
        // One of your own starts from what you were hearing.
        if profile == Profile::Custom && choice.custom == [0.0; BANDS] {
            choice.custom = choice.gains();
        }
        choice.profile = profile;
        put(&choice, true)?;
        Ok(choice)
    };
    answer(change())
}

pub fn set_gains(gains: Gains, keep: bool) -> Event {
    let choice = Choice {
        profile: Profile::Custom,
        custom: gains.map(|gain| (gain.clamp(-MAX_GAIN, MAX_GAIN) * 10.0).round() / 10.0),
    };
    answer(put(&choice, keep).map(|()| choice))
}

fn answer(choice: Result<Choice, String>) -> Event {
    let describe = || {
        let choice = choice?;
        let gains = choice.gains();
        Ok(Event::Equalizer {
            on: is_on()?,
            profile: choice.profile,
            gains,
            preamp: tenths(20.0 * preamp(&gains).log10()),
            curve: sweep(&gains, CURVE_POINTS).map(tenths).collect(),
        })
    };
    describe().unwrap_or_else(|message: String| Event::Error { message })
}

fn tenths(value: f64) -> f64 {
    // The sum turns -0.0 into 0.0.
    (value * 10.0).round() / 10.0 + 0.0
}

fn put(choice: &Choice, keep: bool) -> Result<(), String> {
    if is_on()? {
        apply(&choice.gains())?;
    }
    if keep { save(choice) } else { Ok(()) }
}

/// Without a restart, so the sound does not stop.
fn apply(gains: &Gains) -> Result<(), String> {
    let mut parameters = format!("\"preamp:Mult\" {:.4}", preamp(gains));
    for (band, gain) in FILTERS.iter().zip(gains) {
        write!(parameters, " \"{}:Gain\" {gain:.1}", band.name).expect("writes to memory");
    }
    let output = Command::new("pw-cli")
        .args(["set-param", NODE, "Props"])
        .arg(format!("{{ params = [ {parameters} ] }}"))
        .output()
        .map_err(|error| format!("pw-cli: {error}"))?;
    // It says 0 even when the node does not exist.
    let errors = String::from_utf8_lossy(&output.stderr);
    if output.status.success() && !errors.contains("Error") {
        Ok(())
    } else {
        Err(format!("pw-cli: {}", errors.trim()))
    }
}

/// Running and with our file: that of 1.x only filters when it is the chosen output.
fn is_on() -> Result<bool, String> {
    let ours = fs::read_to_string(filter_file()?).is_ok_and(|text| text.starts_with(HEADER));
    let running = Command::new("systemctl")
        .args(["--user", "--quiet", "is-active", SERVICE])
        .status()
        .map_err(|error| format!("systemctl: {error}"))?;
    Ok(ours && running.success())
}

fn systemctl(arguments: &[&str]) -> Result<(), String> {
    let output = Command::new("systemctl")
        .arg("--user")
        .args(arguments)
        .output()
        .map_err(|error| format!("systemctl: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&output.stderr);
    Err(format!("systemctl: {}", reason.trim()))
}

fn load() -> Result<Choice, String> {
    if let Ok(text) = fs::read_to_string(choice_file()?) {
        return serde_json::from_str(&text).map_err(|error| format!("equalizer.json: {error}"));
    }
    // 1.x keeps the profile in the name of the file it links to.
    let linked = fs::read_link(filter_file()?).ok();
    let profile = match linked.as_ref().and_then(|path| path.file_stem()?.to_str()) {
        Some("plano") => Profile::Flat,
        Some("graves") => Profile::Bass,
        Some("voz") => Profile::Voice,
        Some("juego") => Profile::Game,
        _ => Profile::Musical,
    };
    Ok(Choice {
        profile,
        custom: [0.0; BANDS],
    })
}

fn save(choice: &Choice) -> Result<(), String> {
    let text = serde_json::to_string_pretty(choice).map_err(|error| error.to_string())?;
    files::write(&choice_file()?, &(text + "\n"))?;
    files::write(&filter_file()?, &config(&choice.gains()))
}

fn choice_file() -> Result<PathBuf, String> {
    Ok(paths::config_dir()
        .ok_or("HOME is not set")?
        .join("equalizer.json"))
}

fn filter_file() -> Result<PathBuf, String> {
    Ok(paths::config_home()
        .ok_or("HOME is not set")?
        .join("pipewire/filter-chain.conf.d/mac-eq.conf"))
}

fn config(gains: &Gains) -> String {
    let mut nodes = vec![
        // What is below cannot be heard and takes room from the rest.
        filter("hp", "bq_highpass", 35.0, 0.707, 0.0),
        format!(
            "name = preamp label = linear control = {{ \"Mult\" = {:.4} \"Add\" = 0.0 }}",
            preamp(gains)
        ),
    ];
    let mut names = vec!["hp", "preamp"];
    for (band, gain) in FILTERS.iter().zip(gains) {
        let label = match band.shape {
            Shape::Peak => "bq_peaking",
            Shape::LowShelf => "bq_lowshelf",
            Shape::HighShelf => "bq_highshelf",
        };
        nodes.push(filter(band.name, label, band.frequency, band.q, *gain));
        names.push(band.name);
    }
    nodes.push(filter("lp", "bq_lowpass", 19500.0, 0.707, 0.0));
    nodes.push(
        "name = ceiling label = clamp control = { \"Min\" = -0.98 \"Max\" = 0.98 }".to_string(),
    );
    names.extend(["lp", "ceiling"]);

    let nodes: String = nodes
        .iter()
        .map(|node| format!("                    {{ type = builtin {node} }}\n"))
        .collect();
    let links: String = names
        .windows(2)
        .map(|pair| {
            format!(
                "                    {{ output = \"{}:Out\" input = \"{}:In\" }}\n",
                pair[0], pair[1]
            )
        })
        .collect();
    // `filter.smart`: WirePlumber puts it before whatever output is chosen.
    format!(
        "{HEADER}context.modules = [
    {{ name = libpipewire-module-filter-chain
        args = {{
            node.description = \"MAC EQ\"
            media.name = \"MAC EQ\"
            filter.graph = {{
                nodes = [
{nodes}                ]
                links = [
{links}                ]
                inputs = [ \"hp:In\" ]
                outputs = [ \"ceiling:Out\" ]
            }}
            audio.channels = 2
            audio.position = [ FL FR ]
            audio.rate = {RATE}
            capture.props = {{
                node.name = \"{NODE}\"
                media.class = Audio/Sink
                filter.smart = true
                filter.smart.name = \"{NODE}\"
            }}
            playback.props = {{
                node.name = \"{NODE}_out\"
                node.passive = true
                stream.dont-remix = true
            }}
        }}
    }}
]
"
    )
}

fn filter(name: &str, label: &str, frequency: f64, q: f64, gain: f64) -> String {
    format!(
        "name = {name} label = {label} control = {{ \"Freq\" = {frequency:.1} \"Q\" = {q} \"Gain\" = {gain:.1} }}"
    )
}

/// Lowers everything as much as the curve raises its highest point, so it never clips.
fn preamp(gains: &Gains) -> f64 {
    let peak = sweep(gains, PEAK_POINTS).fold(0.0, f64::max);
    if peak < 0.05 {
        1.0
    } else {
        10_f64.powf(-(peak + MARGIN) / 20.0)
    }
}

/// Decibels of the whole curve, from 20 Hz to 20 kHz.
fn sweep(gains: &Gains, points: u32) -> impl Iterator<Item = f64> {
    (0..points).map(move |point| {
        let frequency = 20.0 * 1000_f64.powf(f64::from(point) / f64::from(points - 1));
        FILTERS
            .iter()
            .zip(gains)
            .map(|(band, gain)| response(band, *gain, frequency))
            .sum()
    })
}

/// Decibels that a band adds to a frequency. The filters are the RBJ ones, as in `PipeWire`.
fn response(band: &Band, gain: f64, frequency: f64) -> f64 {
    let a = 10_f64.powf(gain / 40.0);
    let (sin, cos) = (TAU * band.frequency / RATE).sin_cos();
    let alpha = sin / (2.0 * band.q);
    let shelf = |side: f64| {
        let root = 2.0 * a.sqrt() * alpha;
        let (more, less) = (a + 1.0, side * (a - 1.0) * cos);
        let (turned, plain) = (side * (a - 1.0), (a + 1.0) * cos);
        (
            [
                a * (more - less + root),
                2.0 * a * (turned - plain),
                a * (more - less - root),
            ],
            [
                more + less + root,
                -2.0 * (turned + plain),
                more + less - root,
            ],
        )
    };
    let (numerator, denominator) = match band.shape {
        Shape::Peak => (
            [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
            [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a],
        ),
        Shape::LowShelf => shelf(1.0),
        Shape::HighShelf => shelf(-1.0),
    };
    let angle = TAU * frequency / RATE;
    let power = |[b0, b1, b2]: [f64; 3]| {
        let real = b0 + b1 * angle.cos() + b2 * (2.0 * angle).cos();
        let imaginary = b1 * angle.sin() + b2 * (2.0 * angle).sin();
        real * real + imaginary * imaginary
    };
    10.0 * (power(numerator) / power(denominator)).log10()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(profile: Profile) -> Choice {
        Choice {
            profile,
            custom: [0.0; BANDS],
        }
    }

    #[test]
    fn never_clips_and_matches_the_profiles_of_1x() {
        for (profile, expected) in [
            (Profile::Flat, 1.0),
            (Profile::Bass, 0.457),
            (Profile::Voice, 0.659),
            (Profile::Game, 0.636),
        ] {
            let found = preamp(&choice(profile).gains());
            assert!((found - expected).abs() < 0.001, "{profile:?}: {found}");
        }
        let gains = [MAX_GAIN; BANDS];
        let peak = sweep(&gains, PEAK_POINTS).fold(0.0, f64::max);
        assert!(peak + 20.0 * preamp(&gains).log10() <= 0.0);
    }

    #[test]
    fn each_band_acts_where_it_should() {
        for (band, low, high) in [(&FILTERS[1], 6.0, 0.0), (&FILTERS[5], 0.0, 6.0)] {
            assert!((response(band, 6.0, 20.0) - low).abs() < 0.3);
            assert!((response(band, 6.0, 20000.0) - high).abs() < 0.3);
        }
        assert!((response(&FILTERS[3], -4.0, 1000.0) + 4.0).abs() < 0.001);
    }

    #[test]
    fn writes_the_whole_chain() {
        let text = config(&choice(Profile::Voice).gains());
        assert!(text.starts_with(HEADER));
        assert!(text.contains("name = mid label = bq_peaking control = { \"Freq\" = 1000.0 \"Q\" = 0.9 \"Gain\" = 2.5 }"));
        assert_eq!(text.matches("output = ").count(), FILTERS.len() + 3);
        assert_eq!(text.matches('{').count(), text.matches('}').count());
    }
}
