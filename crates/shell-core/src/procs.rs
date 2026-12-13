//! Recolector de procesos y recursos estilo `btop` (Linux `/proc`).
//!
//! Se ejecuta únicamente bajo demanda con `shell-core --procs` mientras el
//! Administrador de tareas está abierto, evitando cualquier consumo en reposo.

use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::thread;
use std::time::Duration;

#[derive(Default, Clone, Copy)]
struct CpuTimes {
    total: u64,
    active: u64,
}

#[derive(Default)]
struct MemStats {
    total_mb: f64,
    used_mb: f64,
    cached_mb: f64,
    avail_mb: f64,
    swap_total_mb: f64,
    swap_used_mb: f64,
}

#[derive(Clone)]
struct ProcEntry {
    pid: u32,
    name: String,
    cmd: String,
    user: String,
    state: String,
    threads: u32,
    cpu_pct: f64,
    mem_mb: f64,
}

/// Parsea `/proc/stat` y devuelve `(total, por_nucleo)`.
fn parse_proc_stat(txt: &str) -> (CpuTimes, Vec<CpuTimes>) {
    let mut total = CpuTimes::default();
    let mut cores = Vec::new();
    for line in txt.lines() {
        let mut parts = line.split_whitespace();
        let Some(tag) = parts.next() else { continue };
        if !tag.starts_with("cpu") {
            continue;
        }
        let vals: Vec<u64> = parts.filter_map(|s| s.parse::<u64>().ok()).collect();
        if vals.len() < 4 {
            continue;
        }
        let user = vals[0];
        let nice = vals[1];
        let system = vals[2];
        let idle = vals[3];
        let iowait = *vals.get(4).unwrap_or(&0);
        let irq = *vals.get(5).unwrap_or(&0);
        let softirq = *vals.get(6).unwrap_or(&0);
        let steal = *vals.get(7).unwrap_or(&0);
        let sum = user + nice + system + idle + iowait + irq + softirq + steal;
        let act = sum.saturating_sub(idle + iowait);
        let ct = CpuTimes {
            total: sum,
            active: act,
        };
        if tag == "cpu" {
            total = ct;
        } else {
            cores.push(ct);
        }
    }
    (total, cores)
}

fn cpu_delta_pct(prev: CpuTimes, cur: CpuTimes) -> f64 {
    let dt = cur.total.saturating_sub(prev.total);
    if dt == 0 {
        return 0.0;
    }
    let da = cur.active.saturating_sub(prev.active);
    ((da as f64 / dt as f64) * 100.0).clamp(0.0, 100.0)
}

/// Parsea `/proc/meminfo` al estilo btop (Total, Usada, Caché, Disponible, Swap).
fn parse_meminfo(txt: &str) -> MemStats {
    let mut map: HashMap<&str, u64> = HashMap::new();
    for line in txt.lines() {
        let mut parts = line.split_whitespace();
        if let (Some(k), Some(v)) = (parts.next(), parts.next()) {
            if let Ok(kb) = v.parse::<u64>() {
                map.insert(k.trim_end_matches(':'), kb);
            }
        }
    }
    let total = *map.get("MemTotal").unwrap_or(&0) as f64 / 1024.0;
    let avail = *map.get("MemAvailable").unwrap_or(&0) as f64 / 1024.0;
    let cached =
        (*map.get("Cached").unwrap_or(&0) + *map.get("Buffers").unwrap_or(&0)) as f64 / 1024.0;
    let used = (total - avail).max(0.0);
    let swap_total = *map.get("SwapTotal").unwrap_or(&0) as f64 / 1024.0;
    let swap_free = *map.get("SwapFree").unwrap_or(&0) as f64 / 1024.0;
    MemStats {
        total_mb: total,
        used_mb: used,
        cached_mb: cached,
        avail_mb: avail,
        swap_total_mb: swap_total,
        swap_used_mb: (swap_total - swap_free).max(0.0),
    }
}

fn load_passwd() -> HashMap<u32, String> {
    let mut map = HashMap::new();
    if let Ok(txt) = fs::read_to_string("/etc/passwd") {
        for line in txt.lines() {
            let mut f = line.split(':');
            if let (Some(user), Some(_), Some(uid_s)) = (f.next(), f.next(), f.next()) {
                if let Ok(uid) = uid_s.parse::<u32>() {
                    map.insert(uid, user.to_string());
                }
            }
        }
    }
    map
}

