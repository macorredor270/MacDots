//! `mac fondo`, also as `fondo`: the same orders as in 1.x, carried out by `macd`.

use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

use macdots_proto::message::{Event, Fit, Request};

use crate::{shell, util};

const HELP: &str = "fondo — fondos de pantalla

  fondo                         abre el selector (Ctrl+Alt+W)
  fondo poner IMG [PANTALLA]    pone IMG y lo recuerda
  fondo restaurar               vuelve a poner el guardado
  fondo aleatorio | siguiente | anterior
  fondo modo [rellenar|ajustar|centrar]
  fondo carpetas [añadir RUTA | quitar RUTA]
  fondo subcarpetas [si|no]
  fondo lista | estado";

pub fn run(args: &[String]) -> Result<(), String> {
    let argument = |index: usize| args.get(index).map(String::as_str);
    match (argument(0).unwrap_or("abrir"), argument(1)) {
        ("-h" | "--help" | "ayuda", _) => println!("{HELP}"),
        ("abrir" | "selector", _) => {
            return shell::call(&["windows", "toggle", "wallpapers"].map(String::from));
        }
        ("poner", Some(image)) => put(&absolute(image)?, argument(2))?,
        ("restaurar", _) => refresh(&Request::RestoreWallpapers)?,
        ("aleatorio", _) => {
            let paths = library()?.paths;
            let index = usize::try_from(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |now| now.subsec_micros()),
            )
            .unwrap_or_default();
            put(pick(&paths, index)?, None)?;
        }
        (direction @ ("siguiente" | "anterior"), _) => {
            let paths = library()?.paths;
            put(
                neighbour(&paths, current()?.as_deref(), direction == "siguiente")?,
                None,
            )?;
        }
        ("modo", None) => println!("{}", name(library()?.fit)),
        ("modo", Some(mode)) => {
            let fit = match mode {
                "rellenar" => Fit::Fill,
                "ajustar" => Fit::Fit,
                "centrar" => Fit::Center,
                _ => {
                    return Err(format!(
                        "modo desconocido: {mode} (rellenar, ajustar o centrar)"
                    ));
                }
            };
            ask(&Request::SetWallpaperFit { fit })?;
        }
        ("subcarpetas", None) => println!("{}", yes(library()?.subfolders)),
        ("subcarpetas", Some(value @ ("si" | "no"))) => {
            ask(&Request::SetWallpaperSubfolders { on: value == "si" })?;
        }
        ("carpetas" | "carpeta", None) => println!("{}", library()?.folders.join("\n")),
        ("carpetas" | "carpeta", Some(action)) => {
            let path = absolute(argument(2).ok_or(HELP)?)?;
            let mut folders = library()?.folders;
            folders.retain(|folder| *folder != path);
            match action {
                "añadir" | "anadir" | "add" => folders.push(path),
                "quitar" | "del" => {}
                _ => return Err(HELP.into()),
            }
            ask(&Request::SetWallpaperFolders { folders })?;
        }
        ("lista", _) => println!("{}", library()?.paths.join("\n")),
        ("estado", _) => {
            let library = library()?;
            println!("actual={}", current()?.unwrap_or_default());
            println!("modo={}", name(library.fit));
            println!("subcarpetas={}", yes(library.subfolders));
            for folder in library.folders {
                println!("carpeta={folder}");
            }
        }
        (image, screen) if Path::new(image).is_file() => put(&absolute(image)?, screen)?,
        (other, _) => return Err(format!("orden desconocida: {other} (fondo ayuda)")),
    }
    Ok(())
}

struct Library {
    folders: Vec<String>,
    paths: Vec<String>,
    subfolders: bool,
    fit: Fit,
}

fn library() -> Result<Library, String> {
    match ask(&Request::GetWallpapers)? {
        Event::Wallpapers {
            folders,
            paths,
            subfolders,
            fit,
        } => Ok(Library {
            folders,
            paths,
            subfolders,
            fit,
        }),
        other => Err(format!("unexpected answer: {other:?}")),
    }
}

fn current() -> Result<Option<String>, String> {
    match ask(&Request::GetPalette)? {
        Event::Palette { wallpaper, .. } => Ok(wallpaper),
        other => Err(format!("unexpected answer: {other:?}")),
    }
}

fn put(path: &str, screen: Option<&str>) -> Result<(), String> {
    refresh(&Request::SetWallpaper {
        path: path.into(),
        screen: screen.map(Into::into),
    })
}

/// The interface, if it is running, does not know what another `macd` has done.
fn refresh(request: &Request) -> Result<(), String> {
    ask(request)?;
    if let Ok(project) = shell::project() {
        let _ = Command::new("quickshell")
            .args(["ipc", "-p"])
            .arg(project.join("quickshell"))
            .args(["call", "wallpapers", "refresh"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    Ok(())
}

/// One request to a `macd` of its own, which ends with it.
fn ask(request: &Request) -> Result<Event, String> {
    let line = serde_json::to_string(request).map_err(|error| error.to_string())?;
    let mut daemon = Command::new(std::env::var_os("MACD_BIN").unwrap_or_else(|| "macd".into()))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("macd: {error}"))?;
    let (Some(mut input), Some(output)) = (daemon.stdin.take(), daemon.stdout.take()) else {
        return Err("macd: no pipes".into());
    };
    writeln!(input, "{line}").map_err(|error| format!("macd: {error}"))?;
    drop(input);
    let answer = BufReader::new(output)
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| serde_json::from_str(&line).ok())
        .find(|event| !matches!(event, Event::Metrics { .. }));
    let _ = daemon.wait();
    match answer {
        Some(Event::Error { message }) => Err(message),
        Some(event) => Ok(event),
        None => Err("macd did not answer".into()),
    }
}

fn absolute(path: &str) -> Result<String, String> {
    let path = match path.strip_prefix("~/") {
        Some(rest) => util::home()?.join(rest),
        None => path.into(),
    };
    let real = path
        .canonicalize()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    real.into_os_string()
        .into_string()
        .map_err(|_| "la ruta tiene caracteres no válidos".into())
}

fn pick(paths: &[String], index: usize) -> Result<&str, String> {
    if paths.is_empty() {
        return Err("no hay imágenes en tus carpetas".into());
    }
    Ok(&paths[index % paths.len()])
}

fn neighbour<'a>(
    paths: &'a [String],
    current: Option<&str>,
    forward: bool,
) -> Result<&'a str, String> {
    let position = paths.iter().position(|path| Some(path.as_str()) == current);
    let index = match (position, forward) {
        (Some(position), true) => position + 1,
        (Some(position), false) => position + paths.len() - 1,
        (None, true) => 0,
        (None, false) => paths.len().saturating_sub(1),
    };
    pick(paths, index)
}

fn name(fit: Fit) -> &'static str {
    match fit {
        Fit::Fill => "rellenar",
        Fit::Fit => "ajustar",
        Fit::Center => "centrar",
    }
}

fn yes(value: bool) -> &'static str {
    if value { "si" } else { "no" }
}

#[cfg(test)]
mod tests {
    use super::neighbour;

    #[test]
    fn goes_round_the_library() {
        let paths = ["a", "b", "c"].map(String::from);
        let step = |current, forward| neighbour(&paths, current, forward).unwrap();
        assert_eq!(step(Some("c"), true), "a");
        assert_eq!(step(Some("a"), false), "c");
        assert_eq!(step(None, true), "a");
        assert!(neighbour(&[], None, true).is_err());
    }
}
