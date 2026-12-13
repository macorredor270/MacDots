//! Waybar meters: live network, CPU temperature, and GPU usage.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::util;

fn now_ns() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn route_iface() -> Option<String> {
    let out = Command::new("ip")
        .args(["route", "show", "default"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let toks: Vec<&str> = text.split_whitespace().collect();
    toks.windows(2)
        .find(|w| w[0] == "dev")
        .map(|w| w[1].to_string())
}

fn nmcli_iface() -> Option<String> {
    let out = Command::new("nmcli")
        .args(["-t", "-f", "DEVICE,STATE", "device", "status"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let mut f = line.splitn(2, ':');
        let dev = f.next()?;
        let state = f.next().unwrap_or("");
        if dev != "lo" && state == "connected" {
            return Some(dev.to_string());
        }
    }
    None
}

fn up_iface() -> Option<String> {
    let rd = fs::read_dir("/sys/class/net").ok()?;
    let mut first = None;
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "lo" {
            continue;
        }
        let base = entry.path();
        if fs::read_to_string(base.join("operstate"))
            .map(|s| s.trim() == "up")
            .unwrap_or(false)
        {
            if base.join("wireless").is_dir() {
                return Some(name);
            }
            if first.is_none() {
                first = Some(name);
            }
        }
    }
    first
}

fn iface() -> Option<String> {
    route_iface().or_else(nmcli_iface).or_else(up_iface)
}

fn stats(ifc: &str) -> Option<(u64, u64)> {
    let base = format!("/sys/class/net/{ifc}/statistics");
    let rx = fs::read_to_string(format!("{base}/rx_bytes")).ok()?;
    let tx = fs::read_to_string(format!("{base}/tx_bytes")).ok()?;
    Some((rx.trim().parse().ok()?, tx.trim().parse().ok()?))
}

fn local_ip(ifc: &str) -> Option<String> {
    let out = Command::new("ip")
        .args(["-4", "-o", "addr", "show", ifc])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let toks: Vec<&str> = text.split_whitespace().collect();
    toks.windows(2)
        .find(|w| w[0] == "inet")
        .map(|w| w[1].to_string())
}

fn wifi_info(ifc: &str) -> String {
    if !Path::new(&format!("/sys/class/net/{ifc}/wireless")).is_dir() {
        return String::new();
    }
    if util::has("iw") {
        if let Ok(out) = Command::new("iw")
            .args(["dev", ifc, "link"])
            .stderr(Stdio::null())
            .output()
        {
            if out.status.success() {
                let mut ssid = String::new();
                let mut dbm: Option<i32> = None;
                let mut rate = String::new();
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    let t = line.trim();
                    if let Some(v) = t.strip_prefix("SSID:") {
                        ssid = v.trim().to_string();
                    } else if let Some(v) = t.strip_prefix("signal:") {
                        dbm = v.split_whitespace().next().and_then(|n| n.parse().ok());
                    } else if let Some(v) = t.strip_prefix("tx bitrate:") {
                        rate = v.split_whitespace().next().unwrap_or("").to_string();
                    }
                }
                if let Some(d) = dbm {
                    let p = (2 * (d + 100)).clamp(0, 100);
                    return format!("\n{ssid}  ·  {d} dBm ({p}%)  ·  {rate} Mbit/s");
                }
            }
        }
    }
    if let Ok(out) = util::output(
        "nmcli",
        &[
            "-t",
            "-f",
            "IN-USE,SSID,SIGNAL",
            "device",
            "wifi",
            "list",
            "--rescan",
            "no",
        ],
    ) {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let f = util::split_escaped(line, ':');
                if f.len() >= 3 && f[0] == "*" {
                    return format!("\n{}  ·  {}%", f[1], f[2]);
                }
            }
        }
    }
    String::new()
}

