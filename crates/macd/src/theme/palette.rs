use std::{
    ffi::OsString,
    fs,
    path::Path,
    process::{Command, Stdio},
};

pub type Rgb = [f64; 3];

const SAMPLE: usize = 120;
const HUES: usize = 24;
const MIN_CONTRAST: f64 = 4.5;
const DARK_TEXT: (&str, Rgb) = ("#0a0a0a", [10.0 / 255.0; 3]);
const LIGHT_TEXT: (&str, Rgb) = ("#ededed", [237.0 / 255.0; 3]);

#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    pub accent: Rgb,
    pub accent_text: &'static str,
    pub surface: Rgb,
    pub monochrome: bool,
}

impl Default for Palette {
    fn default() -> Self {
        Self::new([90, 169, 230].map(unit), [16, 16, 20].map(unit), false)
    }
}

impl Palette {
    fn new(accent: Rgb, surface: Rgb, monochrome: bool) -> Self {
        let accent = readable(accent, surface);
        let accent_text = if contrast(accent, DARK_TEXT.1) >= contrast(accent, LIGHT_TEXT.1) {
            DARK_TEXT.0
        } else {
            LIGHT_TEXT.0
        };
        Self {
            accent,
            accent_text,
            surface,
            monochrome,
        }
    }
}

