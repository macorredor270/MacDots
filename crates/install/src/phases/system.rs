//! Shell, servicios, tema y ajustes de rendimiento del sistema.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::context::{Ctx, command_ok, falta_reiniciar, which};
use crate::frase;

pub fn fase_shell(ctx: &mut Ctx) {
    if !ctx.quiere("shell") {
        return;
    }
    ctx.fase("Shell");
    let Some(zsh) = which("zsh") else {
        ctx.aviso("zsh no está instalado");
        return;
    };
    let user = std::env::var("USER").unwrap_or_else(|_| "usuario".to_string());
    let actual = Command::new("getent")
        .args(["passwd", &user])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .and_then(|l| l.rsplit(':').next().map(str::to_string))
        .unwrap_or_default();
    if actual == zsh.to_string_lossy() {
        ctx.ok("tu shell ya es zsh");
        return;
    }
    if ctx.run("chsh", &["-s", &zsh.to_string_lossy(), &user], true) {
        ctx.ok("shell cambiada a zsh (aplica al volver a iniciar sesión)");
    } else {
        ctx.aviso("no pude cambiar la shell");
    }
}

fn habilitar(ctx: &mut Ctx, unidad: &str) {
    let existe = Command::new("systemctl")
        .args(["list-unit-files", "--no-legend", unidad])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains(unidad))
        .unwrap_or(false);
    if !existe {
        ctx.nota(frase!("{unidad} no existe, lo salto", unidad));
        return;
    }
    if command_ok("systemctl", &["is-enabled", unidad]) {
        ctx.ok(frase!("{unidad} ya habilitado", unidad));
    } else if ctx.run("systemctl", &["enable", unidad], true) {
        ctx.ok(frase!("{unidad} habilitado", unidad));
    }
}

fn uid() -> String {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|t| {
            t.lines().find_map(|l| {
                l.strip_prefix("Uid:")
                    .and_then(|r| r.split_whitespace().next())
                    .map(str::to_string)
            })
        })
        .unwrap_or_else(|| "1000".to_string())
}

pub fn fase_servicios(ctx: &mut Ctx) {
    if !ctx.quiere("servicios") || !ctx.do_sistema {
        return;
    }
    ctx.fase("Servicios");
    if !ctx.systemd_activo() {
        ctx.aviso("systemd no está activo (chroot o shell de emergencia): salto systemctl");
        return;
    }
    habilitar(ctx, "NetworkManager.service");
    habilitar(ctx, "systemd-resolved.service");
    if ctx.tiene_bluetooth {
        habilitar(ctx, "bluetooth.service");
    } else {
        ctx.nota("sin Bluetooth detectado: no habilito el servicio");
    }
    if ctx.tiene_ssd && !ctx.es_vm {
        habilitar(ctx, "fstrim.timer");
    } else {
        ctx.nota("sin SSD físico detectado: no habilito fstrim");
    }
    habilitar(ctx, "paccache.timer");
    indice_de_ordenes(ctx);
    if !ctx.es_vm {
        habilitar(ctx, crate::hardware::power::servicio());
    }
    if ctx.es_surface {
        habilitar(ctx, "iio-sensor-proxy.service");
    }
    if ctx.gpu_hibrida {
        habilitar(ctx, "switcheroo-control.service");
    }
    if let Some(vm) = ctx.vm_tipo.clone() {
        match vm.as_str() {
            "qemu" | "kvm" => habilitar(ctx, "qemu-guest-agent.service"),
            "vmware" => habilitar(ctx, "vmtoolsd.service"),
            "oracle" => habilitar(ctx, "vboxservice.service"),
            _ => {}
        }
    }
    if ctx.gpu_nvidia {
        for unidad in [
            "nvidia-suspend.service",
            "nvidia-hibernate.service",
            "nvidia-resume.service",
        ] {
            habilitar(ctx, unidad);
        }
    }
    if ctx.cpu_intel && !ctx.es_vm {
        habilitar(ctx, "thermald.service");
    }
    if !ctx.es_vm {
        habilitar(ctx, "ananicy-cpp.service");
    }
    habilitar(ctx, "systemd-timesyncd.service");
    if command_ok("systemctl", &["is-enabled", "display-manager.service"]) {
        ctx.ok("ya hay un gestor de inicio de sesión habilitado");
    } else if crate::phases::login::entra_sin_login() {
        ctx.nota("entras sin pantalla de inicio (autologin en tty1): la dejo así");
    } else {
        habilitar(ctx, "sddm.service");
    }

    let bus = std::env::var("XDG_RUNTIME_DIR")
        .map(|d| format!("{d}/bus"))
        .unwrap_or_else(|_| format!("/run/user/{}/bus", uid()));
    if Path::new(&bus).exists() {
        let _ = ctx.run("systemctl", &["--user", "daemon-reload"], false);
        for u in [
            "pipewire.socket",
            "pipewire-pulse.socket",
            "wireplumber.service",
            "filter-chain.service",
        ] {
            if command_ok("systemctl", &["--user", "list-unit-files", u]) {
                let _ = ctx.run("systemctl", &["--user", "enable", u], false);
            }
        }
    } else {
        ctx.aviso("no hay sesión de systemd de usuario: PipeWire se activa al entrar");
    }
}