fn human(bytes: u64) -> String {
    let mut b = bytes as f64;
    let units = ["B", "KB", "MB", "GB"];
    let mut i = 0;
    while b >= 1000.0 && i < units.len() - 1 {
        b /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{b:.0} {}/s", units[i])
    } else if b < 10.0 {
        format!("{b:.1} {}/s", units[i])
    } else {
        format!("{b:.0} {}/s", units[i])
    }
}

fn json(text: &str, tooltip: &str, class: &str) {
    println!(
        "{{\"text\":\"{}\",\"tooltip\":\"{}\",\"class\":\"{}\"}}",
        util::json_escape(text),
        util::json_escape(tooltip),
        util::json_escape(class)
    );
    let _ = std::io::stdout().flush();
}

fn sin_red() {
    json("offline", "No network link", "disconnected");
}

pub fn net() -> Result<(), String> {
    let mut prev_if = String::new();
    let mut prev_rx: u64 = 0;
    let mut prev_tx: u64 = 0;
    let mut prev_t: u128 = 0;

    loop {
        let dev = match iface() {
            Some(d) => d,
            None => {
                sin_red();
                prev_if.clear();
                prev_t = 0;
                sleep(Duration::from_secs(2));
                continue;
            }
        };
        let (rx, tx) = stats(&dev).unwrap_or((0, 0));
        let t = now_ns();

        if dev != prev_if || prev_t == 0 {
            let ip4 = local_ip(&dev).unwrap_or_default();
            let sig = wifi_info(&dev);
            let tooltip = format!("{}  ·  {}{}\n↓ 0 B/s    ↑ 0 B/s", dev, ip4, sig);
            json("0 B/s", &tooltip, "idle");
            prev_if = dev;
            prev_rx = rx;
            prev_tx = tx;
            prev_t = t;
            sleep(Duration::from_secs(1));
            continue;
        }

        let dt = t.saturating_sub(prev_t).max(1);
        let down = ((rx.saturating_sub(prev_rx)) as u128 * 1_000_000_000 / dt) as u64;
        let up = ((tx.saturating_sub(prev_tx)) as u128 * 1_000_000_000 / dt) as u64;

        let ip4 = local_ip(&prev_if).unwrap_or_default();
        let sig = wifi_info(&prev_if);
        let class = if down >= 10 * 1024 * 1024 {
            "busy"
        } else if down >= 100 * 1024 {
            "active"
        } else {
            "idle"
        };
        let d = human(down);
        let u = human(up);
        let tooltip = format!("{}  ·  {}{}\n↓ {}    ↑ {}", prev_if, ip4, sig, d, u);
        json(&d, &tooltip, class);

        prev_rx = rx;
        prev_tx = tx;
        prev_t = t;
        sleep(Duration::from_secs(1));
    }
}

fn temperature(path: &Path) -> Option<i32> {
    let raw = fs::read_to_string(path).ok()?;
    let value = raw.trim().parse::<i32>().ok()?;
    if value > 1000 {
        Some(value / 1000)
    } else {
        Some(value)
    }
}

fn hwmon_priority(name: &str) -> Option<usize> {
    let names = [
        "k10temp",
        "coretemp",
        "zenpower",
        "cpu_thermal",
        "x86_pkg_temp",
        "acpitz",
        "amdgpu",
    ];
    names.iter().position(|n| name.eq_ignore_ascii_case(n))
}

