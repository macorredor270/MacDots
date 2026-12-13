mod procs;

use hyprland::data::{Clients, Monitors, Workspace, Workspaces};
use hyprland::event_listener::EventListener;
use hyprland::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use sysinfo::{Components, Disks, Networks, System};

struct MetricsState {
    sys: System,
    disks: Disks,
    networks: Networks,
    components: Components,
    cpu_value: f32,
    temp_value: f32,
    gpu_value: u32,
    mem_pct_value: f32,
    mem_used_value: f64,
    mem_total_value: f64,
    disk_pct_value: f32,
    last_net_text: String,
    last_net_check: Instant,
    active_ws: i32,
    occupied_ws: Vec<i32>,
    ws_windows: BTreeMap<i32, u16>,
    ws_apps: BTreeMap<i32, Vec<String>>,
    vol: u32,
    muted: bool,
    battery_pct: Option<u32>,
    battery_charging: bool,
    last_json: String,
}

/// Lee la batería principal desde `/sys/class/power_supply/BAT*` sin forks.
/// Devuelve `(None, false)` en sobremesas sin batería.
fn read_battery() -> (Option<u32>, bool) {
    let Ok(entries) = std::fs::read_dir("/sys/class/power_supply") else {
        return (None, false);
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_s = name.to_string_lossy();
        if !name_s.starts_with("BAT") {
            continue;
        }
        let path = entry.path();
        if let Ok(cap_s) = std::fs::read_to_string(path.join("capacity")) {
            if let Ok(pct) = cap_s.trim().parse::<u32>() {
                let status = std::fs::read_to_string(path.join("status"))
                    .unwrap_or_default()
                    .trim()
                    .to_lowercase();
                let charging = status == "charging" || status == "full";
                return (Some(pct.min(100)), charging);
            }
        }
    }
    (None, false)
}

fn format_speed(bytes_per_sec: f64) -> String {
    if bytes_per_sec >= 1_073_741_824.0 {
        format!("{:.1} GB/s", bytes_per_sec / 1_073_741_824.0)
    } else if bytes_per_sec >= 1_048_576.0 {
        format!("{:.0} MB/s", bytes_per_sec / 1_048_576.0)
    } else if bytes_per_sec >= 1_024.0 {
        format!("{:.0} KB/s", bytes_per_sec / 1_024.0)
    } else {
        format!("{:.0} B/s", bytes_per_sec)
    }
}

const PA_VOL_NORM: f64 = 65536.0;
const VOL_MIN_DB: f64 = -36.0;

/// Mapea valor PipeWire/PulseAudio (`0..=65536`) a porcentaje perceptual (`0..=100`).
/// Mantiene paridad exacta con `mac vol` y `src/services/state.ts`:
///   - `0`     -> `0%`
///   - `5..100%` <-> `-36.0 dB .. 0.0 dB` (progresivo y audible desde 5%)
fn pa_to_ui_volume(pa: u32) -> u32 {
    if pa == 0 {
        return 0;
    }
    if pa >= 65536 {
        return 100;
    }
    let pa5 = PA_VOL_NORM * 10f64.powf(VOL_MIN_DB / 60.0);
    if (pa as f64) < pa5 {
        return ((pa as f64 / pa5) * 5.0).round().clamp(1.0, 5.0) as u32;
    }
    let db = 60.0 * (pa as f64 / PA_VOL_NORM).log10();
    (100.0 + db * 95.0 / (-VOL_MIN_DB))
        .round()
        .clamp(5.0, 100.0) as u32
}

fn parse_wpctl_output(output: &str) -> (u32, bool) {
    let muted = output.contains("[MUTED]");
    for token in output.split_whitespace() {
        if token == "Volume:" {
            continue;
        }
        if let Ok(v) = token.parse::<f32>() {
            let pa = ((v.clamp(0.0, 1.0) as f64) * PA_VOL_NORM).round() as u32;
            return (pa_to_ui_volume(pa), muted);
        }
    }
    (0, muted)
}

fn parse_pactl_volume(output: &str) -> Option<u32> {
    // Formato pactl: "Volume: front-left: 41943 /  64% / -11.63 dB, ..."
    let mut after_colon = false;
    for token in output.split_whitespace() {
        if token.ends_with(':') {
            after_colon = token != "Volume:";
            continue;
        }
        if after_colon {
            if let Ok(raw) = token.parse::<u32>() {
                return Some(pa_to_ui_volume(raw));
            }
            after_colon = false;
        }
    }
    for token in output.split_whitespace() {
        if let Some(num) = token.strip_suffix('%') {
            if let Ok(v) = num.parse::<u32>() {
                let pa = ((v.min(100) as f64 / 100.0) * PA_VOL_NORM).round() as u32;
                return Some(pa_to_ui_volume(pa));
            }
        }
    }
    None
}

