//! MAC — herramientas CLI del escritorio macdots en un solo binario.
//!
//! Se puede llamar como `mac ORDEN` o mediante un enlace con el nombre de la
//! orden (`fondo`, `screenshot`, `rofi-clipboard`, `fmt-code`, `claude-sessions`).

mod captura;
mod claude;
mod fallos;
mod fmt;
mod fondo;
mod limpiar;
mod restaurar;
mod rofi;
mod screenshot;
mod util;
mod vol;

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let invoked = args
        .first()
        .and_then(|a| Path::new(a).file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("mac")
        .to_string();

    let (cmd, rest): (String, &[String]) = if invoked == "mac" {
        match args.get(1) {
            Some(c) => (c.clone(), &args[2..]),
            None => {
                print_help();
                return;
            }
        }
    } else {
        (invoked, &args[1..])
    };

    let result = match cmd.as_str() {
        "fondo" => fondo::run(rest),
        "screenshot" => screenshot::run(rest),
        "rofi-clipboard" => rofi::clipboard(),
        "fmt-code" => fmt::run(rest),
        "claude-sessions" => claude::run(rest),
        "vol" => vol::run(rest),
        "limpiar" => limpiar::run(rest),
        "restaurar" => restaurar::run(rest),
        "fallos" => fallos::run(rest),
        "grabar" => captura::grabar(rest),
        "color" => captura::color(rest),
        "anotar" => captura::anotar(rest),
        "ayuda" | "--help" | "-h" | "help" => {
            print_help();
            Ok(())
        }
        otra => Err(format!("orden desconocida: {otra} (mac ayuda)")),
    };

    if let Err(e) = result {
        eprintln!("mac: {e}");
        std::process::exit(1);
    }
}

fn print_help() {
    println!(
        "mac — herramientas del escritorio macdots\n\
\n\
  mac fondo […]                     gestión de fondos (también como `fondo`)\n\
  mac screenshot region|full        captura al portapapeles\n\
  mac rofi-clipboard                historial del portapapeles\n\
  mac fmt-code [--lang X] ARCHIVO   formatea un archivo\n\
  mac limpiar [--aplicar]           libera espacio (pregunta antes de borrar)\n\
  mac restaurar [original] [--sistema]  vuelve a tu escritorio de antes de MacDots\n\
  mac fallos enviar|estado         informes anónimos de fallos de la shell\n\
  mac grabar | color | anotar       grabar pantalla, cuentagotas, captura anotada\n\
  mac claude-sessions [--here|--pick]   sesiones de Claude Code\n\
\n\
Los enlaces con estos nombres se crean al ejecutar el instalador de macdots."
    );
}