/// Índice para sugerir qué paquete trae una orden que falta.
fn indice_de_ordenes(ctx: &mut Ctx) {
    if which("pkgfile").is_none() {
        return;
    }
    if ctx.run("pkgfile", &["--update"], true) {
        ctx.ok("índice de órdenes actualizado (pkgfile)");
    }
    let _ = ctx.run(
        "systemctl",
        &["enable", "--now", "pkgfile-update.timer"],
        true,
    );
}

pub fn fase_tema(ctx: &mut Ctx) {
    if !ctx.quiere("tema") {
        return;
    }
    ctx.fase("Tema");
    if which("gsettings").is_none()
        || (std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none()
            && std::env::var_os("XDG_RUNTIME_DIR").is_none())
    {
        ctx.aviso("sin gsettings o sin sesión gráfica: el tema se lee de gtk-3.0/gtk-4.0");
        return;
    }
    let s = "org.gnome.desktop.interface";
    let mut completo = true;
    for (clave, valor) in [
        ("color-scheme", "prefer-dark"),
        ("gtk-theme", "adw-gtk3-dark"),
        ("icon-theme", "Adwaita"),
        ("cursor-theme", "Bibata-Modern-Ice"),
        ("font-name", "Inter 11"),
        ("document-font-name", "Inter 11"),
        ("monospace-font-name", "JetBrainsMono Nerd Font 11"),
    ] {
        completo &= ctx.run("gsettings", &["set", s, clave, valor], false);
    }
    completo &= ctx.run(
        "gsettings",
        &[
            "set",
            "org.gnome.desktop.wm.preferences",
            "button-layout",
            "appmenu:close",
        ],
        false,
    );
    if completo {
        ctx.ok("tema oscuro estilo GNOME aplicado (gsettings)");
    } else {
        ctx.aviso("el tema no quedó aplicado del todo (gsettings)");
    }
}

fn instalar_etc(ctx: &mut Ctx, rel: &str) -> bool {
    let from = ctx.repo.join("system").join(rel);
    let to = Path::new("/").join(rel);
    if fs::read(&from).ok() == fs::read(&to).ok() {
        ctx.nota(frase!("ya al día: {to}", to = to.display()));
        return false;
    }
    if ctx.run(
        "install",
        &["-Dm", "644", &from.to_string_lossy(), &to.to_string_lossy()],
        true,
    ) {
        ctx.ok(frase!("instalado: {to}", to = to.display()));
        true
    } else {
        false
    }
}

pub fn fase_sistema(ctx: &mut Ctx) {
    if !ctx.quiere("sistema") || !ctx.do_sistema || !ctx.do_rendimiento {
        return;
    }
    ctx.fase("Ajustes de rendimiento y red");
    let mut recargar = false;

    if command_ok("modinfo", &["tcp_bbr"]) {
        if instalar_etc(ctx, "etc/sysctl.d/99-macdots-performance.conf") {
            let _ = ctx.run("modprobe", &["tcp_bbr"], true);
            let _ = ctx.run("sysctl", &["--system"], true);
        }
    } else if falta_reiniciar() {
        if instalar_etc(ctx, "etc/sysctl.d/99-macdots-performance.conf") {
            ctx.nota("el kernel se ha actualizado: esto se aplica al reiniciar");
        }
    } else {
        ctx.aviso("tu kernel no trae tcp_bbr: salto el ajuste de red");
    }

    if ctx.tiene_wifi {
        instalar_etc(ctx, "etc/NetworkManager/conf.d/99-macdots-wifi.conf");
        crate::hardware::wifi::configurar(ctx);
    } else {
        ctx.nota("sin tarjeta wifi: salto el ajuste de wifi");
    }

    if Path::new("/usr/lib/systemd/system-generators/systemd-zram-generator").exists()
        && !Path::new("/etc/systemd/zram-generator.conf").exists()
        && !Path::new("/usr/lib/systemd/zram-generator.conf").exists()
    {
        if instalar_etc(ctx, "etc/systemd/zram-generator.conf") {
            instalar_etc(ctx, "etc/sysctl.d/99-macdots-zram.conf");
            recargar = true;
        }
    } else {
        ctx.nota("zram-generator ya configurado por la distro o no instalado");
    }

    if !ctx.es_vm && !ctx.es_portatil && Path::new("/sys/devices/system/cpu/cpu0/cpufreq").is_dir()
    {
        if instalar_etc(ctx, "etc/systemd/system/max-performance.service") {
            recargar = true;
        }
    } else {
        ctx.nota("portátil, VM o sin cpufreq: salto max-performance");
    }

    if !ctx.es_vm
        && Path::new("/usr/bin/scx_lavd").exists()
        && Path::new("/sys/kernel/sched_ext").is_dir()
    {
        if instalar_etc(ctx, "etc/systemd/system/scx-sched.service") {
            recargar = true;
        }
    } else {
        ctx.nota("VM, sin scx_lavd o sin sched_ext: salto scx-sched");
    }

    if recargar && ctx.systemd_activo() {
        let _ = ctx.run("systemctl", &["daemon-reload"], true);
        for u in ["max-performance.service", "scx-sched.service"] {
            if Path::new(&format!("/etc/systemd/system/{u}")).exists() {
                let _ = ctx.run("systemctl", &["enable", "--now", u], true);
            }
        }
    } else if recargar {
        ctx.nota("systemd inactivo: los servicios se activarán al iniciar normalmente");
    }
    ctx.nota("para revertir el servicio: sudo systemctl disable --now max-performance scx-sched");
}