fn read_volume() -> (u32, bool) {
    // Usar pactl (misma API PulseAudio/PipeWire-Pulse que pavucontrol) con fallback a wpctl.
    let vol_out = std::process::Command::new("pactl")
        .env("LC_ALL", "C")
        .args(["get-sink-volume", "@DEFAULT_SINK@"])
        .output();
    if let Ok(out) = vol_out {
        if out.status.success() {
            if let Some(vol) = parse_pactl_volume(&String::from_utf8_lossy(&out.stdout)) {
                let muted = std::process::Command::new("pactl")
                    .env("LC_ALL", "C")
                    .args(["get-sink-mute", "@DEFAULT_SINK@"])
                    .output()
                    .ok()
                    .map(|m| String::from_utf8_lossy(&m.stdout).contains("yes"))
                    .unwrap_or(false);
                return (vol, muted);
            }
        }
    }
    match std::process::Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
    {
        Ok(out) if out.status.success() => {
            parse_wpctl_output(&String::from_utf8_lossy(&out.stdout))
        }
        _ => (0, false),
    }
}

fn read_gpu() -> Option<u32> {
    // NVIDIA vía nvidia-smi.
    if let Ok(out) = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=utilization.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output()
    {
        if out.status.success() {
            if let Ok(v) = String::from_utf8_lossy(&out.stdout).trim().parse::<u32>() {
                return Some(v);
            }
        }
    }
    // AMD/Intel vía DRM.
    for i in 0..4 {
        let path = format!("/sys/class/drm/card{i}/device/gpu_busy_percent");
        if let Ok(s) = std::fs::read_to_string(&path) {
            if let Ok(v) = s.trim().parse::<u32>() {
                return Some(v);
            }
        }
    }
    None
}

fn read_cpu_temp(components: &Components) -> f32 {
    let valid = |t: f32| (10.0..=120.0).contains(&t);
    // Prioridad: Tctl (AMD) > Package (Intel) > cualquier label cpu*-package.
    for needle in ["tctl", "package"] {
        for component in components.iter() {
            if component.label().to_lowercase().contains(needle) {
                let t = component.temperature();
                if valid(t) {
                    return t;
                }
            }
        }
    }
    // Fallback: thermal zones tipadas del kernel.
    if let Ok(entries) = std::fs::read_dir("/sys/class/thermal") {
        let mut zones: Vec<_> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("thermal_zone"))
            })
            .collect();
        zones.sort();
        // Primero las que se autoidentifican como CPU; luego cualquiera válida.
        for want_cpu in [true, false] {
            for zone in &zones {
                let ztype = std::fs::read_to_string(zone.join("type")).unwrap_or_default();
                let is_cpu = ztype.contains("x86_pkg_temp") || ztype.contains("cpu");
                if is_cpu != want_cpu {
                    continue;
                }
                if let Ok(s) = std::fs::read_to_string(zone.join("temp")) {
                    if let Ok(milli) = s.trim().parse::<f32>() {
                        let t = milli / 1000.0;
                        if valid(t) {
                            return t;
                        }
                    }
                }
            }
        }
    }
    0.0
}

fn filter_occupied_workspaces<I: IntoIterator<Item = i32>>(ids: I) -> Vec<i32> {
    ids.into_iter().filter(|id| *id > 0).collect()
}

type WorkspaceSnapshot = (
    Option<i32>,
    Option<Vec<i32>>,
    Option<BTreeMap<i32, u16>>,
    Option<BTreeMap<i32, Vec<String>>>,
);

