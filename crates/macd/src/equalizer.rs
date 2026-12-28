use std::{
    f64::consts::TAU,
    fmt::Write,
    fs,
    path::PathBuf,
    process::{Command, Stdio},
};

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
/// Decibels the limiter may take from a peak: with more, the music pumps.
const LIMITER_REACH: f64 = 6.0;
/// Where the limiter starts. It reads an average, and music peaks over it: from here little reaches the clamp.
const THRESHOLD: f64 = 0.72;
/// Seconds the limiter sees a peak before it sounds.
const LOOKAHEAD: f64 = 0.005;
const CHANNELS: [&str; 2] = ["l", "r"];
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
            Profile::Musical => [1.0, 3.0, -1.5, 0.0, 1.5, 2.0],
            Profile::Flat => [0.0; BANDS],
            // Most of it over 80 Hz: small speakers have nothing below.
            Profile::Bass => [2.0, 6.0, -1.0, 0.0, 0.5, 1.5],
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
    let mut parameters = String::new();
    for channel in CHANNELS {
        write!(
            parameters,
            " \"preamp_{channel}:Mult\" {:.4}",
            preamp(gains)
        )
        .expect("writes to memory");
        for (band, gain) in FILTERS.iter().zip(gains) {
            write!(parameters, " \"{}_{channel}:Gain\" {gain:.1}", band.name)
                .expect("writes to memory");
        }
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
        // Ours carries the answers for the shell.
        .stdout(Stdio::null())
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
    let mut nodes = Vec::new();
    let mut links = Vec::new();
    for channel in CHANNELS {
        let mut names = vec!["hp", "preamp"];
        // What is below cannot be heard and takes room from the rest.
        nodes.push(filter(
            &format!("hp_{channel}"),
            "bq_highpass",
            35.0,
            0.707,
            0.0,
        ));
        nodes.push(format!(
            "name = preamp_{channel} label = linear control = {{ \"Mult\" = {:.4} \"Add\" = 0.0 }}",
            preamp(gains)
        ));
        for (band, gain) in FILTERS.iter().zip(gains) {
            let label = match band.shape {
                Shape::Peak => "bq_peaking",
                Shape::LowShelf => "bq_lowshelf",
                Shape::HighShelf => "bq_highshelf",
            };
            nodes.push(filter(
                &format!("{}_{channel}", band.name),
                label,
                band.frequency,
                band.q,
                *gain,
            ));
            names.push(band.name);
        }
        nodes.push(filter(
            &format!("lp_{channel}"),
            "bq_lowpass",
            19500.0,
            0.707,
            0.0,
        ));
        nodes.push(format!(
            "name = wait_{channel} label = delay config = {{ \"max-delay\" = {LOOKAHEAD} }} control = {{ \"Delay (s)\" = {LOOKAHEAD} }}"
        ));
        names.extend(["lp", "wait"]);
        links.extend(names.windows(2).map(|pair| {
            link(
                &format!("{}_{channel}:Out", pair[0]),
                &format!("{}_{channel}:In", pair[1]),
            )
        }));
        nodes.push(format!("name = level_{channel} label = abs"));
        nodes.push(format!(
            "name = over_{channel} label = linear control = {{ \"Mult\" = {:.4} \"Add\" = 0.0 }}",
            1.0 / THRESHOLD
        ));
        nodes.push(format!("name = limited_{channel} label = mult"));
        nodes.push(format!(
            "name = ceiling_{channel} label = clamp control = {{ \"Min\" = -0.98 \"Max\" = 0.98 }}"
        ));
        links.extend([
            link(&format!("lp_{channel}:Out"), &format!("level_{channel}:In")),
            link(
                &format!("level_{channel}:Out"),
                &format!("over_{channel}:In"),
            ),
            link(
                &format!("wait_{channel}:Out"),
                &format!("limited_{channel}:In 1"),
            ),
            link("gain:Out", &format!("limited_{channel}:In 2")),
            link(
                &format!("limited_{channel}:Out"),
                &format!("ceiling_{channel}:In"),
            ),
        ]);
    }
    // The limiter: 1 / (average of level^8)^(1/8), the same for both sides so the image does not move.
    // The eighth power follows the peaks, comes down fast and lets go slowly.
    nodes.extend([
        "name = one label = linear control = { \"Mult\" = 0.0 \"Add\" = 1.0 }".to_string(),
        "name = peak label = max".to_string(),
        "name = power label = mult".to_string(),
        filter("average", "bq_lowpass", 20.0, 0.5, 0.0),
        "name = root label = log control = { \"Base\" = 2.0 \"M1\" = 1.0 \"M2\" = -0.125 }"
            .to_string(),
        "name = gain label = exp control = { \"Base\" = 2.0 }".to_string(),
    ]);
    links.extend([
        link("level_l:Out", "one:In"),
        link("one:Out", "peak:In 1"),
        link("over_l:Out", "peak:In 2"),
        link("over_r:Out", "peak:In 3"),
        link("power:Out", "average:In"),
        link("average:Out", "root:In"),
        link("root:Out", "gain:In"),
    ]);
    links.extend((1..=8).map(|input| link("peak:Out", &format!("power:In {input}"))));

    let nodes: String = nodes
        .iter()
        .map(|node| format!("                    {{ type = builtin {node} }}\n"))
        .collect();
    let links: String = links
        .iter()
        .map(|link| format!("                    {link}\n"))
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
                inputs = [ \"hp_l:In\" \"hp_r:In\" ]
                outputs = [ \"ceiling_l:Out\" \"ceiling_r:Out\" ]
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

fn link(output: &str, input: &str) -> String {
    format!("{{ output = \"{output}\" input = \"{input}\" }}")
}

fn filter(name: &str, label: &str, frequency: f64, q: f64, gain: f64) -> String {
    format!(
        "name = {name} label = {label} control = {{ \"Freq\" = {frequency:.1} \"Q\" = {q} \"Gain\" = {gain:.1} }}"
    )
}

/// Takes from everything the loudness the curve adds, so switching it does not change the volume.
/// The limiter holds the peaks, up to its reach.
fn preamp(gains: &Gains) -> f64 {
    let curve: Vec<f64> = sweep(gains, PEAK_POINTS).collect();
    let peak = curve.iter().copied().fold(0.0, f64::max);
    // 50 Hz to 3 kHz: the part of the curve that predicts how loud real music comes out.
    let heard = &curve[curve.len() * 2 / 15..curve.len() * 8 / 11];
    let power: f64 = heard.iter().map(|gain| 10_f64.powf(gain / 10.0)).sum();
    #[expect(clippy::cast_precision_loss, reason = "a few hundred points")]
    let loudness = 10.0 * (power / heard.len() as f64).log10();
    10_f64.powf(-loudness.max(peak - LIMITER_REACH).max(0.0) / 20.0)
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
    fn keeps_the_volume_and_the_limiter_within_reach() {
        let level = |gains: &Gains| 20.0 * preamp(gains).log10();
        assert!(level(&[0.0; BANDS]).abs() < 0.001);
        for profile in [
            Profile::Musical,
            Profile::Bass,
            Profile::Voice,
            Profile::Game,
        ] {
            let found = level(&choice(profile).gains());
            assert!((-2.0..0.0).contains(&found), "{profile:?}: {found}");
        }
        let only_sub = [MAX_GAIN, 0.0, 0.0, 0.0, 0.0, 0.0];
        for gains in [[MAX_GAIN; BANDS], only_sub] {
            let peak = sweep(&gains, PEAK_POINTS).fold(0.0, f64::max);
            assert!(peak + level(&gains) <= LIMITER_REACH + 0.001);
        }
        // Lowering everything is a request for less, not something to make up for.
        assert!(level(&[-MAX_GAIN; BANDS]) <= 0.0);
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
        assert!(text.contains("name = mid_r label = bq_peaking control = { \"Freq\" = 1000.0 \"Q\" = 0.9 \"Gain\" = 2.5 }"));
        // Every link joins two nodes that exist.
        for line in text.lines().filter(|line| line.contains("output = ")) {
            for name in line.split('"').skip(1).step_by(2) {
                let node = format!(
                    "name = {} label",
                    name.split(':').next().unwrap_or_default()
                );
                assert!(text.contains(&node), "{line}");
            }
        }
        assert_eq!(text.matches('{').count(), text.matches('}').count());
    }
}
