//! Aplica lo instalado en la sesión en marcha, sin tener que cerrarla.

use std::process::{Command, Stdio};

use crate::context::{Ctx, which};

/// La barra de 1.x y mako, si siguen en marcha: ocuparían las notificaciones.
fn cerrar_anterior() {
    for (programa, args) in [
        ("ags", &["quit", "-i", "typetest"][..]),
        ("pkill", &["-x", "mako"]),
    ] {
        // Falla cuando no hay nada que cerrar, que es lo normal.
        let _ = Command::new(programa)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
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
    if which("quickshell").is_none() {
        return;
    }
    if ctx.opts.simular {
        ctx.nota("[sim] relanzaría la barra");
        return;
    }
    cerrar_anterior();
    let mac = ctx.home.join(".local/bin/mac");
    if ctx.run(&mac.to_string_lossy(), &["shell", "restart"], false) {
        ctx.ok("barra relanzada");
    } else {
        ctx.aviso("no pude relanzar la barra: escribe «mac shell restart»");
    }
}
