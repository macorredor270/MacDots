//! The `mac` command. It can also be called by the name of an order, through a link
//! (`fondo`, `screenshot`, `rofi-clipboard`, `fmt-code`, `claude-*`).

mod askpass;
mod claude;
mod clean;
mod crashes;
mod format;
mod record;
mod restore;
mod rofi;
mod screenshot;
mod shell;
mod util;
mod volume;
mod wallpaper;

use std::{env, path::Path, process::ExitCode};

const HELP: &str = "mac — herramientas del escritorio MacDots

  mac shell start|stop|restart|lock     la interfaz y el bloqueo
  mac app NOMBRE [página]               settings, wallpapers, tasks, updates, help o chat
  mac fondo […]                         fondos (también como `fondo`)
  mac screenshot region|full|path       captura al portapapeles
  mac grabar | color | anotar           grabar pantalla, cuentagotas, captura anotada
  mac vol up|down|set|mute|get          volumen
  mac rofi-clipboard                    historial del portapapeles
  mac clipboard NÚMERO                  vuelve a copiar una entrada de `cliphist list`
  mac fmt-code [--lang X] ARCHIVO       formatea un archivo
  mac limpiar [--aplicar]               libera espacio (pregunta antes de borrar)
  mac restaurar [original] [--sistema]  vuelve a tu escritorio de antes de MacDots
  mac fallos enviar|estado              informes anónimos de fallos de la interfaz
  mac agents [ID]                       elegir agente (Claude, Codex, Grok…), cuenta y sesión
  mac claude-sessions [--here|--pick]   sesiones (--pick: las de todos los agentes)
  mac claude-home                       lo mismo que `agents`, empezando por Claude Code
  mac claude-chat [--agent ID] [--resume ID] [--login] [--plan] [texto]
  mac claude-statusline                 barra de estado de Claude Code (JSON por stdin)";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("mac: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args: Vec<String> = env::args().collect();
    let called = args
        .first()
        .and_then(|path| Path::new(path).file_name()?.to_str())
        .unwrap_or("mac");
    let order = if called == "mac" {
        args.drain(..args.len().min(2)).nth(1).unwrap_or_default()
    } else {
        let order = called.to_string();
        args.remove(0);
        order
    };
    match order.as_str() {
        "askpass" => askpass::run(args.first().map_or("", String::as_str)),
        "shell" => shell::run(&args),
        "app" => shell::app(&args),
        "fondo" => wallpaper::run(&args),
        "screenshot" => screenshot::run(&args),
        "rofi-clipboard" => rofi::clipboard(),
        "clipboard" => rofi::copy(args.first().ok_or("uso: mac clipboard NÚMERO")?),
        "fmt-code" => format::run(&args),
        "vol" => volume::run(&args),
        "limpiar" => clean::run(&args),
        "restaurar" => restore::run(&args),
        "fallos" => crashes::run(&args),
        "grabar" => record::grabar(),
        "color" => record::color(),
        "anotar" => record::anotar(),
        "claude-sessions" => claude::sessions::run(&args),
        "agents" => claude::home::run(args.first().map(String::as_str)),
        "claude-home" => claude::home::run(Some("claude")),
        "claude-chat" => claude::chat::run(&args),
        "claude-statusline" => claude::status::run(),
        "" | "ayuda" | "help" | "-h" | "--help" => {
            println!("{HELP}");
            Ok(())
        }
        other => Err(format!("orden desconocida: {other} (mac ayuda)")),
    }
}
