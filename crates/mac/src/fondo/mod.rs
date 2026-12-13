//! Selector de fondos: estado, carpetas, miniaturas, cambio con fundido,
//! fondo del bloqueo y sincronización con la pestaña nueva de Firefox.

mod images;
mod pantallas;
mod resize;
mod state;
mod wallpaper;

use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use state::{Mode, State};

pub fn run(args: &[String]) -> Result<(), String> {
    let state = State::new()?;
    let cmd = args.first().map(String::as_str).unwrap_or("abrir");
    match cmd {
        "-h" | "--help" | "ayuda" => {
            print_help();
            Ok(())
        }
        "abrir" | "selector" => {
            state.ensure()?;
            let status = Command::new("ags")
                .args(["request", "-i", "typetest", "toggle-fondos"])
                .status()
                .map_err(|e| format!("no pude abrir el selector de TypeTest (ags): {e}"))?;
            if status.success() {
                Ok(())
            } else {
                Err("la shell typetest no respondió a toggle-fondos".to_string())
            }
        }
        "__post" => {
            state.ensure()?;
            if let Some(raw) = args.get(1) {
                if let Ok(img) = images::canonical(raw, &state.home) {
                    if let Ok(_lock) = state.lock() {
                        let _ = wallpaper::bloquear(&state, &img);
                    }
                    wallpaper::firefox_sync(&state.home, &img);
                }
            }
            Ok(())
        }
        "poner" => {
            state.ensure()?;
            let raw = args
                .get(1)
                .ok_or_else(|| "uso: fondo poner IMG [MODO] [PANTALLA]".to_string())?;
            poner(
                &state,
                raw,
                args.get(2).map(String::as_str),
                args.get(3).map(String::as_str),
                true,
            )
        }
        "probar" => {
            state.ensure()?;
            let raw = args
                .get(1)
                .ok_or_else(|| "uso: fondo probar IMG [MODO] [PANTALLA]".to_string())?;
            poner(
                &state,
                raw,
                args.get(2).map(String::as_str),
                args.get(3).map(String::as_str),
                false,
            )
        }
        "restaurar" => {
            state.ensure()?;
            restaurar(&state)
        }
        "aleatorio" => {
            state.ensure()?;
            aleatorio(&state)
        }
        "siguiente" => {
            state.ensure()?;
            vecino(&state, 1)
        }
        "anterior" => {
            state.ensure()?;
            vecino(&state, -1)
        }
        "modo" => {
            state.ensure()?;
            modo(&state, args.get(1).map(String::as_str))
        }
        "subcarpetas" => {
            state.ensure()?;
            subcarpetas(&state, args.get(1).map(String::as_str))
        }
        "bloqueo" => {
            state.ensure()?;
            bloqueo(&state, args.get(1).map(String::as_str))
        }
        "pantallas" => {
            state.ensure()?;
            pantallas_cmd(&state);
            Ok(())
        }
        "pantalla" => {
            state.ensure()?;
            pantalla(&state, args.get(1).map(String::as_str))?;
            Ok(())
        }
        "carpetas" | "carpeta" => {
            state.ensure()?;
            carpetas(&state, &args[1..])
        }
        "lista" => {
            state.ensure()?;
            listar(&state);
            Ok(())
        }
        "estado" => {
            state.ensure()?;
            estado(&state);
            Ok(())
        }
        otro => {
            let p = images::expand(otro, &state.home);
            if p.is_file() && images::is_image(&p) {
                state.ensure()?;
                poner(&state, otro, args.get(1).map(String::as_str), None, true)
            } else {
                Err(format!("orden desconocida: {otro} (fondo ayuda)"))
            }
        }
    }
}

fn poner(
    state: &State,
    raw: &str,
    mode_raw: Option<&str>,
    target: Option<&str>,
    save: bool,
) -> Result<(), String> {
    let img = images::canonical(raw, &state.home)?;
    let mode = match mode_raw {
        Some(m) => Mode::parse(m)
            .ok_or_else(|| format!("modo desconocido: {m} (rellenar, ajustar o centrar)"))?,
        None => state.mode(),
    };
    poner_path(state, &img, mode, target, save)
}

