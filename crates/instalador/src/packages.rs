//! Paquetes, AUR, detección de hardware y ajustes de NVIDIA.

use std::collections::HashSet;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::ctx::{epoch, Ctx};

pub fn detectar_hardware(ctx: &mut Ctx) {
    let lspci = Command::new("lspci")
        .arg("-nn")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let gpus: Vec<&str> = lspci
        .lines()
        .filter(|l| l.contains("[0300]") || l.contains("[0302]") || l.contains("[0380]"))
        .collect();
    let nvidia_lines: Vec<&str> = gpus
        .iter()
        .copied()
        .filter(|l| l.contains("[10de:"))
        .collect();
    ctx.gpu_nvidia = !nvidia_lines.is_empty();
    ctx.gpu_amd = gpus.iter().any(|l| l.contains("[1002:"));
    ctx.gpu_intel = gpus.iter().any(|l| l.contains("[8086:"));
    ctx.gpu_hibrida = ctx.gpu_nvidia && (ctx.gpu_intel || ctx.gpu_amd);
    ctx.gpu_vieja = nvidia_lines.iter().any(|l| {
        l.contains("GeForce GTX 6")
            || l.contains("GeForce GTX 7")
            || l.contains("GeForce GTX 9")
            || l.contains("GeForce GTX 10")
            || l.contains("GeForce GT ")
            || l.contains("Quadro K")
            || l.contains("Quadro M")
            || l.contains("Quadro P")
    });
    let cpu = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    ctx.cpu_amd = cpu.contains("AuthenticAMD");
    ctx.cpu_intel = cpu.contains("GenuineIntel");
    let multilib = crate::ctx::multilib_activo();
    ctx.say(&format!(
        "  hardware: GPU nvidia={} amd={} intel={} hibrida={} · CPU amd={} intel={} · surface={} · vm={} · multilib={}",
        ctx.gpu_nvidia as u8,
        ctx.gpu_amd as u8,
        ctx.gpu_intel as u8,
        ctx.gpu_hibrida as u8,
        ctx.cpu_amd as u8,
        ctx.cpu_intel as u8,
        ctx.es_surface as u8,
        ctx.es_vm as u8,
        multilib as u8
    ));
}

pub(crate) fn leer_lista(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next().map(str::to_string))
        .collect()
}

