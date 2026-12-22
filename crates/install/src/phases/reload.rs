//! Aplica lo instalado en la sesión en marcha, sin tener que cerrarla.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use crate::context::{Ctx, which};

fn relanzar_shell(ctx: &Ctx) -> std::io::Result<()> {
    let log_dir = ctx.home.join(".local/state/typetest");
    fs::create_dir_all(&log_dir)?;
    let log = fs::File::create(log_dir.join("shell.log"))?;
    Command::new("setsid")
        .arg(ctx.repo.join("scripts/macdots-shell"))
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .spawn()
        .map(|_| ())
}

fn en_marcha(programa: &str) -> bool {
    Command::new("pgrep")
        .args(["-x", programa])
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn fase_recarga(ctx: &mut Ctx) {
    if ctx.opts.solo.is_some() || std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return;
    }
    ctx.fase("Recarga en vivo");
    // Siempre: quita el error que Hyprland enseña si leyó la configuración
    // mientras se estaba reescribiendo.
    if which("hyprctl").is_some() && ctx.run("hyprctl", &["reload"], false) {
        ctx.ok("Hyprland recargado");
    }
    // Lanzado desde la ventana del actualizador: relanzar la cerraría.
    if std::env::var_os("MACDOTS_GUI").is_some() {
        ctx.nota("la barra se reinicia sola al terminar");
        return;
    }
    // Solo si mako está en marcha: con libastal-notifd avisa la barra y
    // `makoctl reload` fallaría siempre.
    if which("makoctl").is_some() && en_marcha("mako") {
        let _ = ctx.run("makoctl", &["reload"], false);
    }
    if which("ags").is_none() {
        return;
    }
    if ctx.opts.simular {
        ctx.nota("[sim] relanzaría la barra");
        return;
    }
    let _ = Command::new("ags")
        .args(["quit", "-i", "typetest"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    // Con libastal-notifd la barra atiende las notificaciones: mako tiene que
    // soltar el nombre antes de que ella arranque.
    if Path::new("/usr/lib/girepository-1.0/AstalNotifd-0.1.typelib").exists() {
        let _ = Command::new("pkill").args(["-x", "mako"]).status();
    }
    sleep(Duration::from_millis(400));
    match relanzar_shell(ctx) {
        Ok(()) => ctx.ok("barra relanzada"),
        Err(e) => ctx.aviso(&format!("no pude relanzar la barra: {e}")),
    }
}
