//! Red de seguridad: instantáneas btrfs antes de cada actualización, para volver
//! atrás desde el menú de arranque. No instala un segundo kernel.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::context::{Ctx, command_ok, which};
use crate::frase;
use crate::phases::packages::{escribir_root, instalar_pacman};

const GRUB_DEFAULT: &str = "/etc/default/grub";
const RESCATADOS: &str = "/var/lib/macdots/rescatado";

const CONFIG_SNAPPER: &str = r#"# Generado por MAC: instantáneas solo alrededor de pacman, sin línea temporal.
SUBVOLUME="/"
FSTYPE="btrfs"
ALLOW_GROUPS="wheel"
SYNC_ACL="yes"
NUMBER_CLEANUP="yes"
NUMBER_LIMIT="10"
NUMBER_LIMIT_IMPORTANT="5"
TIMELINE_CREATE="no"
TIMELINE_CLEANUP="yes"
EMPTY_PRE_POST_CLEANUP="yes"
"#;

/// Sistema de archivos de la raíz según `/proc/mounts`.
fn tipo_raiz(mounts: &str) -> Option<&str> {
    mounts
        .lines()
        .filter_map(|l| {
            let mut c = l.split_whitespace().skip(1);
            Some((c.next()?, c.next()?))
        })
        .filter(|(punto, _)| *punto == "/")
        .map(|(_, tipo)| tipo)
        .next_back()
}

fn esta_montado(mounts: &str, punto: &str) -> bool {
    mounts
        .lines()
        .any(|l| l.split_whitespace().nth(1) == Some(punto))
}

/// Añade `root` a SNAPPER_CONFIGS sin perder las configuraciones que ya haya.
fn registrar_config(actual: &str) -> String {
    let mut configs: Vec<&str> = actual
        .lines()
        .find_map(|l| l.trim().strip_prefix("SNAPPER_CONFIGS="))
        .map(|v| v.trim_matches('"').split_whitespace().collect())
        .unwrap_or_default();
    if !configs.contains(&"root") {
        configs.push("root");
    }
    let linea = format!("SNAPPER_CONFIGS=\"{}\"", configs.join(" "));
    let mut out: Vec<String> = actual
        .lines()
        .filter(|l| !l.trim().starts_with("SNAPPER_CONFIGS="))
        .map(str::to_string)
        .collect();
    out.push(linea);
    out.join("\n") + "\n"
}

pub fn mb_libres(ruta: &str) -> Option<u64> {
    let out = Command::new("df")
        .args(["-BM", "--output=avail", ruta])
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .last()?
        .trim()
        .trim_end_matches('M')
        .parse()
        .ok()
}

/// Devuelve `true` si el menú de GRUB tiene que enterarse: el vigilante es nuevo.
fn instantaneas(ctx: &mut Ctx, grub: bool) -> bool {
    let mounts = fs::read_to_string("/proc/mounts").unwrap_or_default();
    if tipo_raiz(&mounts) != Some("btrfs") {
        ctx.nota("la raíz no es btrfs: no hay instantáneas (no es un error)");
        return false;
    }
    let mut paquetes = vec!["snapper".to_string(), "snap-pac".to_string()];
    if grub {
        paquetes.extend(["grub-btrfs".to_string(), "inotify-tools".to_string()]);
    }
    instalar_pacman(ctx, &paquetes);
    if !ctx.opts.simular && which("snapper").is_none() {
        ctx.fallo("no se instaló snapper: el sistema queda sin instantáneas");
        return false;
    }

    if Path::new("/etc/snapper/configs/root").exists() {
        ctx.ok("snapper ya estaba configurado para la raíz");
    } else if esta_montado(&mounts, "/.snapshots") {
        // Con el subvolumen ya montado `create-config` falla: se escribe a mano.
        escribir_root(ctx, "/etc/snapper/configs/root", CONFIG_SNAPPER);
        let actual = fs::read_to_string("/etc/conf.d/snapper").unwrap_or_default();
        escribir_root(ctx, "/etc/conf.d/snapper", &registrar_config(&actual));
    } else if !ctx.run("snapper", &["-c", "root", "create-config", "/"], true) {
        ctx.fallo("no pude crear la configuración de snapper");
        return false;
    }

    // Ya activo, rehace él solo el menú con cada instantánea.
    let vigilaba = command_ok("systemctl", &["is-enabled", "grub-btrfsd.service"]);
    for unidad in ["snapper-cleanup.timer", "grub-btrfsd.service"] {
        if unidad == "grub-btrfsd.service" && !grub {
            continue;
        }
        if ctx.run("systemctl", &["enable", "--now", unidad], true) {
            ctx.ok(frase!("{unidad} activo", unidad));
        }
    }
    grub && !vigilaba
}

/// Fragmentos que deja `fsck` tras una reparación: ocupan sitio en /boot, que
/// necesita el initramfs. Se apartan, no se borran.
fn es_resto_de_fsck(nombre: &str) -> bool {
    nombre.starts_with("FSCK") && nombre.ends_with(".REC")
}

fn apartar_restos(ctx: &mut Ctx) {
    let restos: Vec<String> = fs::read_dir("/boot")
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| es_resto_de_fsck(n))
        .collect();
    if restos.is_empty() || !ctx.run("install", &["-d", RESCATADOS], true) {
        return;
    }
    for nombre in restos {
        if ctx.run("mv", &["-n", &format!("/boot/{nombre}"), RESCATADOS], true) {
            ctx.ok(frase!(
                "/boot/{nombre} apartado en {RESCATADOS}",
                nombre,
                RESCATADOS
            ));
        }
    }
}

