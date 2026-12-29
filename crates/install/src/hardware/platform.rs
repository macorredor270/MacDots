//! Qué clase de equipo es: consola con Linux, sistema en un pendrive o disco
//! USB, pantalla táctil y panel táctil. Ante la duda, un PC normal.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::context::Ctx;
use crate::frase;
use crate::phases::packages::{escribir_root, instalar_pacman};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Usb {
    /// Pendrive (medio extraíble).
    Pendrive,
    /// Disco o SSD externo por USB.
    Disco,
    /// Sistema «live» que guarda los cambios en un USB.
    Persistente,
}

/// GPU de la APU (vendedor AMD, 1002). Liverpool/Gladius según libdrm-ps4;
/// 13fb es la «PlayStation 5 APU» de la tabla de amdgpu y 13db/13fc son las
/// que se han visto en consolas reales. La BC-250 (13fe) no es una consola.
pub fn consola_por_gpu(vendedor: &str, dispositivo: &str) -> Option<&'static str> {
    if vendedor != "0x1002" {
        return None;
    }
    match dispositivo {
        "0x9920" | "0x9922" | "0x9923" => Some("PlayStation 4"),
        "0x9924" => Some("PlayStation 4 Pro"),
        "0x13fb" | "0x13fc" | "0x13db" => Some("PlayStation 5"),
        _ => None,
    }
}

pub fn consola() -> Option<&'static str> {
    fs::read_dir("/sys/bus/pci/devices")
        .ok()?
        .flatten()
        .find_map(|e| {
            let leer = |n: &str| fs::read_to_string(e.path().join(n)).unwrap_or_default();
            consola_por_gpu(leer("vendor").trim(), leer("device").trim())
        })
}

/// Medio de un sistema «live» que conserva cambios, según la línea del kernel.
fn live_persistente(cmdline: &str) -> bool {
    cmdline.split_whitespace().any(|p| {
        p.starts_with("cow_device=")
            || p.starts_with("cow_label=")
            || p == "persistence"
            || p == "persistent"
            || p.starts_with("rd.live.overlay=")
    })
}

/// `disco`: (va por USB, es extraíble) del disco de la raíz, o del medio live.
pub fn clasificar(disco: Option<(bool, bool)>, cmdline: &str) -> Option<Usb> {
    match disco {
        Some((true, _)) if live_persistente(cmdline) => Some(Usb::Persistente),
        Some((true, true)) => Some(Usb::Pendrive),
        Some((true, false)) => Some(Usb::Disco),
        _ => None,
    }
}

fn origen_de(punto: &str) -> Option<String> {
    let out = Command::new("findmnt")
        .args(["-no", "SOURCE", punto])
        .output()
        .ok()?;
    let texto = String::from_utf8_lossy(&out.stdout).trim().to_string();
    // btrfs: «/dev/sda2[/@]».
    let dispositivo = texto.split('[').next()?.to_string();
    dispositivo.starts_with("/dev/").then_some(dispositivo)
}

/// Carpeta en /sys del disco que hay debajo de una partición, LUKS o LVM.
fn disco_de(dispositivo: &str) -> Option<PathBuf> {
    let nombre = fs::canonicalize(dispositivo).ok()?;
    let mut sys = fs::canonicalize(Path::new("/sys/class/block").join(nombre.file_name()?)).ok()?;
    for _ in 0..8 {
        let debajo = fs::read_dir(sys.join("slaves"))
            .ok()
            .and_then(|d| d.flatten().next());
        if let Some(e) = debajo {
            sys = fs::canonicalize(e.path()).ok()?;
        } else if sys.join("partition").is_file() {
            sys = sys.parent()?.to_path_buf();
        } else {
            return Some(sys);
        }
    }
    None
}

pub fn usb() -> Option<Usb> {
    let cmdline = fs::read_to_string("/proc/cmdline").unwrap_or_default();
    // En un live la raíz es un overlay: manda el medio del que arrancó.
    let origen = [
        "/run/archiso/bootmnt",
        "/run/live/medium",
        "/run/initramfs/live",
        "/",
    ]
    .iter()
    .find_map(|p| origen_de(p))?;
    let disco = disco_de(&origen)?;
    let por_usb = disco.to_string_lossy().contains("/usb");
    let extraible = fs::read_to_string(disco.join("removable")).is_ok_and(|s| s.trim() == "1");
    clasificar(Some((por_usb, extraible)), &cmdline)
}