fn salida(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

fn salida_env(program: &str, args: &[&str], clave: &str, valor: &str) -> Option<String> {
    let out = Command::new(program)
        .args(args)
        .env(clave, valor)
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn instalar_pacman(ctx: &mut Ctx, nombres: &[String]) {
    if nombres.is_empty() {
        return;
    }
    let faltan: Vec<String> = salida("pacman", &{
        let mut v = vec!["-T"];
        v.extend(nombres.iter().map(String::as_str));
        v
    })
    .unwrap_or_default()
    .lines()
    .map(str::trim)
    .filter(|l| !l.is_empty())
    .map(str::to_string)
    .collect();
    if faltan.is_empty() {
        ctx.ok(&format!(
            "pacman: los {} paquetes ya están instalados",
            nombres.len()
        ));
        return;
    }
    let disponibles_set: HashSet<String> = salida("pacman", &["-Slq"])
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    if disponibles_set.is_empty() && !ctx.opts.simular {
        ctx.fallo("no pude leer la lista de paquetes de tus repos (pacman -Slq): no instalo nada");
        return;
    }
    let mut disponibles = Vec::new();
    let mut noexiste = Vec::new();
    for p in faltan {
        if disponibles_set.contains(&p) {
            disponibles.push(p);
        } else {
            noexiste.push(p);
        }
    }
    if !noexiste.is_empty() {
        ctx.pendiente(&format!(
            "no existen en tus repos (se omiten): {}",
            noexiste.join(" ")
        ));
    }
    if disponibles.is_empty() {
        return;
    }
    ctx.say(&format!(
        "  instalando {} paquetes: {}",
        disponibles.len(),
        disponibles.join(" ")
    ));
    let mut args: Vec<&str> = vec!["-S", "--needed", "--noconfirm"];
    args.extend(disponibles.iter().map(String::as_str));
    if ctx.run("pacman", &args, true) {
        ctx.ok(&format!(
            "pacman: {} paquetes instalados",
            disponibles.len()
        ));
    } else {
        if ctx.fallo_sistemico() {
            ctx.fallo(&format!("no se instalaron {} paquetes", disponibles.len()));
            return;
        }
        ctx.aviso("falló la instalación en bloque; pruebo uno a uno");
        for p in &disponibles {
            if !ctx.run(
                "pacman",
                &["-S", "--needed", "--noconfirm", p.as_str()],
                true,
            ) {
                ctx.fallo(&format!("no se pudo instalar: {p}"));
            }
        }
    }
}

fn asegurar_paru(ctx: &mut Ctx) -> Option<String> {
    if crate::ctx::which("paru").is_some() {
        ctx.ok("paru ya está instalado");
        return Some("paru".to_string());
    }
    if crate::ctx::which("yay").is_some() {
        ctx.ok("uso yay para el AUR");
        return Some("yay".to_string());
    }
    if ctx.opts.simular {
        ctx.nota("[sim] compilar paru-bin desde el AUR");
        return Some("paru".to_string());
    }
    ctx.say("  paru no está: lo compilo desde el AUR (paru-bin)");
    let tmp = std::env::temp_dir().join(format!("paru-{}", epoch()));
    let clone = tmp.join("paru-bin");
    let clone_s = clone.to_string_lossy().to_string();
    if !ctx.run(
        "git",
        &[
            "clone",
            "-q",
            "https://aur.archlinux.org/paru-bin.git",
            &clone_s,
        ],
        false,
    ) {
        ctx.fallo("no pude clonar paru-bin: salto el AUR");
        ctx.aur = false;
        return None;
    }
    let ok = Command::new("makepkg")
        .current_dir(&clone)
        .args(["-si", "--noconfirm"])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let _ = fs::remove_dir_all(&tmp);
    if ok {
        ctx.ok("paru instalado");
        Some("paru".to_string())
    } else {
        ctx.fallo("no pude instalar paru: salto el AUR");
        ctx.aur = false;
        None
    }
}

fn repo_pkg(nombre: &str) -> bool {
    crate::ctx::command_ok("pacman", &["-Si", nombre])
}

fn nvidia_kepler() -> bool {
    let lspci = salida("lspci", &["-nn"]).unwrap_or_default();
    ["Quadro K", "GTX 6", "GTX 7", "GT 6", "GT 7"]
        .iter()
        .any(|m| lspci.contains(m))
}

/// ¿El paquete instalado ya da el módulo NVIDIA del kernel?
fn provee_modulo_nvidia(paquete: &str) -> bool {
    let info = salida_env("pacman", &["-Qi", paquete], "LC_ALL", "C").unwrap_or_default();
    info.lines()
        .find_map(|l| l.strip_prefix("Provides"))
        .map(|v| v.split_whitespace().any(|x| x == "NVIDIA-MODULE"))
        .unwrap_or(false)
}

fn modulo_nvidia_instalado() -> Option<String> {
    let todos = salida_env("pacman", &["-Qq"], "LC_ALL", "C")?;
    todos
        .lines()
        .filter(|p| p.contains("nvidia"))
        .find(|p| provee_modulo_nvidia(p))
        .map(str::to_string)
}

fn agregar_nvidia(ctx: &mut Ctx, lista: &mut Vec<String>) {
    let (driver, utils, settings, lib32) = if !ctx.gpu_vieja {
        (
            "nvidia-open-dkms",
            "nvidia-utils",
            "nvidia-settings",
            "lib32-nvidia-utils",
        )
    } else if nvidia_kepler() {
        if repo_pkg("nvidia-470xx-dkms") {
            (
                "nvidia-470xx-dkms",
                "nvidia-470xx-utils",
                "nvidia-470xx-settings",
                "lib32-nvidia-470xx-utils",
            )
        } else {
            ctx.aviso("NVIDIA Kepler sin rama 470xx: uso nvidia-dkms si existe");
            (
                "nvidia-dkms",
                "nvidia-utils",
                "nvidia-settings",
                "lib32-nvidia-utils",
            )
        }
    } else if repo_pkg("nvidia-580xx-dkms") {
        (
            "nvidia-580xx-dkms",
            "nvidia-580xx-utils",
            "nvidia-580xx-settings",
            "lib32-nvidia-580xx-utils",
        )
    } else {
        ctx.aviso("NVIDIA antiguo sin rama 580xx: uso nvidia-dkms si existe");
        (
            "nvidia-dkms",
            "nvidia-utils",
            "nvidia-settings",
            "lib32-nvidia-utils",
        )
    };
    let multilib = crate::ctx::multilib_activo();
    if let Some(previo) = modulo_nvidia_instalado() {
        ctx.ok(&format!(
            "NVIDIA: {previo} ya trae el módulo; no instalo otro controlador"
        ));
        for p in [utils, settings, "libva-nvidia-driver", "egl-wayland"] {
            lista.push(p.into());
        }
        if multilib {
            lista.push(lib32.into());
        }
        return;
    }

    for p in [
        driver,
        utils,
        settings,
        "libva-nvidia-driver",
        "egl-wayland",
    ] {
        lista.push(p.into());
    }
    if multilib {
        lista.push(lib32.into());
    }
    if let Ok(rd) = fs::read_dir("/usr/lib/modules") {
        for e in rd.flatten() {
            let pb = e.path().join("pkgbase");
            if let Ok(pkg) = fs::read_to_string(pb) {
                lista.push(format!("{}-headers", pkg.trim()));
            }
        }
    }
}

fn unidad_sistema(nombre: &str) -> bool {
    Path::new(&format!("/usr/lib/systemd/system/{nombre}")).exists()
        || Path::new(&format!("/etc/systemd/system/{nombre}")).exists()
}

fn nvidia_modprobe(con_suspension: bool, con_fbdev: bool) -> String {
    let mut texto = String::from("options nvidia_drm modeset=1");
    if con_fbdev {
        texto.push_str(" fbdev=1");
    }
    texto.push('\n');
    if con_suspension {
        // Solo tiene sentido con las unidades nvidia-suspend/hibernate/resume.
        texto.push_str("options nvidia NVreg_PreserveVideoMemoryAllocations=1\n");
        texto.push_str("options nvidia NVreg_TemporaryFilePath=/var/tmp\n");
    }
    texto
}

fn nvidia_dropin() -> &'static str {
    "if modinfo -k \"$KERNELVERSION\" nvidia_drm &>/dev/null; then\n\
     [[ ${MODULES@a} == *a* ]] || read -ra MODULES <<<\"$MODULES\"\n\
     for _mac_m in nvidia nvidia_modeset nvidia_uvm nvidia_drm; do\n\
         [[ \" ${MODULES[*]} \" == *\" $_mac_m \"* ]] || MODULES+=(\"$_mac_m\")\n\
     done\n\
     unset _mac_m\n\
     fi\n"
}

fn configurar_nvidia(ctx: &mut Ctx) {
    let info = salida("modinfo", &["nvidia_drm"]).unwrap_or_default();
    if !info.contains("modeset") {
        ctx.aviso("nvidia_drm aún no está disponible: reinicia y repite `instalador instalar`");
        ctx.pendiente_reinicio = true;
        return;
    }

    let fbdev = info.contains("fbdev");
    let suspension = unidad_sistema("nvidia-suspend.service");
    let conf = "/etc/modprobe.d/nvidia-dotfiles.conf";
    escribir_root(ctx, conf, &nvidia_modprobe(suspension, fbdev));
    ctx.ok(&format!(
        "NVIDIA: modeset=1{}{}",
        if fbdev { ", fbdev=1" } else { "" },
        if suspension {
            ", VRAM preservada en suspensión"
        } else {
            ""
        }
    ));

    if crate::ctx::which("mkinitcpio").is_some() {
        escribir_root(
            ctx,
            "/etc/mkinitcpio.conf.d/99-mac-nvidia.conf",
            nvidia_dropin(),
        );
        if regenerar_initramfs(ctx) {
            ctx.ok("initramfs regenerado con mkinitcpio (módulos NVIDIA incluidos)");
        } else {
            ctx.aviso("no pude regenerar el initramfs; ejecuta sudo mkinitcpio -P");
            ctx.pendiente_reinicio = true;
        }
    } else if crate::ctx::which("dracut").is_some() {
        if ctx.run("dracut", &["--regenerate-all", "--force"], true) {
            ctx.ok("initramfs regenerado con dracut");
        } else {
            ctx.aviso(
                "no pude regenerar el initramfs; ejecuta sudo dracut --regenerate-all --force",
            );
            ctx.pendiente_reinicio = true;
        }
    } else if crate::ctx::which("booster").is_some() {
        if ctx.run("booster", &["build", "--force"], true) {
            ctx.ok("initramfs regenerado con booster");
        } else {
            ctx.aviso("no pude regenerar el initramfs; ejecuta sudo booster build --force");
            ctx.pendiente_reinicio = true;
        }
    } else {
        ctx.nota("sin mkinitcpio/dracut/booster: no toco el initramfs");
    }
    ctx.nota("reinicia para que NVIDIA arranque con modeset");
}

pub fn fase_paquetes(ctx: &mut Ctx) {
    if !ctx.quiere("paquetes") || !ctx.do_paquetes {
        return;
    }
    ctx.fase("Paquetes");
    if !ctx.gpu_nvidia && !ctx.gpu_amd && !ctx.gpu_intel && !ctx.cpu_amd && !ctx.cpu_intel {
        detectar_hardware(ctx);
    }

    if !ctx.opts.simular && crate::ctx::which("pacman").is_none() {
        ctx.fallo("no encuentro pacman: no puedo instalar paquetes");
        return;
    }
    if crate::ctx::which("lspci").is_none() {
        ctx.aviso("falta lspci: no detecto la GPU (instala pciutils y repite)");
    }
    // Sincronizar y actualizar en una sola orden: si falla, instalar después
    // dejaría una actualización parcial, que Arch no soporta.
    descargas_en_paralelo(ctx);
    // Primero las firmas: con un keyring viejo falla todo lo demás («unknown trust»).
    ctx.say("  sincronizando repositorios y firmas");
    if !ctx.run("pacman", &["-Syy", "--noconfirm"], true) {
        ctx.fallo("no pude sincronizar los repositorios (¿sin conexión?): no instalo paquetes");
        return;
    }
    let llaveros: Vec<&str> = ["archlinux-keyring", "cachyos-keyring"]
        .into_iter()
        .filter(|k| crate::ctx::command_ok("pacman", &["-Si", k]))
        .collect();
    if !llaveros.is_empty() {
        let mut a = vec!["-S", "--needed", "--noconfirm"];
        a.extend(&llaveros);
        if !ctx.run("pacman", &a, true) {
            ctx.aviso("no pude actualizar las firmas: sigo, pero si falla prueba «sudo pacman -S archlinux-keyring»");
        }
    }
    ctx.say("  actualizando el sistema (pacman -Su)");
    if ctx.run("pacman", &["-Su", "--noconfirm"], true) {
        ctx.ok("sistema actualizado");
    } else {
        ctx.fallo(
            "no pude actualizar el sistema (¿sin conexión o sin espacio?): no instalo paquetes",
        );
        return;
    }

    let lista_pacman = ctx.repo.join("packages/pacman.txt");
    let lista_aur = ctx.repo.join("packages/aur.txt");

    let mut lista: Vec<String> = leer_lista(&lista_pacman);
    if lista.is_empty() {
        ctx.fallo(&format!(
            "lista de paquetes vacía o ilegible: {}",
            lista_pacman.display()
        ));
        return;
    }
    let multilib = crate::ctx::multilib_activo();
    if !ctx.es_vm {
        if ctx.cpu_amd {
            lista.push("amd-ucode".into());
        }
        if ctx.cpu_intel {
            lista.push("intel-ucode".into());
            lista.push("thermald".into());
        }
    }
    if ctx.gpu_nvidia {
        agregar_nvidia(ctx, &mut lista);
    }
    if ctx.gpu_amd {
        for p in [
            "mesa",
            "vulkan-radeon",
            "libva-mesa-driver",
            "vulkan-mesa-layers",
        ] {
            lista.push(p.into());
        }
        if multilib {
            lista.push("lib32-mesa".into());
            lista.push("lib32-vulkan-radeon".into());
        }
    }
    if ctx.gpu_intel {
        for p in [
            "mesa",
            "vulkan-intel",
            "intel-media-driver",
            "libva-intel-driver",
        ] {
            lista.push(p.into());
        }
        if multilib {
            for p in [
                "lib32-mesa",
                "lib32-vulkan-intel",
                "lib32-libva-intel-driver",
            ] {
                lista.push(p.into());
            }
        }
    }
    if ctx.gpu_hibrida {
        lista.push("nvidia-prime".into());
        lista.push("switcheroo-control".into());
    }
    if ctx.es_portatil || ctx.es_surface {
        lista.push("upower".into());
        lista.push("sof-firmware".into());
        lista.push("alsa-ucm-conf".into());
    }
    // Modos de energía también en sobremesa; tuned-ppd ya da la misma interfaz.
    if !ctx.es_vm && !crate::energia::hay_tuned() {
        lista.push("power-profiles-daemon".into());
        // powerprofilesctl es Python y lo necesita (la barra usa D-Bus y no).
        lista.push("python-gobject".into());
    }
    if ctx.es_surface {
        lista.push("iio-sensor-proxy".into());
        let kver = fs::read_to_string("/proc/version").unwrap_or_default();
        if !kver.to_lowercase().contains("surface") {
            ctx.nota("Microsoft Surface detectada: para táctil/stylus/cámara se recomienda el kernel linux-surface + iptsd");
        }
    }
    if let Some(vm) = ctx.vm_tipo.as_deref() {
        match vm {
            "qemu" | "kvm" => {
                lista.push("qemu-guest-agent".into());
                lista.push("spice-vdagent".into());
            }
            "vmware" => lista.push("open-vm-tools".into()),
            "oracle" => lista.push("virtualbox-guest-utils".into()),
            _ => {}
        }
    }
    if multilib {
        lista.push("lib32-vulkan-icd-loader".into()); // juegos y Proton de 32 bits
    }
    lista.sort();
    lista.dedup();
    instalar_pacman(ctx, &lista);

    if ctx.gpu_nvidia && !ctx.opts.simular {
        configurar_nvidia(ctx);
    }

    if ctx.aur {
        if let Some(helper) = asegurar_paru(ctx) {
            let aur = leer_lista(&lista_aur);
            let mut faltan = Vec::new();
            for p in aur {
                if crate::ctx::command_ok("pacman", &["-Qq", &p]) {
                    continue;
                }
                faltan.push(p);
            }
            if faltan.is_empty() {
                ctx.ok("AUR: todo instalado");
            } else {
                let mut args: Vec<&str> = vec!["-S", "--needed", "--noconfirm"];
                args.extend(faltan.iter().map(String::as_str));
                if ctx.run(helper.as_str(), &args, false) {
                    ctx.ok(&format!("AUR: {}", faltan.join(" ")));
                } else {
                    if ctx.fallo_sistemico() {
                        ctx.fallo(&format!("AUR: no se instalaron {}", faltan.join(" ")));
                        return;
                    }
                    ctx.aviso("AUR en bloque falló; uno a uno");
                    for p in &faltan {
                        if !ctx.run(
                            helper.as_str(),
                            &["-S", "--needed", "--noconfirm", p.as_str()],
                            false,
                        ) {
                            ctx.fallo(&format!("AUR: {p}"));
                        }
                    }
                }
            }
        }
    }
}

/// Con Limine el initramfs y sus entradas los genera su propia orden.
pub fn regenerar_initramfs(ctx: &mut Ctx) -> bool {
    if crate::ctx::which("limine-mkinitcpio").is_some() {
        ctx.run("limine-mkinitcpio", &[], true)
    } else {
        ctx.run("mkinitcpio", &["-P"], true)
    }
}

/// pacman.conf con descargas en paralelo, si no las tenía. `None` si ya están.
fn con_paralelo(conf: &str) -> Option<String> {
    if conf
        .lines()
        .any(|l| l.trim_start().starts_with("ParallelDownloads"))
    {
        return None;
    }
    let mut out = String::new();
    let mut hecho = false;
    for l in conf.lines() {
        if !hecho
            && l.trim_start()
                .trim_start_matches('#')
                .trim_start()
                .starts_with("ParallelDownloads")
        {
            out.push_str("ParallelDownloads = 5\n");
            hecho = true;
            continue;
        }
        out.push_str(l);
        out.push('\n');
        if !hecho && l.trim() == "[options]" && !conf.contains("ParallelDownloads") {
            out.push_str("ParallelDownloads = 5\n");
            hecho = true;
        }
    }
    hecho.then_some(out)
}

/// Bajar varios paquetes a la vez: la instalación tarda bastante menos.
fn descargas_en_paralelo(ctx: &mut Ctx) {
    let Ok(conf) = fs::read_to_string("/etc/pacman.conf") else {
        return;
    };
    if let Some(nuevo) = con_paralelo(&conf) {
        let _ = ctx.run(
            "cp",
            &[
                "-n",
                "/etc/pacman.conf",
                "/etc/pacman.conf.antes-de-macdots",
            ],
            true,
        );
        escribir_root(ctx, "/etc/pacman.conf", &nuevo);
        ctx.ok("pacman descarga ahora 5 paquetes a la vez");
    }
}

pub fn escribir_root(ctx: &mut Ctx, path: &str, contenido: &str) {
    escribir_root_modo(ctx, path, contenido, "644");
}

pub fn escribir_root_modo(ctx: &mut Ctx, path: &str, contenido: &str, modo: &str) {
    if ctx.opts.simular {
        println!("  [sim] escribir {path}");
        return;
    }
    // En tu propia carpeta y creado en exclusiva: en /tmp otro usuario podría
    // adelantarse con un enlace y decidir qué instala `sudo`.
    let dir = ctx.home.join(".local/state/dotfiles");
    let tmp = dir.join(format!("root-{}-{}.tmp", std::process::id(), epoch()));
    let escrito = fs::create_dir_all(&dir)
        .and_then(|()| {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&tmp)
        })
        .and_then(|mut f| f.write_all(contenido.as_bytes()));
    if let Err(e) = escrito {
        ctx.fallo(&format!("no pude preparar {path}: {e}"));
        return;
    }
    let tmp_s = tmp.to_string_lossy().to_string();
    if ctx.run("install", &["-Dm", modo, tmp_s.as_str(), path], true) {
        ctx.ok(&format!("instalado: {path}"));
    }
    let _ = fs::remove_file(&tmp);
}