pub fn temp() -> Result<(), String> {
    if let Ok(rd) = fs::read_dir("/sys/class/hwmon") {
        let mut best: Option<(usize, i32, String)> = None;
        for entry in rd.flatten() {
            let dir = entry.path();
            let name = fs::read_to_string(dir.join("name"))
                .unwrap_or_default()
                .trim()
                .to_string();
            let Some(priority) = hwmon_priority(&name) else {
                continue;
            };
            if let Ok(files) = fs::read_dir(&dir) {
                for file in files.flatten() {
                    let file_name = file.file_name();
                    let file_name = file_name.to_string_lossy();
                    if !file_name.starts_with("temp") || !file_name.ends_with("_input") {
                        continue;
                    }
                    if let Some(value) = temperature(&file.path()) {
                        let label = fs::read_to_string(
                            file.path()
                                .with_file_name(file_name.replace("_input", "_label")),
                        )
                        .unwrap_or_else(|_| name.clone())
                        .trim()
                        .to_string();
                        let item = (priority, value, label);
                        if best
                            .as_ref()
                            .map(|b| item.0 < b.0 || (item.0 == b.0 && item.1 > b.1))
                            .unwrap_or(true)
                        {
                            best = Some(item);
                        }
                    }
                }
            }
        }
        if let Some((_, value, label)) = best {
            return temp_json(value, &label);
        }
    }

    if let Ok(rd) = fs::read_dir("/sys/class/thermal") {
        for entry in rd.flatten() {
            let dir = entry.path();
            let kind = fs::read_to_string(dir.join("type"))
                .unwrap_or_default()
                .trim()
                .to_string();
            if !["x86_pkg_temp", "acpitz", "cpu-thermal", "cpu_thermal"].contains(&kind.as_str()) {
                continue;
            }
            let path = dir.join("temp");
            if let Some(value) = temperature(&path) {
                return temp_json(value, &kind);
            }
        }
    }

    json("--", "No temperature sensor found", "disconnected");
    Ok(())
}

fn temp_json(value: i32, label: &str) -> Result<(), String> {
    let class = if value >= 85 {
        "critical"
    } else if value >= 75 {
        "warning"
    } else {
        ""
    };
    json(
        &format!("{value}°"),
        &format!("{label}  ·  {value}°C"),
        class,
    );
    Ok(())
}

pub fn gpu() -> Result<(), String> {
    if util::has("nvidia-smi") {
        if let Ok(out) = util::output(
            "nvidia-smi",
            &[
                "--query-gpu=utilization.gpu,temperature.gpu,memory.used,memory.total",
                "--format=csv,noheader,nounits",
            ],
        ) {
            if out.status.success() {
                if let Some(line) = String::from_utf8_lossy(&out.stdout).lines().next() {
                    let f: Vec<&str> = line.split(',').map(str::trim).collect();
                    if f.len() >= 4 {
                        if let (Ok(u), Ok(m), Ok(total)) = (
                            f[0].parse::<u32>(),
                            f[2].parse::<u64>(),
                            f[3].parse::<u64>(),
                        ) {
                            // nvidia-smi returns the temperature as a decimal.
                            let temp = f[1].parse::<f64>().ok();
                            let class = temp
                                .map(|t| if t >= 80.0 { "critical" } else { "" })
                                .unwrap_or("");
                            let tooltip = match temp {
                                Some(t) => {
                                    format!("GPU {u}% · {t:.1}°C · VRAM {m}/{total} MiB")
                                }
                                None => format!("GPU {u}% · VRAM {m}/{total} MiB"),
                            };
                            json(&format!("{u}%"), &tooltip, class);
                            return Ok(());
                        }
                    }
                }
            }
        }
    }

    if let Ok(rd) = fs::read_dir("/sys/class/drm") {
        for entry in rd.flatten() {
            if !entry.file_name().to_string_lossy().starts_with("card") {
                continue;
            }
            let p = entry.path().join("device/gpu_busy_percent");
            if let Ok(txt) = fs::read_to_string(&p) {
                if let Ok(v) = txt.trim().parse::<u32>() {
                    json(&format!("{v}%"), &format!("AMD GPU {v}%"), "");
                    return Ok(());
                }
            }
        }
    }

    json(
        "n/a",
        "No compatible GPU for this module (NVIDIA or AMD)",
        "",
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::human;

    #[test]
    fn formats_network_speed() {
        assert_eq!(human(0), "0 B/s");
        assert_eq!(human(1024), "1.0 KB/s");
        assert_eq!(human(10 * 1024 * 1024), "10 MB/s");
    }
}
