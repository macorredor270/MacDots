//! The figures of the performance page. Read only while it is open.

use std::{fs, path::Path, process::Command, sync::Mutex, time::Instant};

use macdots_proto::message::{Event, Gpu};

use crate::metrics;

struct Sample {
    taken: Instant,
    /// Read, written, received and sent bytes since boot.
    totals: [u64; 4],
}

static LAST: Mutex<Option<Sample>> = Mutex::new(None);

pub fn event() -> Event {
    sample().unwrap_or_else(|error| Event::Error {
        message: format!("performance: {error}"),
    })
}

fn sample() -> std::io::Result<Event> {
    let (read, written) = disks(&fs::read_to_string("/proc/diskstats")?, |name| {
        // Partitions are not there, and virtual disks would count the same bytes twice.
        Path::new("/sys/block").join(name).join("device").exists()
    });
    let totals = [
        read,
        written,
        metrics::network::received()?,
        metrics::network::sent()?,
    ];
    let taken = Instant::now();
    let mut last = LAST.lock().unwrap_or_else(|broken| broken.into_inner());
    let [disk_read, disk_write, download, upload] = std::array::from_fn(|index| {
        last.as_ref().map_or(0, |last| {
            let seconds = taken.duration_since(last.taken).as_secs_f64().max(0.05);
            (totals[index].saturating_sub(last.totals[index]) as f64 / seconds) as u64
        })
    });
    *last = Some(Sample { taken, totals });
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
        disk_read,
        disk_write,
        download,
        upload,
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

fn disks(diskstats: &str, physical: impl Fn(&str) -> bool) -> (u64, u64) {
    diskstats
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .filter(|fields| fields.len() > 9 && physical(fields[2]))
        .fold((0, 0), |(read, written), fields| {
            // Sectors of 512 bytes, whatever the disk uses.
            let bytes = |index: usize| fields[index].parse::<u64>().unwrap_or(0) * 512;
            (read + bytes(5), written + bytes(9))
        })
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
    use super::{disks, frequency, parse_nvidia};

    #[test]
    fn reads_the_counters() {
        let stats = "259 0 nvme0n1 1 0 10 0 1 0 20 0 0\n259 1 nvme0n1p1 1 0 10 0 1 0 20 0 0\n";
        assert_eq!(disks(stats, |name| name == "nvme0n1"), (5120, 10240));
        assert_eq!(frequency("cpu MHz : 1000.0\ncpu MHz\t\t: 3000.0\n"), 2000);
        let gpu = parse_nvidia("7, 100, 6144, 41.8\n").unwrap();
        assert_eq!(
            (gpu.percent, gpu.memory_total, gpu.temperature),
            (7, 6144 << 20, Some(41))
        );
        assert!(parse_nvidia("[N/A], 1, 2, 3").is_none());
    }
}