fn poner_path(
    state: &State,
    img: &Path,
    mode: Mode,
    target: Option<&str>,
    save: bool,
) -> Result<(), String> {
    if !img.is_file() {
        return Err(format!("no existe: {}", img.display()));
    }
    if !images::is_image(img) {
        return Err(format!("no es una imagen: {}", img.display()));
    }
    let target = target.filter(|s| !s.is_empty());
    if save {
        let saved = images::to_line(img)
            .ok_or_else(|| "la ruta no se puede guardar (caracteres no válidos)".to_string())?;
        {
            let _lock = state.lock()?;
            wallpaper::apply(state, img, mode, 0.7, target)?;
            state.set("actual", &saved)?;
            state.set("modo", mode.name())?;
            state.set("pantalla", target.unwrap_or(""))?;
        }
        // La shell y el bloqueo leen de aquí el fondo puesto desde la terminal.
        let cache = state.home.join(".cache");
        let _ = std::fs::create_dir_all(&cache)
            .and_then(|()| std::fs::write(cache.join("fondo_current"), saved.trim_end()));
        wallpaper::spawn_post(img);
    } else {
        wallpaper::apply(state, img, mode, 0.25, target)?;
    }
    Ok(())
}

fn restaurar(state: &State) -> Result<(), String> {
    if !state.dir.join("bloqueo.png").is_file() {
        if let Some(inicial) = state.actual().filter(|p| p.is_file()).or_else(|| {
            images::scan(&state.folders(), state.subfolders())
                .into_iter()
                .next()
        }) {
            let _ = wallpaper::bloquear(state, &inicial);
        }
    }
    let img = state
        .actual()
        .filter(|p| p.is_file())
        .or_else(|| {
            images::scan(&state.folders(), state.subfolders())
                .into_iter()
                .next()
        })
        .ok_or_else(|| "no hay ningún fondo guardado ni imágenes en tus carpetas".to_string())?;
    poner_path(
        state,
        &img,
        state.mode(),
        state.get("pantalla").as_deref(),
        true,
    )
}

fn bloqueo(state: &State, raw: Option<&str>) -> Result<(), String> {
    let img = match raw {
        Some(r) => images::canonical(r, &state.home)?,
        None => state
            .actual()
            .filter(|p| p.is_file())
            .ok_or_else(|| "no hay un fondo actual".to_string())?,
    };
    let _lock = state.lock()?;
    wallpaper::bloquear(state, &img)
}

fn modo(state: &State, raw: Option<&str>) -> Result<(), String> {
    match raw {
        None => {
            println!("{}", state.mode().name());
            Ok(())
        }
        Some(m) => {
            let mode = Mode::parse(m)
                .ok_or_else(|| format!("modo desconocido: {m} (rellenar, ajustar o centrar)"))?;
            let _lock = state.lock()?;
            if let Some(actual) = state.actual().filter(|p| p.is_file()) {
                wallpaper::apply(state, &actual, mode, 0.3, state.get("pantalla").as_deref())?;
            }
            state.set("modo", mode.name())
        }
    }
}

fn subcarpetas(state: &State, raw: Option<&str>) -> Result<(), String> {
    match raw {
        None => {
            println!("{}", if state.subfolders() { "si" } else { "no" });
            Ok(())
        }
        Some(v @ ("si" | "no")) => {
            let _lock = state.lock()?;
            state.set("subcarpetas", v)
        }
        Some(_) => Err("uso: fondo subcarpetas si|no".to_string()),
    }
}

fn carpetas(state: &State, rest: &[String]) -> Result<(), String> {
    let sub = rest.first().map(String::as_str).unwrap_or("");
    match sub {
        "" | "lista" => {
            for c in state.folders() {
                println!("{c}");
            }
            Ok(())
        }
        "añadir" | "anadir" | "add" => {
            let raw = rest
                .get(1)
                .ok_or_else(|| "uso: fondo carpetas añadir RUTA".to_string())?;
            let dir = images::canonical(raw, &state.home)?;
            let saved = add_folder(state, &dir)?;
            println!("{saved}");
            Ok(())
        }
        "quitar" | "del" => {
            let raw = rest
                .get(1)
                .ok_or_else(|| "uso: fondo carpetas quitar RUTA".to_string())?;
            let saved = images::expand(raw, &state.home)
                .to_string_lossy()
                .to_string();
            let _lock = state.lock()?;
            let cs: Vec<String> = state
                .folders()
                .into_iter()
                .filter(|c| c != &saved)
                .collect();
            state.set_folders(&cs)
        }
        "elegir" => {
            if !wallpaper::has("zenity") {
                return Err("falta zenity para el diálogo de carpetas".to_string());
            }
            let out = Command::new("zenity")
                .env("GTK_USE_PORTAL", "0")
                .args([
                    "--file-selection",
                    "--directory",
                    "--title=Añadir carpeta de fondos",
                    "--filename",
                ])
                .arg(state.home.join("Pictures"))
                .output()
                .map_err(|e| format!("no pude abrir zenity: {e}"))?;
            if !out.status.success() {
                return Ok(());
            }
            let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if raw.is_empty() {
                return Ok(());
            }
            let dir = images::canonical(&raw, &state.home)?;
            let saved = add_folder(state, &dir)?;
            println!("{saved}");
            Ok(())
        }
        _ => Err("uso: fondo carpetas [añadir RUTA | quitar RUTA | elegir]".to_string()),
    }
}