fn read_workspaces() -> WorkspaceSnapshot {
    let active = Workspace::get_active().ok().map(|w| w.id);
    let mut occupied = None;
    let mut ws_windows = None;
    if let Ok(wss) = Workspaces::get() {
        let mut counts = BTreeMap::new();
        let mut ids = Vec::new();
        for w in wss.iter() {
            if w.id > 0 {
                ids.push(w.id);
                counts.insert(w.id, w.windows);
            }
        }
        occupied = Some(filter_occupied_workspaces(ids));
        ws_windows = Some(counts);
    }
    let ws_apps = Clients::get().ok().map(|clients| {
        let mut map: BTreeMap<i32, Vec<String>> = BTreeMap::new();
        for c in clients.iter() {
            let ws_id = c.workspace.id;
            if ws_id <= 0 {
                continue;
            }
            let cls = c.class.trim();
            if cls.is_empty() {
                continue;
            }
            let entry = map.entry(ws_id).or_default();
            if entry.len() < 4 && !entry.iter().any(|x| x.eq_ignore_ascii_case(cls)) {
                entry.push(cls.to_string());
            }
        }
        map
    });
    (active, occupied, ws_windows, ws_apps)
}

/// Coalesce ráfagas de eventos (Hyprland/PipeWire) en un único snapshot cada ~40 ms.
struct SnapshotNotifier {
    pending: Mutex<bool>,
    cv: Condvar,
}

impl SnapshotNotifier {
    fn new() -> Self {
        Self {
            pending: Mutex::new(false),
            cv: Condvar::new(),
        }
    }

    fn notify(&self) {
        let mut guard = self.pending.lock().unwrap();
        *guard = true;
        self.cv.notify_one();
    }
}

