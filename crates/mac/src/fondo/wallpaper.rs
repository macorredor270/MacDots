//! Poner el fondo (awww con fundido, o swaybg como reserva), preparar el fondo
//! del bloqueo y sincronizar la pestaña nueva de Firefox.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use super::pantallas::{self, Pantalla};
use super::resize;
use super::state::{Mode, State};

/// Busca un programa ejecutable en PATH.
pub fn which(program: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let cand = dir.join(program);
        if let Ok(md) = fs::metadata(&cand) {
            if md.is_file() && md.permissions().mode() & 0o111 != 0 {
                return Some(cand);
            }
        }
    }
    None
}

pub fn has(program: &str) -> bool {
    which(program).is_some()
}

pub fn backend() -> &'static str {
    if has("awww") {
        "awww"
    } else {
        "swaybg"
    }
}

fn quiet(cmd: &mut Command) -> bool {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn os(s: &str) -> OsString {
    OsString::from(s)
}

/// Arranca un programa en segundo plano. Con `setsid -f` queda fuera de la
/// sesión del proceso que lo llama y sobrevive al cierre de la terminal.
pub fn spawn_detached(program: &str, args: &[OsString]) -> Result<(), String> {
    let mut cmd = if has("setsid") {
        let mut c = Command::new("setsid");
        c.arg("-f").arg(program);
        c
    } else {
        Command::new(program)
    };
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("no pude abrir {program}: {e}"))
}

fn awww_query() -> bool {
    let mut c = Command::new("awww");
    c.arg("query");
    quiet(&mut c)
}

fn awww_daemon() -> bool {
    if awww_query() {
        return true;
    }
    let _ = spawn_detached("awww-daemon", &[]);
    for _ in 0..40 {
        if awww_query() {
            return true;
        }
        sleep(Duration::from_millis(100));
    }
    false
}

