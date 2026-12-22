//! Modos de energía: power-profiles-daemon (o tuned-ppd si ya está) en
//! portátiles y sobremesa. El demonio ajusta la CPU (EPP de amd/intel-pstate)
//! y, donde el firmware lo expone, el perfil ACPI que gobierna los ventiladores.

use std::path::Path;

use crate::context::{Ctx, Options};
use crate::phases::packages::instalar_pacman;

/// tuned-ppd ofrece la misma interfaz y choca con power-profiles-daemon.
pub fn hay_tuned() -> bool {
    Path::new("/usr/lib/systemd/system/tuned-ppd.service").exists()
}

/// Nombre del servicio que da `powerprofilesctl`.
pub fn servicio() -> &'static str {
    if hay_tuned() {
        "tuned-ppd.service"
    } else {
        "power-profiles-daemon.service"
    }
}

/// `macdots-install energia instalar`: lo usa Ajustes cuando falta el demonio.
pub fn cli(args: &[String]) -> i32 {
    let mut ctx = match Ctx::new(Options {
        si: true,
        ..Options::default()
    }) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    match args.first().map(String::as_str) {
        Some("instalar") => {
            ctx.log_line("== energia instalar");
            if !hay_tuned() {
                instalar_pacman(
                    &mut ctx,
                    &[
                        "power-profiles-daemon".to_string(),
                        "python-gobject".to_string(),
                    ],
                );
            }
            let ok = ctx.run("systemctl", &["enable", "--now", servicio()], true);
            i32::from(!ok)
        }
        _ => {
            eprintln!("uso: macdots-install energia instalar");
            2
        }
    }
}
