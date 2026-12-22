//! Verificación final: programas, enlaces, fuentes, Hyprland y Rofi.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::context::{Ctx, command_ok, which};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.is_file() {
            out.push(p);
        }
    }
}

pub fn fase_verificar(ctx: &mut Ctx) {
    if !ctx.quiere("verificar") {
        return;
    }
    ctx.fase("Verificación");
    if ctx.opts.simular {
        ctx.nota("simulación: no verifico archivos que todavía no se han creado");
        return;
    }

    let programas = [
        "hyprland",
        "hyprlock",
        "hypridle",
        "ags",
        "rofi",
        "kitty",
        "mako",
        "swaybg",
        "awww",
        "playerctl",
        "ffmpeg",
        "zenity",
        "magick",
        "grim",
        "slurp",
        "wl-copy",
        "wl-paste",
        "cliphist",
        "notify-send",
        "nmcli",
        "bluetoothctl",
        "starship",
        "fastfetch",
        "zsh",
        "pavucontrol",
    ];
    let faltan: Vec<&str> = programas
        .iter()
        .copied()
        .filter(|p| which(p).is_none())
        .collect();
    if faltan.is_empty() {
        ctx.ok("todos los programas de la sesión están instalados");
    } else {
        ctx.pendiente(&format!("faltan programas: {}", faltan.join(" ")));
    }

    let config = ctx.repo.join("config");
    let mut files = Vec::new();
    walk(&config, &mut files);
    let mut malos = 0;
    for f in files {
        let Ok(rel) = f.strip_prefix(&config) else {
            continue;
        };
        if rel.to_string_lossy() == "mimeapps.list" {
            continue;
        }
        let dst = ctx.home.join(".config").join(rel);
        if !dst.exists() {
            ctx.fallo(&format!("falta {}", dst.display()));
            malos += 1;
        }
    }
    if malos == 0 {
        ctx.ok("todas las configuraciones están en ~/.config");
    }

    let fuentes = Command::new("fc-list")
        .arg(":")
        .arg("family")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    for (nombre, etiqueta) in [
        ("JetBrainsMono Nerd", "JetBrainsMono Nerd Font"),
        ("Inter", "Inter"),
    ] {
        if fuentes.to_lowercase().contains(&nombre.to_lowercase()) {
            ctx.ok(&format!("fuente {etiqueta}"));
        } else {
            ctx.aviso(&format!("falta la fuente {etiqueta}"));
        }
    }

    if ctx.usb.is_some() {
        ctx.ok("USB: la resolución la elige cada pantalla");
    } else if ctx.home.join(".config/hypr/equipo.lua").is_file() {
        ctx.ok("equipo.lua con las pantallas de este PC");
    } else {
        ctx.aviso("falta ~/.config/hypr/equipo.lua: vuelve a ejecutar el instalador");
    }

    // Nada de otro escritorio debe seguir cruzándose con MacDots.
    let cruces = crate::phases::conflicts::pendientes();
    if cruces.is_empty() {
        ctx.ok("ningún programa de otro escritorio se cruza con MacDots");
    } else {
        ctx.aviso(&format!(
            "de otro escritorio: {} (se arregla al reiniciar; si no: mac restaurar o vuelve a instalar)",
            cruces.join(", ")
        ));
    }

    let bin = ctx.home.join(".local/bin/mac");
    if bin.is_file()
        && Command::new(&bin)
            .arg("ayuda")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    {
        ctx.ok("herramientas Rust (MAC) instaladas");
    } else {
        ctx.aviso("falta ~/.local/bin/mac: vuelve a ejecutar el instalador");
    }

    let shell_core = ctx.repo.join("target/release/shell-core");
    if shell_core.is_file() {
        ctx.ok("backend Rust de TypeTest (shell-core) compilado");
    } else {
        ctx.aviso("falta target/release/shell-core: ejecuta `cargo build --release --workspace`");
    }

    if ctx.repo.join("app.tsx").is_file() && ctx.repo.join("node_modules").is_dir() {
        ctx.ok("shell TypeScript de TypeTest (app.tsx + node_modules) lista");
    } else {
        ctx.aviso("faltan dependencias de TypeTest: ejecuta `npm install` en el repositorio");
    }

    if ctx.opts.claude && ctx.repo.join("extras/claude").is_dir() {
        let claude = ctx.home.join(".claude");
        let ok_base = claude.join("settings.json").is_file() && claude.join("CLAUDE.md").is_file();
        let ok_dirs = claude.join("skills").is_dir() && claude.join("agents").is_dir();
        if ok_base && ok_dirs {
            ctx.ok("Claude Code: configuración custom, agentes y skills enlazados");
        } else {
            ctx.aviso("Claude Code: falta enlazar ~/.claude (ejecuta --solo=enlaces)");
        }
    }

    let zshrc = ctx.repo.join("shell/.zshrc");
    if which("zsh").is_none() {
        ctx.aviso("sin zsh: no compruebo la sintaxis de .zshrc");
    } else if command_ok("zsh", &["-n", &zshrc.to_string_lossy()]) {
        ctx.ok(".zshrc sin errores de sintaxis");
    } else {
        ctx.fallo(".zshrc tiene errores de sintaxis");
    }

    let hypr_help = Command::new("Hyprland")
        .arg("--help")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    if hypr_help.contains("--verify-config") {
        let lua = ctx.repo.join("config/hypr/hyprland.lua");
        if command_ok(
            "Hyprland",
            &["--verify-config", "-c", &lua.to_string_lossy()],
        ) {
            ctx.ok("Hyprland acepta hyprland.lua");
        } else {
            ctx.aviso("Hyprland no validó hyprland.lua (puede ser normal fuera de sesión)");
        }
    }

    let rasi = ctx.repo.join("config/rofi/config.rasi");
    if command_ok(
        "rofi",
        &["-config", &rasi.to_string_lossy(), "-dump-config"],
    ) {
        ctx.ok("rofi lee su configuración");
    } else if which("rofi").is_some() {
        ctx.aviso("rofi no pudo leer config.rasi");
    }

    let rotos = crate::phases::links::enlaces_rotos(ctx);
    if rotos.is_empty() {
        ctx.ok("sin enlaces rotos");
    } else {
        ctx.aviso(&format!(
            "{} enlaces rotos (apuntan a otra copia): vuelve a ejecutar el instalador",
            rotos.len()
        ));
    }
}