fn detect_fps() -> Option<u32> {
    let out = Command::new("hyprctl")
        .args(["monitors", "-j"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let start = text.find("\"refreshRate\"")?;
    let rest = &text[start..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(rest.len());
    let value: f64 = rest[..end].parse().ok()?;
    if value >= 1.0 {
        Some(value.round() as u32)
    } else {
        None
    }
}

fn program_pids(program: &str) -> Vec<u32> {
    let out = match Command::new("pidof").arg(program).output() {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect()
}

fn kill_pids(pids: &[u32]) {
    for pid in pids {
        let _ = Command::new("kill")
            .arg("-TERM")
            .arg(pid.to_string())
            .status();
    }
}

fn destinos(state: &State, target: Option<&str>) -> Result<Vec<Pantalla>, String> {
    let activas = pantallas::activas(&state.home);
    if let Some(name) = target.filter(|s| !s.is_empty()) {
        if activas.is_empty() {
            return Ok(Vec::new());
        }
        if let Some(p) = activas.iter().find(|p| p.name == name) {
            return Ok(vec![p.clone()]);
        }
        return Err(format!(
            "no existe la pantalla «{name}» (activas: {})",
            activas
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    Ok(activas)
}

fn con_bateria() -> bool {
    fs::read_dir("/sys/class/power_supply")
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| {
            fs::read_to_string(e.path().join("status")).is_ok_and(|s| s.trim() == "Discharging")
            // Las baterías de ratón y teclado llevan «scope» Device: no cuentan.
            && fs::read_to_string(e.path().join("scope")).map_or(true, |s| s.trim() != "Device")
        })
}

fn awww_img(
    img: &Path,
    mode: Mode,
    duration: f64,
    output: Option<&str>,
    resized: bool,
) -> Result<(), String> {
    let old_swaybg = program_pids("swaybg");

    let mut args: Vec<OsString> = vec![os("img"), img.as_os_str().to_os_string()];
    if let Some(out) = output {
        args.push(os("--outputs"));
        args.push(os(out));
    }
    args.push(os("--resize"));
    args.push(os(if resized { "no" } else { mode.awww() }));
    args.push(os("--fill-color"));
    args.push(os("101010"));
    args.push(os("--transition-type"));
    // Con batería, cambio directo: el fundido redibuja toda la pantalla.
    args.push(os(if con_bateria() { "none" } else { "fade" }));
    args.push(os("--transition-bezier"));
    args.push(os(".22,1,.36,1"));
    args.push(os("--transition-duration"));
    args.push(os(&format!("{duration:.2}")));
    args.push(os("--transition-fps"));
    args.push(os(&detect_fps().unwrap_or(60).min(60).to_string()));

    let mut last_error = String::new();
    for attempt in 0..20 {
        match Command::new("awww").args(&args).output() {
            Ok(out) if out.status.success() => {
                kill_pids(&old_swaybg);
                return Ok(());
            }
            Ok(out) => {
                last_error = String::from_utf8_lossy(&out.stderr).trim().to_string();
            }
            Err(e) => last_error = e.to_string(),
        }
        if attempt < 19 {
            sleep(Duration::from_millis(500));
        }
    }
    if !last_error.is_empty() {
        Err(format!("awww falló: {last_error}"))
    } else {
        Err("awww falló".to_string())
    }
}

/// Pone la imagen. Si awww falla (monitor aún no listo, daemon caído…) usa
/// swaybg en vez de dejar la pantalla sin fondo.
pub fn apply(
    state: &State,
    img: &Path,
    mode: Mode,
    duration: f64,
    target: Option<&str>,
) -> Result<(), String> {
    let destinos = destinos(state, target)?;

    if has("awww") && awww_daemon() {
        if destinos.is_empty() {
            return awww_img(img, mode, duration, None, false);
        }
        let mut preparadas = Vec::new();
        for p in &destinos {
            let sized = resize::preparar(state, img, mode, p).unwrap_or_else(|e| {
                eprintln!("fondo: {e}; uso el original");
                img.to_path_buf()
            });
            preparadas.push((p.clone(), sized));
        }

        let mut ok = 0usize;
        let mut ultimo_error = String::new();
        for (p, sized) in &preparadas {
            match awww_img(sized, mode, duration, Some(&p.name), true) {
                Ok(()) => ok += 1,
                Err(e) => ultimo_error = e,
            }
        }
        if ok == preparadas.len() {
            kill_pids(&program_pids("swaybg"));
            return Ok(());
        }
        if !ultimo_error.is_empty() {
            eprintln!("fondo: {ultimo_error}; pruebo con swaybg");
        }
    }

    if has("swaybg") {
        let old = program_pids("swaybg");
        if destinos.is_empty() {
            let args = vec![
                os("-m"),
                os(mode.swaybg()),
                os("-c"),
                os("#101010"),
                os("-i"),
                img.as_os_str().to_os_string(),
            ];
            spawn_detached("swaybg", &args)?;
        } else {
            for p in &destinos {
                let sized =
                    resize::preparar(state, img, mode, p).unwrap_or_else(|_| img.to_path_buf());
                let args = vec![
                    os("-m"),
                    os(mode.swaybg()),
                    os("-o"),
                    os(&p.name),
                    os("-c"),
                    os("#101010"),
                    os("-i"),
                    sized.as_os_str().to_os_string(),
                ];
                spawn_detached("swaybg", &args)?;
            }
        }
        sleep(Duration::from_millis(400));
        kill_pids(&old);
        return Ok(());
    }

    Err("no pude poner el fondo: faltan awww y swaybg".to_string())
}

/// Prepara el PNG que usa hyprlock. Si no hay ImageMagick solo acepta PNG.
pub fn bloquear(state: &State, img: &Path) -> Result<(), String> {
    if !img.is_file() {
        return Err(format!("no existe: {}", img.display()));
    }
    let tmp = state
        .dir
        .join(format!(".bloqueo.{}.tmp.png", std::process::id()));

    let result = if has("magick") {
        let mut src = img.as_os_str().to_os_string();
        src.push("[0]");
        let mut dst = OsString::from("png:");
        dst.push(tmp.as_os_str());
        // hyprlock es solo el respaldo del bloqueo: basta 1440p y sin comprimir a fondo.
        let ok = super::resize::suave()
            .args(["-define", "jpeg:size=2560x1440"])
            .arg(src)
            .args(["-auto-orient", "-resize", "2560x1440>"])
            .args(["-define", "png:compression-level=1"])
            .arg(dst)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            Ok(())
        } else {
            Err(format!("no pude convertir {}", img.display()))
        }
    } else if img
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("png"))
        .unwrap_or(false)
    {
        fs::copy(img, &tmp)
            .map(|_| ())
            .map_err(|e| format!("no pude copiar {}: {e}", img.display()))
    } else {
        Err("hyprlock necesita PNG y no está ImageMagick para convertirlo".to_string())
    };

    if let Err(e) = result {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    fs::rename(&tmp, state.dir.join("bloqueo.png")).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("no pude guardar el fondo del bloqueo: {e}")
    })?;
    state.set("bloqueo-origen", &img.to_string_lossy())
}

/// Copia la imagen al fondo personalizado de las pestañas nuevas de Firefox.
/// Se ignoran los perfiles que no tengan ese archivo.
pub fn firefox_sync(home: &Path, img: &Path) {
    let base = home.join(".config/mozilla/firefox");
    let profiles = match fs::read_dir(&base) {
        Ok(r) => r,
        Err(_) => return,
    };
    for profile in profiles.flatten() {
        let library = profile.path().join("wallpaper/library");
        let files = match fs::read_dir(&library) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for file in files.flatten() {
            let name = file.file_name();
            if !name.to_string_lossy().starts_with("v1-custom-") {
                continue;
            }
            let dst = file.path();
            if !dst.is_file() {
                continue;
            }
            let tmp = library.join(format!(
                ".{}.tmp.{}",
                name.to_string_lossy(),
                std::process::id()
            ));
            if fs::copy(img, &tmp).is_ok() {
                let _ = fs::rename(&tmp, &dst);
            } else {
                let _ = fs::remove_file(&tmp);
            }
        }
    }
}

/// Trabajo en segundo plano: fondo del bloqueo y pestaña de Firefox.
/// Se lanza como proceso hijo para no retrasar al selector.
pub fn spawn_post(img: &Path) {
    let exe = match env::current_exe() {
        Ok(p) => p,
        Err(_) => return,
    };
    let _ = Command::new(exe)
        .args(["fondo", "__post"])
        .arg(img)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}