fn add_folder(state: &State, dir: &Path) -> Result<String, String> {
    if !dir.is_dir() {
        return Err(format!("no es una carpeta: {}", dir.display()));
    }
    let saved = images::to_line(dir)
        .ok_or_else(|| "la ruta no se puede guardar (caracteres no válidos)".to_string())?;
    let _lock = state.lock()?;
    let mut cs = state.folders();
    if !cs.iter().any(|c| c == &saved) {
        cs.push(saved.clone());
        state.set_folders(&cs)?;
    }
    Ok(saved)
}

fn listar(state: &State) {
    for p in images::scan(&state.folders(), state.subfolders()) {
        if let Some(line) = images::to_line(&p) {
            println!("{line}");
        }
    }
}

fn pantallas_cmd(state: &State) {
    for p in crate::fondo::pantallas::activas(&state.home) {
        println!("{}|{}", p.name, p.resolucion());
    }
}

fn pantalla(state: &State, raw: Option<&str>) -> Result<(), String> {
    let nombre = match raw {
        None => {
            println!("{}", state.get("pantalla").unwrap_or_default());
            return Ok(());
        }
        Some("todas" | "all" | "") => String::new(),
        Some(s) => {
            let activas = crate::fondo::pantallas::activas(&state.home);
            if !activas.is_empty() && !activas.iter().any(|p| p.name == s) {
                return Err(format!("no existe la pantalla {s}"));
            }
            s.to_string()
        }
    };
    let _lock = state.lock()?;
    state.set("pantalla", &nombre)
}

fn estado(state: &State) {
    println!("actual={}", state.get("actual").unwrap_or_default());
    println!("pantalla={}", state.get("pantalla").unwrap_or_default());
    println!("modo={}", state.mode().name());
    println!(
        "subcarpetas={}",
        if state.subfolders() { "si" } else { "no" }
    );
    println!(
        "bloqueo={}",
        state.get("bloqueo-origen").unwrap_or_default()
    );
    println!("backend={}", wallpaper::backend());
    for c in state.folders() {
        println!("carpeta={c}");
    }
}

fn aleatorio(state: &State) -> Result<(), String> {
    let todas = images::scan(&state.folders(), state.subfolders());
    if todas.is_empty() {
        return Err("no hay imágenes en tus carpetas".to_string());
    }
    let i = azar(todas.len());
    poner_path(
        state,
        &todas[i],
        state.mode(),
        state.get("pantalla").as_deref(),
        true,
    )
}

fn vecino(state: &State, paso: isize) -> Result<(), String> {
    let todas = images::scan(&state.folders(), state.subfolders());
    if todas.is_empty() {
        return Err("no hay imágenes en tus carpetas".to_string());
    }
    let n = todas.len() as isize;
    let pos = state
        .actual()
        .and_then(|a| todas.iter().position(|p| p == &a))
        .map(|i| i as isize)
        .unwrap_or(if paso > 0 { 0 } else { n - 1 });
    let idx = (pos + paso + n) % n;
    poner_path(
        state,
        &todas[idx as usize],
        state.mode(),
        state.get("pantalla").as_deref(),
        true,
    )
}

fn azar(n: usize) -> usize {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64)
        .unwrap_or(0);
    (nanos ^ (std::process::id() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)) as usize % n
}

fn print_help() {
    println!(
        "fondo — fondos de pantalla: selector visual, carpetas propias, fondo del bloqueo y fundido al cambiar.\n\
\n\
  fondo                        abre el selector (Ctrl+Alt+W)\n\
  fondo poner IMG [MODO]       pone IMG y lo recuerda\n\
  fondo probar IMG [MODO]      lo pone sin guardarlo (vista previa)\n\
  fondo restaurar              vuelve a poner el guardado (lo usa Hyprland al arrancar)\n\
  fondo aleatorio | siguiente | anterior\n\
  fondo modo [rellenar|ajustar|centrar]\n\
  fondo bloqueo [IMG]          usa IMG (o el fondo actual) en hyprlock\n\
  fondo pantallas              lista las pantallas activas y su resolución\n\
  fondo pantalla [NOMBRE|todas] elige la pantalla del fondo\n\
  fondo carpetas               lista las carpetas donde busca\n\
  fondo carpetas añadir RUTA   ·   fondo carpetas quitar RUTA   ·   fondo carpetas elegir\n\
  fondo subcarpetas [si|no]    buscar también dentro de subcarpetas\n\
  fondo lista                  imágenes encontradas, las más nuevas primero\n\
  fondo estado\n\
\n\
Todo se guarda en ~/.local/state/fondos/. Usa awww (fundido) si está instalado; si no, swaybg."
    );
}
