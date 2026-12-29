//! Otros escritorios (Omarchy, HyDE, ML4W, end-4…): que MacDots se aplique entero.
//!
//! No se desinstala nada: lo ajeno se aparta (queda en la copia y en
//! `~/.dotfiles-backup-FECHA/`), sus servicios de usuario se desactivan y los
//! notificadores rivales no pueden arrancar solos por D-Bus. `mac restaurar`
//! lo deja todo como estaba.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::context::{Ctx, command_ok};
use crate::frase;
use crate::phases::links::respaldar;

/// (nombre, marca en la carpeta personal).
const SABORES: [(&str, &str); 9] = [
    ("Omarchy", ".local/share/omarchy"),
    ("HyDE", ".local/share/hyde"),
    ("HyDE", ".config/hyde"),
    ("ML4W", ".config/ml4w"),
    ("end-4 (illogical-impulse)", ".config/illogical-impulse"),
    ("JaKooLit", ".config/hypr/UserConfigs"),
    ("Caelestia", ".config/caelestia"),
    ("HyprPanel", ".config/hyprpanel"),
    ("Omarchy", ".config/omarchy"),
];

/// Configuración de barras, lanzadores y demonios que MacDots sustituye.
/// (`waybar`, `hypr`, `quickshell`… los gestionan ya los enlaces.)
const AJENAS: [&str; 22] = [
    ".config/walker",
    ".config/elephant",
    ".config/swaync",
    ".config/dunst",
    ".config/hyprpanel",
    ".config/eww",
    ".config/uwsm",
    ".config/wofi",
    ".config/fuzzel",
    ".config/tofi",
    ".config/anyrun",
    ".config/wlogout",
    ".config/nwg-dock-hyprland",
    ".config/nwg-drawer",
    ".config/swayosd",
    ".config/ironbar",
    ".config/hyde",
    ".config/ml4w",
    ".config/illogical-impulse",
    ".config/caelestia",
    ".config/hyprpaper",
    ".config/swww",
];

/// Servicios de usuario que duplicarían lo que arranca MacDots.
pub const SERVICIOS: [&str; 16] = [
    "waybar.service",
    "mako.service",
    "swaync.service",
    "dunst.service",
    "hyprpanel.service",
    "elephant.service",
    "walker.service",
    "swayosd.service",
    "swayosd-server.service",
    "hypridle.service",
    "hyprpaper.service",
    "swww.service",
    "hyprpolkitagent.service",
    "hyprsunset.service",
    "ags.service",
    "quickshell.service",
];

/// Procesos de otro escritorio que siguen abiertos en esta sesión.
const PROCESOS: [&str; 13] = [
    "waybar",
    "walker",
    "elephant",
    "swaync",
    "dunst",
    "hyprpanel",
    "eww",
    "swayosd-server",
    "hyprpaper",
    "swww-daemon",
    "nwg-dock-hyprland",
    "ironbar",
    "quickshell",
];

/// Lo que se ha hecho, para `mac restaurar` y para la verificación final.
pub fn registro(home: &Path) -> PathBuf {
    home.join(".local/state/dotfiles/conflicts")
}

pub fn sabores(home: &Path) -> Vec<&'static str> {
    let mut v: Vec<&str> = Vec::new();
    for (nombre, marca) in SABORES {
        if home.join(marca).exists() && !v.contains(&nombre) {
            v.push(nombre);
        }
    }
    v
}

fn usuario_activo(unidad: &str) -> bool {
    command_ok("systemctl", &["--user", "is-enabled", "--quiet", unidad])
        || command_ok("systemctl", &["--user", "is-active", "--quiet", unidad])
}

/// ¿Esta entrada de inicio automático lanza algo de otro escritorio?
fn autostart_ajeno(texto: &str) -> bool {
    texto.lines().any(|l| {
        l.strip_prefix("Exec=").is_some_and(|exec| {
            let prog = exec.split_whitespace().next().unwrap_or("");
            let base = prog.rsplit('/').next().unwrap_or(prog);
            PROCESOS.contains(&base)
                || base.starts_with("omarchy")
                || base.starts_with("hyde")
                || base.starts_with("ml4w")
        })
    })
}

/// Servicios D-Bus del sistema que reclaman las notificaciones.
fn notificadores() -> Vec<String> {
    fs::read_dir("/usr/share/dbus-1/services")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            fs::read_to_string(e.path()).is_ok_and(|t| {
                t.lines()
                    .any(|l| l.trim() == "Name=org.freedesktop.Notifications")
            })
        })
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

