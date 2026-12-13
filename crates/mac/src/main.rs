//! MAC — herramientas del escritorio en un solo binario.
//!
//! Se puede llamar como `mac ORDEN` o mediante un enlace con el nombre de la
//! orden (`fondo`, `screenshot`, `bateria`…). Así los atajos de Hyprland y la
//! interfaz de Quickshell no cambian.

mod bateria;
mod claude;
mod fmt;
mod fondo;
mod rofi;
mod screenshot;
mod util;
mod waybar;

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
        "rofi-wifi" => rofi::wifi(),
        "rofi-bluetooth" => rofi::bluetooth(),
        "rofi-clipboard" => rofi::clipboard(),
        "rofi-power" => rofi::power(),
        "fmt-code" => fmt::run(rest),
        "claude-sessions" => claude::run(rest),
        "waybar-net" => waybar::net(),
        "waybar-temp" => waybar::temp(),
        "waybar-gpu" => waybar::gpu(),
        "bateria" | "battery" => bateria::run(rest),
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
        "mac — herramientas del escritorio\n\
\n\
  mac fondo […]            selector de fondos (también como `fondo`)\n\
  mac screenshot region|full   captura al portapapeles\n\
  mac rofi-wifi            conectar una red Wi-Fi\n\
  mac rofi-bluetooth       conectar o desconectar Bluetooth\n\
  mac rofi-clipboard       historial del portapapeles\n\
  mac rofi-power           menú de sesión\n\
  mac fmt-code [--lang X] ARCHIVO   formatea un archivo\n\
  mac claude-sessions [--here|--pick]   Claude Code sessions\n\
  mac waybar-net           network meter for Waybar\n\
  mac waybar-temp          CPU temperature for Waybar\n\
  mac waybar-gpu           GPU usage for Waybar\n\
  mac bateria [--json]     estado de la batería (portátiles)\n\
\n\
Los enlaces con estos nombres se crean al instalar los dotfiles."
    );
}