/// Parsea `/proc/[pid]/stat` de forma segura aunque el nombre contenga espacios o paréntesis.
fn parse_pid_stat(txt: &str) -> Option<(String, String, u64, u32, u64)> {
    let open = txt.find('(')?;
    let close = txt.rfind(')')?;
    if close <= open {
        return None;
    }
    let name = txt[open + 1..close].to_string();
    let rest: Vec<&str> = txt[close + 2..].split_whitespace().collect();
    if rest.len() < 22 {
        return None;
    }
    let state = rest[0].to_string();
    let utime: u64 = rest[11].parse().ok()?;
    let stime: u64 = rest[12].parse().ok()?;
    let threads: u32 = rest[17].parse().unwrap_or(1);
    let rss_pages: u64 = rest[21].parse().unwrap_or(0);
    Some((name, state, utime + stime, threads, rss_pages))
}

fn read_uid_from_status(pid_path: &std::path::Path) -> u32 {
    fs::read_to_string(pid_path.join("status"))
        .ok()
        .and_then(|s| {
            s.lines().find_map(|l| {
                l.strip_prefix("Uid:")
                    .and_then(|r| r.split_whitespace().next())
                    .and_then(|n| n.parse::<u32>().ok())
            })
        })
        .unwrap_or(0)
}

fn read_cmdline(pid_path: &std::path::Path, fallback: &str) -> String {
    match fs::read(pid_path.join("cmdline")) {
        Ok(bytes) if !bytes.is_empty() => {
            let s: String = bytes
                .split(|&b| b == 0)
                .filter(|s| !s.is_empty())
                .map(|s| String::from_utf8_lossy(s))
                .collect::<Vec<_>>()
                .join(" ");
            if s.is_empty() {
                fallback.to_string()
            } else {
                s
            }
        }
        _ => fallback.to_string(),
    }
}