/// (pantalla táctil, panel táctil) según udev.
pub fn tactiles(udev: &str) -> (bool, bool) {
    (
        udev.contains("ID_INPUT_TOUCHSCREEN=1"),
        udev.contains("ID_INPUT_TOUCHPAD=1"),
    )
}

/// Ajustes para que un USB dure y no se atasque escribiendo.
fn cuidar_usb(ctx: &mut Ctx) {
    if !ctx.do_sistema {
        return;
    }
    ctx.run("mkdir", &["-p", "/etc/systemd/journald.conf.d"], true);
    escribir_root(
        ctx,
        "/etc/systemd/journald.conf.d/20-macdots-usb.conf",
        "[Journal]\nStorage=volatile\nRuntimeMaxUse=48M\n",
    );
    escribir_root(
        ctx,
        "/etc/sysctl.d/99-macdots-usb.conf",
        "vm.dirty_background_bytes = 16777216\nvm.dirty_bytes = 50331648\n",
    );
    // Para que el mismo USB arranque y se vea bien en otro equipo.
    if ctx.do_paquetes && ctx.es_arch() {
        let todos = [
            "linux-firmware",
            "amd-ucode",
            "intel-ucode",
            "vulkan-radeon",
            "vulkan-intel",
            "intel-media-driver",
        ];
        instalar_pacman(ctx, &todos.map(String::from));
    }
    ctx.ok("ajustes de USB: registro en RAM, escrituras cortas y drivers para otros equipos");
}

pub fn fase_plataforma(ctx: &mut Ctx) {
    if !ctx.quiere("plataforma") {
        return;
    }
    ctx.fase("Equipo y conexiones");
    if let Some(nombre) = ctx.consola {
        ctx.ok(frase!("consola detectada: {nombre}", nombre));
        ctx.nota("no toco arranque, initramfs ni kernel: los pone el cargador de la consola");
    }
    match ctx.usb {
        Some(Usb::Pendrive) => ctx.ok("el sistema corre desde un pendrive"),
        Some(Usb::Disco) => ctx.ok("el sistema corre desde un disco USB"),
        Some(Usb::Persistente) => ctx.ok("sistema live con persistencia en USB"),
        None => ctx.nota("disco interno"),
    }
    if ctx.usb.is_some() {
        cuidar_usb(ctx);
    }

    let udev = Command::new("udevadm")
        .args(["info", "--export-db"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let (pantalla, panel) = tactiles(&udev);
    if pantalla {
        ctx.ok("pantalla táctil: deslizar con tres dedos cambia de escritorio");
    }
    if panel {
        ctx.ok("panel táctil: toque para clic y gestos de tres dedos");
    }

    // Radios bloqueadas por software: Wi-Fi y Bluetooth listos al primer arranque.
    if ctx.do_sistema && crate::context::which("rfkill").is_some() {
        ctx.run("rfkill", &["unblock", "wlan"], true);
        ctx.run("rfkill", &["unblock", "bluetooth"], true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_reconoce_las_consolas_exactas() {
        assert_eq!(
            consola_por_gpu("0x1002", "0x9924"),
            Some("PlayStation 4 Pro")
        );
        assert_eq!(consola_por_gpu("0x1002", "0x13fb"), Some("PlayStation 5"));
        assert_eq!(consola_por_gpu("0x1002", "0x13fe"), None); // BC-250
        assert_eq!(consola_por_gpu("0x1002", "0x73bf"), None);
        assert_eq!(consola_por_gpu("0x10de", "0x9920"), None);
    }

    #[test]
    fn un_disco_interno_nunca_es_usb() {
        assert_eq!(clasificar(Some((false, false)), "cow_label=X"), None);
        assert_eq!(clasificar(Some((false, true)), ""), None); // tarjeta SD
        assert_eq!(clasificar(None, ""), None);
        assert_eq!(
            clasificar(Some((true, true)), "root=UUID=1 rw"),
            Some(Usb::Pendrive)
        );
        assert_eq!(clasificar(Some((true, false)), ""), Some(Usb::Disco));
        assert_eq!(
            clasificar(Some((true, true)), "cow_label=PERSIST"),
            Some(Usb::Persistente)
        );
        assert_eq!(
            clasificar(Some((true, true)), "boot=live persistence"),
            Some(Usb::Persistente)
        );
    }

    #[test]
    fn distingue_tactil_de_panel() {
        assert_eq!(tactiles("E: ID_INPUT_TOUCHPAD=1\n"), (false, true));
        assert_eq!(tactiles("E: ID_INPUT_TOUCHSCREEN=1\n"), (true, false));
        assert_eq!(tactiles(""), (false, false));
    }
}