/// Baja la espera del menú solo si sigue en el valor de fábrica (5 s).
fn menu_mas_rapido(actual: &str) -> Option<String> {
    let de_fabrica = actual.lines().any(|l| l.trim() == "GRUB_TIMEOUT=5");
    de_fabrica.then(|| {
        let mut out: Vec<&str> = actual
            .lines()
            .map(|l| {
                if l.trim() == "GRUB_TIMEOUT=5" {
                    "GRUB_TIMEOUT=2"
                } else {
                    l
                }
            })
            .collect();
        out.push("");
        out.join("\n")
    })
}

/// Con Windows o macOS en el menú hace falta tiempo para elegir.
fn hay_otro_sistema(grub_cfg: &str) -> bool {
    grub_cfg.lines().any(|l| {
        let l = l.trim_start().to_lowercase();
        // «(on /dev/…)» es como os-prober marca cualquier otro sistema.
        l.starts_with("menuentry")
            && (l.contains("windows") || l.contains("macos") || l.contains("(on /dev/"))
    })
}

/// Devuelve `true` si ha cambiado los ajustes de GRUB.
fn acortar_menu(ctx: &mut Ctx) -> bool {
    if fs::read_to_string("/boot/grub/grub.cfg").is_ok_and(|c| hay_otro_sistema(&c)) {
        ctx.nota("hay otro sistema en el menú de arranque: dejo la espera como está");
        return false;
    }
    let actual = fs::read_to_string(GRUB_DEFAULT).unwrap_or_default();
    let Some(nuevo) = menu_mas_rapido(&actual) else {
        return false;
    };
    let copia = format!("{GRUB_DEFAULT}.macdots-backup");
    if !ctx.run("cp", &["-n", GRUB_DEFAULT, &copia], true) {
        return false;
    }
    escribir_root(ctx, GRUB_DEFAULT, &nuevo);
    true
}

pub fn fase_estabilidad(ctx: &mut Ctx) {
    // Instantáneas y otro kernel llenan un USB y en consola no aplican.
    if ctx.usb.is_some() || ctx.consola.is_some() {
        return;
    }
    if !ctx.quiere("estabilidad") || !ctx.do_sistema || !ctx.do_paquetes || ctx.es_vm {
        return;
    }
    ctx.fase("Estabilidad");
    let grub = Path::new("/boot/grub").is_dir() && which("grub-mkconfig").is_some();
    apartar_restos(ctx);
    let vigilante_nuevo = instantaneas(ctx, grub);
    if grub {
        // Rehacer el menú tarda: solo si hay algo que contarle.
        if !(acortar_menu(ctx) | vigilante_nuevo) {
            return;
        }
        if ctx.run("grub-mkconfig", &["-o", "/boot/grub/grub.cfg"], true) {
            ctx.ok("menú de arranque actualizado (con las instantáneas)");
        } else {
            ctx.fallo(frase!(
                "no pude regenerar el menú de GRUB: ejecuta {orden}",
                orden = "sudo grub-mkconfig -o /boot/grub/grub.cfg"
            ));
        }
    } else {
        ctx.nota("sin GRUB: las instantáneas se restauran con «snapper rollback» o desde una USB");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_raiz_btrfs_y_punto_montado() {
        let m = "/dev/a / btrfs rw 0 0\n/dev/a /.snapshots btrfs rw 0 0\n";
        assert_eq!(tipo_raiz(m), Some("btrfs"));
        assert!(esta_montado(m, "/.snapshots"));
        assert!(!esta_montado(m, "/home"));
        assert_eq!(tipo_raiz("x / ext4 rw 0 0"), Some("ext4"));
    }

    #[test]
    fn registrar_root_conserva_lo_existente() {
        assert_eq!(registrar_config(""), "SNAPPER_CONFIGS=\"root\"\n");
        assert_eq!(
            registrar_config("# c\nSNAPPER_CONFIGS=\"home\"\n"),
            "# c\nSNAPPER_CONFIGS=\"home root\"\n"
        );
        assert_eq!(
            registrar_config("SNAPPER_CONFIGS=\"root\""),
            "SNAPPER_CONFIGS=\"root\"\n"
        );
    }

    #[test]
    fn solo_toca_la_espera_de_fabrica_y_los_restos_de_fsck() {
        let n = menu_mas_rapido("A=1\nGRUB_TIMEOUT=5\nB=2\n").unwrap();
        assert_eq!(n, "A=1\nGRUB_TIMEOUT=2\nB=2\n");
        assert!(menu_mas_rapido("GRUB_TIMEOUT=10\n").is_none());
        assert!(hay_otro_sistema(
            "menuentry \"macOS (OpenCore)\" --class os {"
        ));
        assert!(hay_otro_sistema("menuentry 'Windows Boot Manager' {"));
        assert!(hay_otro_sistema(
            "menuentry 'Ubuntu 26.04 (on /dev/sda2)' {"
        ));
        assert!(!hay_otro_sistema(
            "menuentry 'CachyOS Linux' {\n  # macos\n"
        ));
        assert!(es_resto_de_fsck("FSCK0000.REC"));
        assert!(!es_resto_de_fsck("vmlinuz-linux"));
    }
}