pub fn extract(image: &Path) -> Result<Palette, String> {
    if !image.is_absolute() || !fs::metadata(image).is_ok_and(|meta| meta.is_file()) {
        return Err(format!("{}: not a regular file", image.display()));
    }
    // Only the first frame of an animation.
    let mut source = OsString::from(image);
    source.push("[0]");
    let output = Command::new("nice")
        .args([
            "-n",
            "10",
            "magick",
            "-limit",
            "thread",
            "2",
            "-limit",
            "memory",
            "256MiB",
            "-limit",
            "map",
            "512MiB",
            "-limit",
            "disk",
            "1GiB",
            "-limit",
            "time",
            "30",
            "-define",
            "jpeg:size=480x480",
        ])
        .arg(source)
        .args([
            "-resize",
            &format!("{SAMPLE}x{SAMPLE}!"),
            "-depth",
            "8",
            "rgb:-",
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("magick: {error}"))?;
    if !output.status.success() || output.stdout.len() < 3 {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(format!("magick: {}", reason.trim()));
    }
    Ok(from_pixels(&output.stdout))
}

/// The most vivid hue is the accent, and the dark tones tint the surfaces.
fn from_pixels(bytes: &[u8]) -> Palette {
    let mut hues = [(0.0, [0.0; 3]); HUES];
    let mut dark = (0.0, [0.0; 3]);
    let mut total_saturation = 0.0;
    let pixels = bytes.len() / 3;

    for pixel in bytes.as_chunks::<3>().0 {
        let rgb = [pixel[0], pixel[1], pixel[2]].map(unit);
        let (hue, lightness, saturation) = to_hls(rgb);
        total_saturation += saturation;
        if lightness < 0.25 {
            add(&mut dark, rgb, 1.0);
        }
        // Almost black, almost white or grey: says nothing about the colour.
        if !(0.08..=0.93).contains(&lightness) || saturation < 0.12 {
            continue;
        }
        let score = saturation.powf(1.6) * (1.0 - (lightness - 0.55).abs() * 1.1);
        if score > 0.0 {
            add(&mut hues[(hue * HUES as f64) as usize % HUES], rgb, score);
        }
    }

    let best = hues
        .into_iter()
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or_default();
    let monochrome = best.0 < 15.0 || total_saturation / (pixels as f64) < 0.06;
    let accent = if monochrome {
        [0.78, 0.82, 0.88]
    } else {
        average(best)
    };
    let surface = if dark.0 == 0.0 {
        [16, 16, 20].map(unit)
    } else {
        let [red, green, blue] = average(dark);
        // Kept very dark, so text over it stays readable.
        let tint = |value: f64, add: f64, min: f64, max: f64| {
            (value * 255.0 * 0.55 + add).round().clamp(min, max) / 255.0
        };
        [
            tint(red, 10.0, 12.0, 28.0),
            tint(green, 10.0, 12.0, 28.0),
            tint(blue, 12.0, 16.0, 34.0),
        ]
    };
    Palette::new(accent, surface, monochrome)
}

fn add(bucket: &mut (f64, Rgb), rgb: Rgb, weight: f64) {
    bucket.0 += weight;
    for (sum, value) in bucket.1.iter_mut().zip(rgb) {
        *sum += value * weight;
    }
}

fn average((weight, sum): (f64, Rgb)) -> Rgb {
    sum.map(|value| value / weight)
}

/// Lightens the colour, keeping its hue, until it reads well over the surface.
fn readable(colour: Rgb, surface: Rgb) -> Rgb {
    let (hue, mut lightness, saturation) = to_hls(colour);
    loop {
        // Measured as it will be written, with 8 bits.
        let rounded = from_hls(hue, lightness, saturation).map(|value| unit(byte(value)));
        if contrast(rounded, surface) >= MIN_CONTRAST || lightness >= 1.0 {
            return rounded;
        }
        lightness = (lightness + 0.01).min(1.0);
    }
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let luminance = |rgb: Rgb| {
        let [red, green, blue] = rgb.map(|value| {
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn unit(value: u8) -> f64 {
    f64::from(value) / 255.0
}

fn byte(value: f64) -> u8 {
    (value * 255.0).round().clamp(0.0, 255.0) as u8
}

pub fn hex(rgb: Rgb) -> String {
    let [red, green, blue] = rgb.map(byte);
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn to_hls([red, green, blue]: Rgb) -> (f64, f64, f64) {
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let lightness = (max + min) / 2.0;
    let range = max - min;
    if range == 0.0 {
        return (0.0, lightness, 0.0);
    }
    let saturation = if lightness <= 0.5 {
        range / (max + min)
    } else {
        range / (2.0 - max - min)
    };
    let sector = if red == max {
        (green - blue) / range
    } else if green == max {
        2.0 + (blue - red) / range
    } else {
        4.0 + (red - green) / range
    };
    ((sector / 6.0).rem_euclid(1.0), lightness, saturation)
}

fn from_hls(hue: f64, lightness: f64, saturation: f64) -> Rgb {
    let spread = saturation * lightness.min(1.0 - lightness);
    [0.0, 8.0, 4.0].map(|offset| {
        let position = (offset + hue * 12.0) % 12.0;
        lightness - spread * (position - 3.0).min(9.0 - position).clamp(-1.0, 1.0)
    })
}

#[cfg(test)]
mod tests {
    use super::{MIN_CONTRAST, Palette, contrast, from_hls, from_pixels, hex, to_hls, unit};

    #[test]
    fn hls_goes_back_and_forth() {
        for rgb in [[200, 30, 90], [10, 240, 130], [70, 70, 71], [255, 255, 255]] {
            let rgb = rgb.map(unit);
            let (hue, lightness, saturation) = to_hls(rgb);
            assert_eq!(hex(from_hls(hue, lightness, saturation)), hex(rgb));
        }
    }

    #[test]
    fn takes_the_vivid_colour_and_keeps_it_readable() {
        let image: Vec<u8> = [[8, 12, 20]; 900]
            .into_iter()
            .chain([[20, 40, 160]; 100])
            .flatten()
            .collect();
        let palette = from_pixels(&image);
        assert!(!palette.monochrome);
        let [red, green, blue] = palette.accent;
        assert!(blue > green && green > red);
        assert!(contrast(palette.accent, palette.surface) >= MIN_CONTRAST);
        assert_eq!(hex(palette.surface), "#0e1117");
    }

    #[test]
    fn a_grey_wallpaper_is_monochrome() {
        assert!(from_pixels(&[90; 3000]).monochrome);
        assert_eq!(hex(Palette::default().accent), "#5aa9e6");
    }
}