#[cfg(test)]
mod tests {

    #[test]
    fn activa_descargas_en_paralelo() {
        let c = "[options]\n#ParallelDownloads = 5\nColor\n";
        assert_eq!(
            super::con_paralelo(c).unwrap(),
            "[options]\nParallelDownloads = 5\nColor\n"
        );
        let sin = "[options]\nColor\n[core]\n";
        assert_eq!(
            super::con_paralelo(sin).unwrap(),
            "[options]\nParallelDownloads = 5\nColor\n[core]\n"
        );
        assert!(super::con_paralelo("[options]\nParallelDownloads = 10\n").is_none());
    }

    use super::{nvidia_dropin, nvidia_modprobe};

    #[test]
    fn nvidia_conf_basica() {
        let c = nvidia_modprobe(false, true);
        assert!(c.contains("modeset=1"));
        assert!(c.contains("fbdev=1"));
        assert!(!c.contains("PreserveVideoMemoryAllocations"));
    }

    #[test]
    fn nvidia_conf_sin_fbdev() {
        let c = nvidia_modprobe(false, false);
        assert!(c.contains("modeset=1"));
        assert!(!c.contains("fbdev=1"));
    }

    #[test]
    fn nvidia_conf_con_suspension() {
        let c = nvidia_modprobe(true, true);
        assert!(c.contains("NVreg_PreserveVideoMemoryAllocations=1"));
        assert!(c.contains("NVreg_TemporaryFilePath=/var/tmp"));
    }

    #[test]
    fn nvidia_dropin_es_seguro() {
        let d = nvidia_dropin();
        assert!(d.contains("modinfo"));
        assert!(d.contains("nvidia_drm"));
        assert!(d.contains("MODULES"));
    }

    #[test]
    fn nvidia_dropin_tiene_sintaxis_bash() {
        use std::process::Command;
        let tmp = std::env::temp_dir().join(format!("mac-dropin-{}.sh", super::epoch()));
        let script = format!("MODULES=(btrfs)\nKERNELVERSION=test\n{}\n", nvidia_dropin());
        std::fs::write(&tmp, script).unwrap();
        let out = Command::new("bash").arg("-n").arg(&tmp).output().unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert!(
            out.status.success(),
            "bash -n falló: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