fn emit_snapshot(
    state: &Arc<Mutex<MetricsState>>,
    tick_counter: &Arc<AtomicU64>,
    refresh_hw: bool,
    refresh_ext: bool,
) {
    // Trabajo externo (subprocesos e IPC) ejecutado SOLO en eventos reales o arranque,
    // nunca en el timer de 1 Hz (elimina ~3600 forks/h de wpctl y ~7200 IPCs/h).
    let tick = tick_counter.load(Ordering::Relaxed);
    let vol_ext = if refresh_ext {
        Some(read_volume())
    } else {
        None
    };
    let ws_ext = if refresh_ext {
        Some(read_workspaces())
    } else {
        None
    };
    let gpu_ext = if refresh_hw && tick % 2 == 1 {
        read_gpu()
    } else {
        None
    };

    let mut s = state.lock().unwrap();

    if refresh_hw {
        s.sys.refresh_cpu_usage();
        s.sys.refresh_memory();
        if tick % 10 == 1 {
            s.disks.refresh();
            let (bp, bc) = read_battery();
            s.battery_pct = bp;
            s.battery_charging = bc;
        }
        s.networks.refresh();
        if tick.is_multiple_of(2) {
            s.components.refresh();
            s.temp_value = read_cpu_temp(&s.components);
        }

        s.cpu_value = s.sys.global_cpu_usage();
        if let Some(g) = gpu_ext {
            s.gpu_value = g;
        }
        let total = (s.sys.total_memory() / 1024 / 1024) as f64;
        let used = (s.sys.used_memory() / 1024 / 1024) as f64;
        s.mem_total_value = total / 1024.0;
        s.mem_used_value = used / 1024.0;
        s.mem_pct_value = if total > 0.0 {
            ((used / total) * 100.0) as f32
        } else {
            0.0
        };

        if let Some(disk) = s
            .disks
            .iter()
            .find(|d| d.mount_point() == std::path::Path::new("/"))
        {
            let total_b = disk.total_space() as f64;
            let avail_b = disk.available_space() as f64;
            s.disk_pct_value = if total_b > 0.0 {
                (((total_b - avail_b) / total_b) * 100.0) as f32
            } else {
                0.0
            };
        }

        let elapsed = s.last_net_check.elapsed().as_secs_f64().max(0.05);
        // sysinfo: received() = bytes desde el último refresh. Excluir
        // interfaces virtuales (docker/veth/bridge) para no doble-contar.
        const VIRTUAL_PREFIXES: [&str; 6] = ["docker", "veth", "br-", "virbr", "vmnet", "vboxnet"];
        let rx_bytes: u64 = s
            .networks
            .iter()
            .filter(|(iface, _)| {
                *iface != "lo" && !VIRTUAL_PREFIXES.iter().any(|p| iface.starts_with(p))
            })
            .map(|(_, data)| data.received())
            .sum();
        s.last_net_text = format_speed(rx_bytes as f64 / elapsed);
        s.last_net_check = Instant::now();
    }

    if let Some((v, m)) = vol_ext {
        s.vol = v;
        s.muted = m;
    }
    if let Some((active_ext, occupied_ext, ws_windows_ext, ws_apps_ext)) = ws_ext {
        if let Some(a) = active_ext {
            s.active_ws = a;
        }
        if let Some(o) = occupied_ext {
            s.occupied_ws = o;
        }
        if let Some(w) = ws_windows_ext {
            s.ws_windows = w;
        }
        if let Some(apps) = ws_apps_ext {
            s.ws_apps = apps;
        }
    }

    let out = json!({
        "active_ws": s.active_ws,
        "occupied_ws": s.occupied_ws,
        "ws_windows": s.ws_windows,
        "ws_apps": s.ws_apps,
        "cpu": s.cpu_value as u32,
        "temp": s.temp_value as u32,
        "gpu": s.gpu_value,
        "mem_pct": s.mem_pct_value as u32,
        "mem_used_gb": (s.mem_used_value * 10.0).round() / 10.0,
        "mem_total_gb": s.mem_total_value.round(),
        "disk_pct": s.disk_pct_value as u32,
        "net_text": s.last_net_text,
        "vol": s.vol,
        "muted": s.muted,
        "battery_pct": s.battery_pct,
        "battery_charging": s.battery_charging,
    })
    .to_string();

    if out == s.last_json {
        return;
    }
    s.last_json = out.clone();
    drop(s);

    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    if writeln!(handle, "{}", out).is_err() {
        std::process::exit(0);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.get(1).map(|s| s.as_str()) == Some("--procs") {
        procs::run_procs_stream();
        return;
    }

    // Modo "ws <n|r±k>": en Hyprland 0.57 el dispatcher clásico por socket
    // ("dispatch workspace N") ya no existe; hay que emitir el equivalente
    // Lua hl.dsp.focus(...) vía `hyprctl eval`.
    if args.len() > 2 && args[1] == "ws" {
        let arg = &args[2];
        let lua = if let Ok(n) = arg.parse::<i32>() {
            format!("hl.dispatch(hl.dsp.focus({{ workspace = {n} }}))")
        } else if arg.starts_with('r')
            && arg[1..].starts_with(['+', '-'])
            && arg[2..].chars().all(|c| c.is_ascii_digit())
            && arg.len() > 2
        {
            format!("hl.dispatch(hl.dsp.focus({{ workspace = \"{arg}\" }}))")
        } else {
            eprintln!("shell-core ws: argumento inválido '{arg}' (usa un número o r+n/r-n)");
            std::process::exit(2);
        };
        match std::process::Command::new("hyprctl")
            .args(["eval", &lua])
            .status()
        {
            Ok(status) if status.success() => return,
            Ok(status) => std::process::exit(status.code().unwrap_or(1)),
            Err(e) => {
                eprintln!("shell-core ws: no pude ejecutar hyprctl: {e}");
                std::process::exit(1);
            }
        }
    }

    let mut sys = System::new_all();
    sys.refresh_all();
    let networks = {
        let mut n = Networks::new_with_refreshed_list();
        n.refresh();
        let _ = Monitors::get();
        n
    };
    let disks = Disks::new_with_refreshed_list();
    let components = Components::new_with_refreshed_list();

    let state = Arc::new(Mutex::new(MetricsState {
        sys,
        disks,
        networks,
        components,
        cpu_value: 0.0,
        temp_value: 0.0,
        gpu_value: 0,
        mem_pct_value: 0.0,
        mem_used_value: 0.0,
        mem_total_value: 0.0,
        disk_pct_value: 0.0,
        last_net_text: "0 B/s".to_string(),
        last_net_check: Instant::now(),
        active_ws: 1,
        occupied_ws: vec![],
        ws_windows: BTreeMap::new(),
        ws_apps: BTreeMap::new(),
        vol: 50,
        muted: false,
        battery_pct: read_battery().0,
        battery_charging: read_battery().1,
        last_json: String::new(),
    }));
    let tick_counter = Arc::new(AtomicU64::new(0));
    let notifier = Arc::new(SnapshotNotifier::new());

    // Snapshot inicial inmediato para no mostrar valores por defecto durante 1 s.
    emit_snapshot(&state, &tick_counter, true, true);

    // Hilo emisor coalesced para eventos de Hyprland y PipeWire.
    {
        let state_clone = state.clone();
        let tick_clone = tick_counter.clone();
        let notifier_clone = notifier.clone();
        std::thread::spawn(move || loop {
            {
                let mut guard = notifier_clone.pending.lock().unwrap();
                while !*guard {
                    guard = notifier_clone.cv.wait(guard).unwrap();
                }
            }
            std::thread::sleep(Duration::from_millis(40));
            {
                let mut guard = notifier_clone.pending.lock().unwrap();
                *guard = false;
            }
            emit_snapshot(&state_clone, &tick_clone, false, true);
        });
    }

    // Hilo de timer: 1 Hz solo métricas HW (sin wpctl ni IPC Hyprland).
    {
        let state_clone = state.clone();
        let tick_clone = tick_counter.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(1000));
            tick_clone.fetch_add(1, Ordering::Relaxed);
            emit_snapshot(&state_clone, &tick_clone, true, false);
        });
    }

    // Hilo de suscripción a PulseAudio vía pactl (con PR_SET_PDEATHSIG para no dejar huérfanos).
    {
        let notifier_clone = notifier.clone();
        std::thread::spawn(move || loop {
            let mut cmd = std::process::Command::new("pactl");
            cmd.env("LC_ALL", "C")
                .arg("subscribe")
                .stdout(std::process::Stdio::piped());
            // SAFETY: pre_exec solo invoca prctl(PR_SET_PDEATHSIG) antes de exec.
            unsafe {
                cmd.pre_exec(|| {
                    libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                    Ok(())
                });
            }
            let child = cmd.spawn();
            if let Ok(mut c) = child {
                use std::io::{BufRead, BufReader};
                if let Some(stdout) = c.stdout.take() {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines() {
                        let l = match line {
                            Ok(x) => x,
                            Err(_) => break,
                        };
                        if l.contains(" on sink")
                            || l.contains(" on server")
                            || l.contains(" on source")
                        {
                            notifier_clone.notify();
                        }
                    }
                }
                let _ = c.wait();
            }
            std::thread::sleep(Duration::from_millis(2000));
        });
    }

    let mut event_listener = EventListener::new();
    {
        let n = notifier.clone();
        event_listener.add_workspace_changed_handler(move |_| n.notify());
    }
    {
        let n = notifier.clone();
        event_listener.add_window_opened_handler(move |_| n.notify());
    }
    {
        let n = notifier.clone();
        event_listener.add_window_closed_handler(move |_| n.notify());
    }
    {
        let n = notifier.clone();
        event_listener.add_window_moved_handler(move |_| n.notify());
    }

    if let Err(e) = event_listener.start_listener() {
        eprintln!("FATAL: Hyprland event listener: {:?}", e);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formato_velocidad() {
        assert_eq!(format_speed(512.0), "512 B/s");
        assert_eq!(format_speed(2048.0), "2 KB/s");
        assert_eq!(format_speed(3.0 * 1_048_576.0), "3 MB/s");
        assert_eq!(format_speed(2.5 * 1_073_741_824.0), "2.5 GB/s");
    }

    #[test]
    fn parseo_wpctl() {
        assert_eq!(parse_wpctl_output("Volume: 0.48"), (50, false));
        assert_eq!(parse_wpctl_output("Volume: 0.48 [MUTED]"), (50, true));
        assert_eq!(parse_wpctl_output("Volume: 1.25"), (100, false));
        assert_eq!(parse_wpctl_output("Volume: 0.00"), (0, false));
        assert_eq!(parse_wpctl_output("sin datos"), (0, false));
        assert_eq!(parse_wpctl_output(""), (0, false));
        assert_eq!(parse_wpctl_output("Volume: -0.20 [MUTED]"), (0, true));
    }

    #[test]
    fn parseo_pactl() {
        assert_eq!(
            parse_pactl_volume(
                "Volume: front-left: 41943 /  64% / -11.63 dB,   front-right: 41943 /  64% / -11.63 dB"
            ),
            Some(69)
        );
        assert_eq!(
            parse_pactl_volume("Volume: front-left: 16462 /  25% / -36.00 dB"),
            Some(5)
        );
        assert_eq!(parse_pactl_volume("Volume: mono: 78643 / 120%"), Some(100));
        assert_eq!(parse_pactl_volume("Volume: mono: 0 /   0%"), Some(0));
        assert_eq!(parse_pactl_volume(""), None);
    }

    #[test]
    fn filtra_workspaces_especiales() {
        assert_eq!(
            filter_occupied_workspaces([-99, -1, 0, 1, 3, 10]),
            vec![1, 3, 10]
        );
        assert_eq!(filter_occupied_workspaces([-98, 0]), Vec::<i32>::new());
    }
}
