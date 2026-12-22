//! The figures of the performance page. Read only while it is open.

use std::{fs, process::Command};

use macdots_proto::message::{Event, Gpu};

use crate::metrics;

pub fn event() -> Event {
    sample().unwrap_or_else(|error| Event::Error {
        message: format!("performance: {error}"),
    })
}

fn sample() -> std::io::Result<Event> {
    let root = rustix::fs::statvfs("/")?;
    let uptime = fs::read_to_string("/proc/uptime")?;
    Ok(Event::Performance {
        frequency_mhz: frequency(&fs::read_to_string("/proc/cpuinfo")?),
        uptime_seconds: uptime
            .split(['.', ' '])
            .next()
            .and_then(|seconds| seconds.parse().ok())
            .unwrap_or(0),
        temperature: metrics::temperature::find_sensor("/sys/class".as_ref())
            .as_deref()
            .and_then(metrics::temperature::read),
        disk_used: root.f_blocks.saturating_sub(root.f_bavail) * root.f_frsize,
        disk_total: root.f_blocks * root.f_frsize,
        gpu: nvidia().or_else(amd),
    })
}

/// Average of the cores.
fn frequency(cpuinfo: &str) -> u32 {
    let values: Vec<f64> = cpuinfo
        .lines()
        .filter_map(|line| line.strip_prefix("cpu MHz")?.split(':').nth(1))
        .filter_map(|value| value.trim().parse().ok())
        .collect();
    (values.iter().sum::<f64>() / values.len().max(1) as f64) as u32
}

fn nvidia() -> Option<Gpu> {
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=utilization.gpu,memory.used,memory.total,temperature.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    parse_nvidia(&String::from_utf8_lossy(&output.stdout))
}

fn parse_nvidia(line: &str) -> Option<Gpu> {
    let mut values = line.lines().next()?.split(',').map(str::trim);
    let percent = values.next()?.parse().ok()?;
    let mut megabytes = || Some(values.next()?.parse::<u64>().ok()? * 1024 * 1024);
    let (memory_used, memory_total) = (megabytes()?, megabytes()?);
    Some(Gpu {
        percent,
        memory_used,
        memory_total,
        // Some drivers give decimals.
        temperature: values
            .next()
            .and_then(|degrees| degrees.parse::<f64>().ok())
            .map(|degrees| degrees as u8),
    })
}

fn amd() -> Option<Gpu> {
    fs::read_dir("/sys/class/drm")
        .ok()?
        .flatten()
        .find_map(|card| {
            let device = card.path().join("device");
            let number = |name| {
                fs::read_to_string(device.join(name))
                    .ok()?
                    .trim()
                    .parse::<u64>()
                    .ok()
            };
            Some(Gpu {
                percent: number("gpu_busy_percent")?.min(100) as u8,
                memory_used: number("mem_info_vram_used")?,
                memory_total: number("mem_info_vram_total")?,
                temperature: None,
            })
        })
}

#[cfg(test)]
mod tests {
    use super::{frequency, parse_nvidia};

    #[test]
    fn reads_the_processor_and_the_card() {
        assert_eq!(frequency("cpu MHz : 1000.0\ncpu MHz\t\t: 3000.0\n"), 2000);
        let gpu = parse_nvidia("7, 100, 6144, 41.8\n").unwrap();
        assert_eq!(
            (gpu.percent, gpu.memory_total, gpu.temperature),
            (7, 6144 << 20, Some(41))
        );
        assert!(parse_nvidia("[N/A], 1, 2, 3").is_none());
    }
}
