use std::{
    fs,
    path::{Path, PathBuf},
};

/// The CPU sensor: AMD's `Tctl`, then Intel's package, then the kernel's thermal zones.
pub fn find_sensor(class: &Path) -> Option<PathBuf> {
    let labels: Vec<(String, PathBuf)> = children(&class.join("hwmon"), "hwmon")
        .iter()
        .flat_map(|chip| children(chip, "temp"))
        .filter_map(|path| {
            let input = path.to_str()?.strip_suffix("_label")?.to_owned() + "_input";
            Some((text(&path)?.to_lowercase(), input.into()))
        })
        .collect();
    let by_label = |name: &str| {
        labels
            .iter()
            .find(|(label, input)| label.contains(name) && read(input).is_some())
            .map(|(_, input)| input.clone())
    };
    by_label("tctl")
        .or_else(|| by_label("package"))
        .or_else(|| {
            let mut zones: Vec<PathBuf> = children(&class.join("thermal"), "thermal_zone")
                .into_iter()
                .filter(|zone| read(&zone.join("temp")).is_some())
                .collect();
            zones.sort_by_cached_key(|zone| {
                let kind = text(&zone.join("type")).unwrap_or_default();
                !(kind.contains("x86_pkg_temp") || kind.contains("cpu"))
            });
            Some(zones.first()?.join("temp"))
        })
}

/// Degrees Celsius, or `None` if the sensor is gone or its value makes no sense.
pub fn read(sensor: &Path) -> Option<u8> {
    let degrees = text(sensor)?.parse::<i64>().ok()? / 1000;
    (10..=120).contains(&degrees).then_some(degrees as u8)
}

fn text(path: &Path) -> Option<String> {
    Some(fs::read_to_string(path).ok()?.trim().to_owned())
}

fn children(dir: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix))
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    paths
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use super::{find_sensor, read};

    #[test]
    fn prefers_the_cpu_sensor() {
        let class = env::temp_dir().join(format!("macd-sensors-{}", process::id()));
        let write = |path: &str, value: &str| {
            let path = class.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, value).unwrap();
        };
        write("thermal/thermal_zone0/type", "acpitz\n");
        write("thermal/thermal_zone0/temp", "30000\n");
        write("thermal/thermal_zone1/type", "x86_pkg_temp\n");
        write("thermal/thermal_zone1/temp", "50000\n");
        let zone = find_sensor(&class).and_then(|sensor| read(&sensor));

        write("hwmon/hwmon0/temp1_label", "Composite\n");
        write("hwmon/hwmon0/temp1_input", "40000\n");
        write("hwmon/hwmon1/temp1_label", "Tctl\n");
        write("hwmon/hwmon1/temp1_input", "61500\n");
        let tctl = find_sensor(&class).and_then(|sensor| read(&sensor));
        fs::remove_dir_all(&class).unwrap();

        assert_eq!(zone, Some(50));
        assert_eq!(tctl, Some(61));
    }
}
