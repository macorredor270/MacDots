//! Red de seguridad: instantáneas btrfs antes de cada actualización y un kernel
//! LTS de respaldo para poder arrancar si el principal falla.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::ctx::{command_ok, which, Ctx};
use crate::packages::{escribir_root, instalar_pacman};

const GRUB_DEFAULT: &str = "/etc/default/grub";
const RESCATADOS: &str = "/var/lib/macdots/rescatado";

/// Espacio que pide un kernel más su initramfs con módulos NVIDIA.
const BOOT_MINIMO_MB: u64 = 400;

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

/// Paquetes del kernel de respaldo según la distro y la GPU.
fn paquetes_lts(cachyos: bool, nvidia: bool, nvidia_vieja: bool) -> Vec<String> {
    let base = if cachyos {
        "linux-cachyos-lts"
    } else {
        "linux-lts"
    };
    let mut v = vec![base.to_string()];
    if nvidia && nvidia_vieja {
        // Las ramas antiguas solo existen como DKMS: necesitan cabeceras.
        v.push(format!("{base}-headers"));
    } else if nvidia {
        v.push(if cachyos {
            "linux-cachyos-lts-nvidia-open".to_string()
        } else {
            "nvidia-open-lts".to_string()
        });
    }
    v
}

fn hay_kernel_lts() -> bool {
    fs::read_dir("/usr/lib/modules")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| fs::read_to_string(e.path().join("pkgbase")).ok())
        .any(|p| p.trim().ends_with("-lts"))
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

fn instantaneas(ctx: &mut Ctx, grub: bool) {
    let mounts = fs::read_to_string("/proc/mounts").unwrap_or_default();
    if tipo_raiz(&mounts) != Some("btrfs") {
        ctx.nota("la raíz no es btrfs: no hay instantáneas (no es un error)");
        return;
    }
    let mut paquetes = vec!["snapper".to_string(), "snap-pac".to_string()];
    if grub {
        paquetes.extend(["grub-btrfs".to_string(), "inotify-tools".to_string()]);
    }
    instalar_pacman(ctx, &paquetes);
    if !ctx.opts.simular && which("snapper").is_none() {
        ctx.fallo("no se instaló snapper: el sistema queda sin instantáneas");
        return;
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
        return;
    }

    for unidad in ["snapper-cleanup.timer", "grub-btrfsd.service"] {
        if unidad == "grub-btrfsd.service" && !grub {
            continue;
        }
        if ctx.run("systemctl", &["enable", "--now", unidad], true) {
            ctx.ok(&format!("{unidad} activo"));
        }
    }
}

fn kernel_de_respaldo(ctx: &mut Ctx) {
    if hay_kernel_lts() {
        ctx.ok("ya hay un kernel LTS de respaldo");
        return;
    }
    match mb_libres("/boot") {
        Some(mb) if mb >= BOOT_MINIMO_MB => {}
        Some(mb) => {
            ctx.aviso(&format!(
                "/boot solo tiene {mb} MB libres (hacen falta {BOOT_MINIMO_MB}): no instalo el kernel LTS"
            ));
            return;
        }
        None => {
            ctx.aviso("no pude medir /boot: no instalo el kernel LTS");
            return;
        }
    }
    let cachyos = command_ok("pacman", &["-Si", "linux-cachyos-lts"]);
    let paquetes = paquetes_lts(cachyos, ctx.gpu_nvidia, ctx.gpu_vieja);
    instalar_pacman(ctx, &paquetes);
}

/// Fragmentos que deja `fsck` tras una reparación: ocupan sitio que hace falta
/// para el kernel de respaldo. Se apartan, no se borran.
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
            ctx.ok(&format!("/boot/{nombre} apartado en {RESCATADOS}"));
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

fn acortar_menu(ctx: &mut Ctx) {
    let actual = fs::read_to_string(GRUB_DEFAULT).unwrap_or_default();
    if let Some(nuevo) = menu_mas_rapido(&actual) {
        let copia = format!("{GRUB_DEFAULT}.antes-de-macdots");
        if ctx.run("cp", &["-n", GRUB_DEFAULT, &copia], true) {
            escribir_root(ctx, GRUB_DEFAULT, &nuevo);
        }
    }
}

pub fn fase_estabilidad(ctx: &mut Ctx) {
    if !ctx.quiere("estabilidad") || !ctx.do_sistema || !ctx.do_paquetes || ctx.es_vm {
        return;
    }
    ctx.fase("Estabilidad");
    let grub = Path::new("/boot/grub").is_dir() && which("grub-mkconfig").is_some();
    apartar_restos(ctx);
    kernel_de_respaldo(ctx);
    instantaneas(ctx, grub);
    if grub {
        acortar_menu(ctx);
        if ctx.run("grub-mkconfig", &["-o", "/boot/grub/grub.cfg"], true) {
            ctx.ok("menú de arranque actualizado (kernel LTS e instantáneas)");
        } else {
            ctx.fallo("no pude regenerar el menú de GRUB: ejecuta sudo grub-mkconfig -o /boot/grub/grub.cfg");
        }
    } else {
        ctx.nota("sin GRUB: tu gestor de arranque añade el kernel LTS por su cuenta");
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
        assert!(es_resto_de_fsck("FSCK0000.REC"));
        assert!(!es_resto_de_fsck("vmlinuz-linux"));
    }

    #[test]
    fn elige_paquetes_lts() {
        assert_eq!(paquetes_lts(false, false, false), ["linux-lts"]);
        assert_eq!(
            paquetes_lts(true, true, false),
            ["linux-cachyos-lts", "linux-cachyos-lts-nvidia-open"]
        );
        assert_eq!(
            paquetes_lts(false, true, true),
            ["linux-lts", "linux-lts-headers"]
        );
    }
}