pub fn run_procs_stream() {
    let passwd = load_passwd();
    let page_kb = 4.0f64; // 4 KiB estándar en x86_64/aarch64 Linux

    let init_stat = fs::read_to_string("/proc/stat").unwrap_or_default();
    let (mut prev_total, mut prev_cores) = parse_proc_stat(&init_stat);
    let mut prev_proc_ticks: HashMap<u32, u64> = HashMap::new();

    // Semilla inicial para tener deltas limpios desde el primer frame
    if let Ok(rd) = fs::read_dir("/proc") {
        for e in rd.flatten() {
            let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else {
                continue;
            };
            if let Ok(txt) = fs::read_to_string(e.path().join("stat")) {
                if let Some((_, _, ticks, _, _)) = parse_pid_stat(&txt) {
                    prev_proc_ticks.insert(pid, ticks);
                }
            }
        }
    }

    thread::sleep(Duration::from_millis(250));

    loop {
        let stat_txt = fs::read_to_string("/proc/stat").unwrap_or_default();
        let (cur_total, cur_cores) = parse_proc_stat(&stat_txt);
        let total_delta = cur_total.total.saturating_sub(prev_total.total).max(1);
        let ncpus = cur_cores.len().max(1) as f64;

        let cpu_total = cpu_delta_pct(prev_total, cur_total);
        let cores_pct: Vec<u32> = cur_cores
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                let p = prev_cores.get(i).copied().unwrap_or(c);
                cpu_delta_pct(p, c).round() as u32
            })
            .collect();

        let mem_txt = fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let mem = parse_meminfo(&mem_txt);

        let mut next_proc_ticks: HashMap<u32, u64> = HashMap::new();
        let mut procs: Vec<ProcEntry> = Vec::new();

        if let Ok(rd) = fs::read_dir("/proc") {
            for e in rd.flatten() {
                let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else {
                    continue;
                };
                let p = e.path();
                let Ok(txt) = fs::read_to_string(p.join("stat")) else {
                    continue;
                };
                let Some((name, state, ticks, threads, rss_pages)) = parse_pid_stat(&txt) else {
                    continue;
                };
                let prev_t = prev_proc_ticks.get(&pid).copied().unwrap_or(ticks);
                let dt = ticks.saturating_sub(prev_t);
                let cpu_pct = ((dt as f64 / total_delta as f64) * ncpus * 100.0).min(ncpus * 100.0);
                let mem_mb = (rss_pages as f64 * page_kb) / 1024.0;
                next_proc_ticks.insert(pid, ticks);

                // Omitir hilos del kernel sin memoria ni CPU
                if rss_pages == 0 && dt == 0 {
                    continue;
                }
                let uid = read_uid_from_status(&p);
                let user = passwd.get(&uid).cloned().unwrap_or_else(|| uid.to_string());
                let cmd = read_cmdline(&p, &name);
                procs.push(ProcEntry {
                    pid,
                    name,
                    cmd,
                    user,
                    state,
                    threads,
                    cpu_pct,
                    mem_mb,
                });
            }
        }

        prev_total = cur_total;
        prev_cores = cur_cores;
        prev_proc_ticks = next_proc_ticks;

        // Ordenación inicial por CPU descendente y recorte a los 120 más relevantes
        procs.sort_by(|a, b| {
            b.cpu_pct
                .partial_cmp(&a.cpu_pct)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    b.mem_mb
                        .partial_cmp(&a.mem_mb)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        });
        let total_procs = procs.len();
        procs.truncate(120);

        let procs_json: Vec<_> = procs
            .iter()
            .map(|p| {
                json!({
                    "pid": p.pid,
                    "name": p.name,
                    "cmd": p.cmd,
                    "user": p.user,
                    "state": p.state,
                    "threads": p.threads,
                    "cpu": (p.cpu_pct * 10.0).round() / 10.0,
                    "mem_mb": (p.mem_mb * 10.0).round() / 10.0,
                })
            })
            .collect();

        let payload = json!({
            "cpu_total": (cpu_total * 10.0).round() / 10.0,
            "cores": cores_pct,
            "mem_total_mb": mem.total_mb.round(),
            "mem_used_mb": mem.used_mb.round(),
            "mem_cached_mb": mem.cached_mb.round(),
            "mem_avail_mb": mem.avail_mb.round(),
            "swap_total_mb": mem.swap_total_mb.round(),
            "swap_used_mb": mem.swap_used_mb.round(),
            "proc_count": total_procs,
            "procs": procs_json,
        })
        .to_string();

        let stdout = std::io::stdout();
        let mut handle = stdout.lock();
        if writeln!(handle, "{payload}").is_err() {
            break;
        }
        let _ = handle.flush();
        thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_meminfo, parse_pid_stat, parse_proc_stat};

    #[test]
    fn parsea_proc_stat_multicore() {
        let sample =
            "cpu  100 10 50 800 40 0 0 0\ncpu0 50 5 25 400 20 0 0 0\ncpu1 50 5 25 400 20 0 0 0\n";
        let (tot, cores) = parse_proc_stat(sample);
        assert_eq!(tot.total, 1000);
        assert_eq!(tot.active, 160);
        assert_eq!(cores.len(), 2);
    }

    #[test]
    fn parsea_meminfo_btop() {
        let sample = "MemTotal:       16384000 kB\nMemAvailable:   8192000 kB\nBuffers:         512000 kB\nCached:         2048000 kB\nSwapTotal:      4096000 kB\nSwapFree:       3072000 kB\n";
        let m = parse_meminfo(sample);
        assert_eq!(m.total_mb.round() as u64, 16000);
        assert_eq!(m.used_mb.round() as u64, 8000);
        assert_eq!(m.swap_used_mb.round() as u64, 1000);
    }

    #[test]
    fn parsea_pid_stat_con_parentesis_en_nombre() {
        let sample = "1234 (Web Content (1)) S 1 1234 1234 0 -1 4194304 10 0 0 0 120 30 0 0 20 0 12 0 100 0 25600";
        let (name, state, ticks, threads, rss) = parse_pid_stat(sample).expect("parse ok");
        assert_eq!(name, "Web Content (1)");
        assert_eq!(state, "S");
        assert_eq!(ticks, 150);
        assert_eq!(threads, 12);
        assert_eq!(rss, 25600);
    }
}