pub fn fase_conflictos(ctx: &mut Ctx) {
    if !ctx.quiere("conflictos") {
        return;
    }
    ctx.fase("Otros escritorios");
    let encontrados = sabores(&ctx.home);
    if encontrados.is_empty() {
        ctx.ok("no hay otro escritorio instalado encima");
    } else {
        ctx.ok(frase!(
            "detectado {encontrados}: se aparta lo suyo para que se aplique MacDots entero",
            encontrados = encontrados.join(", ")
        ));
    }
    let mut hecho: Vec<String> = Vec::new();

    // 1. Configuración ajena.
    let mut apartadas = 0;
    for rel in AJENAS {
        let p = ctx.home.join(rel);
        if (p.exists() || p.is_symlink()) && respaldar(ctx, &p) {
            apartadas += 1;
            hecho.push(format!("apartado {rel}"));
        }
    }
    // 2. Inicio automático de programas ajenos.
    let autostart = ctx.home.join(".config/autostart");
    for e in fs::read_dir(&autostart).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "desktop")
            && fs::read_to_string(&p).is_ok_and(|t| autostart_ajeno(&t))
            && respaldar(ctx, &p)
        {
            apartadas += 1;
            hecho.push(format!("apartado {}", p.display()));
        }
    }
    if apartadas > 0 {
        ctx.ok(frase!(
            "{apartadas} configuraciones de otro escritorio apartadas (están en la copia)",
            apartadas
        ));
    }

    // 3. Servicios de usuario que se cruzarían.
    let mut parados = Vec::new();
    if ctx.systemd_activo() {
        for u in SERVICIOS {
            if !usuario_activo(u) {
                continue;
            }
            if ctx.opts.simular {
                println!("  [sim] systemctl --user disable --now {u}");
                continue;
            }
            let _ = ctx.run("systemctl", &["--user", "disable", "--now", u], false);
            // Activado para todos los usuarios: solo se puede tapar.
            if command_ok("systemctl", &["--user", "is-enabled", "--quiet", u]) {
                let _ = ctx.run("systemctl", &["--user", "mask", u], false);
                hecho.push(format!("tapado {u}"));
            } else {
                hecho.push(format!("desactivado {u}"));
            }
            parados.push(u);
        }
    }
    if !parados.is_empty() {
        ctx.ok(frase!(
            "servicios de otro escritorio parados: {parados}",
            parados = parados.join(", ")
        ));
    }

    // 4. Notificaciones: siempre las recibe la barra de MacDots.
    let dir = ctx.home.join(".local/share/dbus-1/services");
    let rivales = notificadores();
    if !rivales.is_empty() && !ctx.opts.simular && fs::create_dir_all(&dir).is_ok() {
        for nombre in &rivales {
            let p = dir.join(nombre);
            let contenido = "# MacDots: las notificaciones las muestra su barra.\n\
                             [D-BUS Service]\nName=org.freedesktop.Notifications\nExec=/bin/false\n";
            if fs::read_to_string(&p).is_ok_and(|t| t == contenido) {
                continue;
            }
            if (p.exists() && !respaldar(ctx, &p)) || fs::write(&p, contenido).is_err() {
                ctx.aviso(frase!("no pude anular {nombre}", nombre));
                continue;
            }
            ctx.apuntar(&p);
            hecho.push(format!("anulado dbus {nombre}"));
        }
        ctx.ok("ningún otro programa puede quedarse con las notificaciones");
    }

    // 5. Lo que sigue abierto de la sesión de antes se cierra ya (si no, hasta reiniciar).
    let en_sesion = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some();
    if en_sesion && !ctx.opts.simular {
        let usuario = std::env::var("USER").unwrap_or_default();
        let mut cerrados = Vec::new();
        for p in PROCESOS {
            // quickshell lo puede usar MacDots: solo se cierra si hay otro escritorio.
            if p == "quickshell" && encontrados.is_empty() {
                continue;
            }
            if command_ok("pgrep", &["-u", &usuario, "-x", p])
                && Command::new("pkill")
                    .args(["-u", &usuario, "-x", p])
                    .status()
                    .is_ok_and(|s| s.success())
            {
                cerrados.push(p);
            }
        }
        if !cerrados.is_empty() {
            ctx.ok(frase!(
                "cerrados en esta sesión: {cerrados}",
                cerrados = cerrados.join(", ")
            ));
            hecho.push(format!("cerrados {}", cerrados.join(" ")));
        }
    }

    if !hecho.is_empty() && !ctx.opts.simular {
        let r = registro(&ctx.home);
        let anterior = fs::read_to_string(&r).unwrap_or_default();
        let _ = fs::write(
            &r,
            format!("{anterior}# {}\n{}\n", ctx.stamp, hecho.join("\n")),
        );
    }
}

/// Para la verificación: lo que todavía se cruza con MacDots.
pub fn pendientes() -> Vec<String> {
    let usuario = std::env::var("USER").unwrap_or_default();
    let mut v: Vec<String> = PROCESOS
        .iter()
        .filter(|p| **p != "quickshell" && command_ok("pgrep", &["-u", &usuario, "-x", p]))
        .map(|p| format!("{p} sigue abierto"))
        .collect();
    v.extend(
        SERVICIOS
            .iter()
            .filter(|u| command_ok("systemctl", &["--user", "is-enabled", "--quiet", u]))
            .map(|u| format!("{u} sigue activado")),
    );
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_autostart_ajeno() {
        assert!(autostart_ajeno("[Desktop Entry]\nExec=waybar -c x\n"));
        assert!(autostart_ajeno("[Desktop Entry]\nExec=/usr/bin/swaync\n"));
        assert!(autostart_ajeno(
            "[Desktop Entry]\nExec=omarchy-launch-walker\n"
        ));
        assert!(!autostart_ajeno(
            "[Desktop Entry]\nExec=discord --start-minimized\n"
        ));
    }

    #[test]
    fn detecta_omarchy() {
        let h = std::env::temp_dir().join(format!("macdots-sabor-{}", std::process::id()));
        let _ = fs::remove_dir_all(&h);
        fs::create_dir_all(h.join(".local/share/omarchy")).unwrap();
        fs::create_dir_all(h.join(".config/omarchy")).unwrap();
        assert_eq!(sabores(&h), vec!["Omarchy"]);
        let _ = fs::remove_dir_all(&h);
    }
}
