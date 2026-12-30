//! Paquetes, AUR, detección de hardware y ajustes de NVIDIA.

use std::collections::HashSet;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::context::{Ctx, epoch};
use crate::frase;

/// Controlador que admite una NVIDIA, según su identificador PCI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RamaNvidia {
    /// Kepler y anteriores: su controlador no tiene GBM y Hyprland no arranca con él.
    Nouveau,
    /// Maxwell, Pascal y Volta: la última rama que las lleva es la 580.
    R580,
    /// Turing en adelante.
    Abierto,
}

pub fn rama_nvidia(dispositivo: u32) -> RamaNvidia {
    match dispositivo {
        0..0x1340 => RamaNvidia::Nouveau,
        0x1340..0x1e00 => RamaNvidia::R580,
        _ => RamaNvidia::Abierto,
    }
}

/// (vendedor, dispositivo) de cada gráfica. De /sys: `lspci` puede no estar aún.
fn graficas() -> Vec<(u32, u32)> {
    let hex = |ruta: std::path::PathBuf| {
        let texto = fs::read_to_string(ruta).ok()?;
        u32::from_str_radix(texto.trim().trim_start_matches("0x"), 16).ok()
    };
    fs::read_dir("/sys/bus/pci/devices")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| hex(e.path().join("class")).is_some_and(|c| c >> 16 == 0x03))
        .filter_map(|e| Some((hex(e.path().join("vendor"))?, hex(e.path().join("device"))?)))
        .collect()
}

pub fn detectar_hardware(ctx: &mut Ctx) {
    let gpus = graficas();
    let hay = |vendedor: u32| gpus.iter().any(|(v, _)| *v == vendedor);
    ctx.gpu_nvidia = hay(0x10de);
    ctx.gpu_amd = hay(0x1002);
    ctx.gpu_intel = hay(0x8086);
    ctx.gpu_hibrida = ctx.gpu_nvidia && (ctx.gpu_intel || ctx.gpu_amd);
    // Con dos NVIDIA manda la más nueva: un solo controlador para ambas.
    ctx.rama_nvidia = gpus
        .iter()
        .filter(|(v, _)| *v == 0x10de)
        .map(|(_, d)| rama_nvidia(*d))
        .max();
    let cpu = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    ctx.cpu_amd = cpu.contains("AuthenticAMD");
    ctx.cpu_intel = cpu.contains("GenuineIntel");
    let multilib = crate::context::multilib_activo();
    ctx.log_line(&format!(
        "GPU nvidia={} amd={} intel={} hybrid={} · CPU amd={} intel={} · surface={} · vm={} · multilib={multilib}",
        ctx.gpu_nvidia,
        ctx.gpu_amd,
        ctx.gpu_intel,
        ctx.gpu_hibrida,
        ctx.cpu_amd,
        ctx.cpu_intel,
        ctx.es_surface,
        ctx.es_vm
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
        ctx.ok(frase!(
            "pacman: los {n} paquetes ya están instalados",
            n = nombres.len()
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
        ctx.fallo("no pude leer la lista de paquetes de tus repos: no instalo paquetes");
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
        ctx.pendiente(frase!(
            "no existen en tus repos (se omiten): {noexiste}",
            noexiste = noexiste.join(" ")
        ));
    }
    if disponibles.is_empty() {
        return;
    }
    ctx.say(frase!(
        "  instalando {n} paquetes: {disponibles}",
        n = disponibles.len(),
        disponibles = disponibles.join(" ")
    ));
    let mut args: Vec<&str> = vec!["-S", "--needed", "--noconfirm"];
    args.extend(disponibles.iter().map(String::as_str));
    // `--ask 4`: sí a cambiar un paquete por otro incompatible con él (pulseaudio por
    // pipewire-pulse). Sin preguntas, pacman respondería que no; la copia guarda cuáles había.
    let con_cambios: Vec<&str> = args.iter().copied().chain(["--ask", "4"]).collect();
    if ctx.pacman(&args) || (!ctx.fallo_sistemico() && ctx.pacman(&con_cambios)) {
        ctx.ok(frase!(
            "pacman: {n} paquetes instalados",
            n = disponibles.len()
        ));
    } else {
        if ctx.fallo_sistemico() {
            ctx.fallo(frase!(
                "no se instalaron {n} paquetes",
                n = disponibles.len()
            ));
            return;
        }
        ctx.aviso("falló la instalación en bloque; pruebo uno a uno");
        for p in &disponibles {
            if !ctx.pacman(&["-S", "--needed", "--noconfirm", "--ask", "4", p.as_str()]) {
                ctx.fallo(frase!("no se pudo instalar: {p}", p));
            }
        }
    }
}

/// ¿Hay un gestor de paquetes en marcha?
fn pacman_en_uso() -> bool {
    [
        "pacman",
        "paru",
        "yay",
        "pamac",
        "pamac-daemon",
        "octopi",
        "packagekitd",
        "makepkg",
    ]
    .iter()
    .any(|p| crate::context::command_ok("pgrep", &["-x", p]))
}

/// Espera a que acabe otro gestor de paquetes; un bloqueo sin dueño es de uno que se cortó.
pub fn desbloquear_pacman(ctx: &mut Ctx) -> bool {
    let bloqueo = Path::new("/var/lib/pacman/db.lck");
    for _ in 0..60 {
        if !bloqueo.exists() {
            return true;
        }
        if !pacman_en_uso() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    if pacman_en_uso() || !ctx.run("rm", &["-f", &bloqueo.to_string_lossy()], true) {
        return false;
    }
    ctx.ok("quitado el bloqueo que dejó un pacman cortado a medias");
    true
}

/// Lo del AUR que hace falta para tener imagen es un fallo; un cursor, algo pendiente.
fn fallo_aur(ctx: &mut Ctx, imprescindible: bool, msg: crate::language::Frase) {
    if imprescindible {
        ctx.fallo(msg);
    } else {
        ctx.pendiente(msg);
    }
}

fn asegurar_paru(ctx: &mut Ctx, imprescindible: bool) -> Option<String> {
    if crate::context::which("paru").is_some() {
        ctx.ok("paru ya está instalado");
        return Some("paru".to_string());
    }
    if crate::context::which("yay").is_some() {
        ctx.ok("uso yay para el AUR");
        return Some("yay".to_string());
    }
    if ctx.opts.simular {
        println!("  [sim] paru-bin (AUR)");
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
        fallo_aur(
            ctx,
            imprescindible,
            frase!("no pude clonar paru-bin: salto el AUR"),
        );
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
        fallo_aur(
            ctx,
            imprescindible,
            frase!("no pude instalar paru: salto el AUR"),
        );
        ctx.aur = false;
        None
    }
}

fn repo_pkg(nombre: &str) -> bool {
    crate::context::command_ok("pacman", &["-Si", nombre])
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

/// Devuelve lo que hay que sacar del AUR.
fn agregar_nvidia(ctx: &mut Ctx, rama: RamaNvidia, lista: &mut Vec<String>) -> Vec<String> {
    let (driver, utils, settings, lib32) = match rama {
        RamaNvidia::Abierto => (
            "nvidia-open-dkms",
            "nvidia-utils",
            "nvidia-settings",
            "lib32-nvidia-utils",
        ),
        RamaNvidia::R580 => (
            "nvidia-580xx-dkms",
            "nvidia-580xx-utils",
            "nvidia-580xx-settings",
            "lib32-nvidia-580xx-utils",
        ),
        RamaNvidia::Nouveau => {
            ctx.nota("NVIDIA antigua (Kepler o anterior): uso nouveau, su controlador no sirve para Hyprland");
            if let Some(previo) = modulo_nvidia_instalado() {
                ctx.pendiente(frase!(
                    "{previo} bloquea nouveau y Hyprland no arranca con él: quítalo y reinicia",
                    previo
                ));
            }
            lista.extend(["mesa".into(), "vulkan-nouveau".into()]);
            return Vec::new();
        }
    };
    let multilib = crate::context::multilib_activo();
    if let Some(previo) = modulo_nvidia_instalado() {
        ctx.ok(frase!(
            "NVIDIA: {previo} ya trae el módulo; no instalo otro controlador",
            previo
        ));
        for p in [utils, settings, "libva-nvidia-driver", "egl-wayland"] {
            lista.push(p.into());
        }
        if multilib {
            lista.push(lib32.into());
        }
        return Vec::new();
    }

    lista.extend(["libva-nvidia-driver".into(), "egl-wayland".into()]);
    if let Ok(rd) = fs::read_dir("/usr/lib/modules") {
        for e in rd.flatten() {
            let pb = e.path().join("pkgbase");
            if let Ok(pkg) = fs::read_to_string(pb) {
                lista.push(format!("{}-headers", pkg.trim()));
            }
        }
    }
    let mut propios = vec![driver.to_string(), utils.into(), settings.into()];
    if multilib {
        propios.push(lib32.into());
    }
    // CachyOS trae la rama 580 en sus repos; en Arch está en el AUR.
    if rama == RamaNvidia::R580 && !repo_pkg(driver) {
        return propios;
    }
    lista.append(&mut propios);
    Vec::new()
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

/// El módulo de cualquiera de los kernels instalados: tras actualizarlo, el que está en marcha
/// ya no tiene los suyos y no por eso hay que repetir la instalación.
fn modulo_nvidia_drm() -> String {
    fs::read_dir("/usr/lib/modules")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("pkgbase").is_file())
        .filter_map(|e| {
            let kernel = e.file_name().to_string_lossy().into_owned();
            salida("modinfo", &["-k", &kernel, "nvidia_drm"])
        })
        .find(|info| info.contains("modeset"))
        .unwrap_or_default()
}

fn configurar_nvidia(ctx: &mut Ctx) {
    let info = modulo_nvidia_drm();
    if !info.contains("modeset") {
        ctx.aviso("nvidia_drm aún no está disponible: reinicia y repite `./install.sh`");
        ctx.pendiente_reinicio = true;
        return;
    }

    let fbdev = info.contains("fbdev");
    let suspension = unidad_sistema("nvidia-suspend.service");
    let conf = "/etc/modprobe.d/macdots-nvidia.conf";
    escribir_root(ctx, conf, &nvidia_modprobe(suspension, fbdev));
    let extras = [
        (fbdev, ", fbdev=1"),
        (suspension, ", NVreg_PreserveVideoMemoryAllocations=1"),
    ];
    let extras: String = extras
        .iter()
        .filter(|(hay, _)| *hay)
        .map(|(_, e)| *e)
        .collect();
    println!("  NVIDIA: modeset=1{extras}");

    if crate::context::which("mkinitcpio").is_some() {
        escribir_root(
            ctx,
            "/etc/mkinitcpio.conf.d/99-macdots-nvidia.conf",
            nvidia_dropin(),
        );
        if regenerar_initramfs(ctx) {
            ctx.ok("initramfs regenerado");
        } else {
            ctx.aviso(frase!(
                "no pude regenerar el initramfs: ejecuta {orden}",
                orden = "sudo mkinitcpio -P"
            ));
            ctx.pendiente_reinicio = true;
        }
    } else if crate::context::which("dracut").is_some() {
        if ctx.run("dracut", &["--regenerate-all", "--force"], true) {
            ctx.ok("initramfs regenerado");
        } else {
            ctx.aviso(frase!(
                "no pude regenerar el initramfs: ejecuta {orden}",
                orden = "sudo dracut --regenerate-all --force"
            ));
            ctx.pendiente_reinicio = true;
        }
    } else if crate::context::which("booster").is_some() {
        if ctx.run("booster", &["build", "--force"], true) {
            ctx.ok("initramfs regenerado");
        } else {
            ctx.aviso(frase!(
                "no pude regenerar el initramfs: ejecuta {orden}",
                orden = "sudo booster build --force"
            ));
            ctx.pendiente_reinicio = true;
        }
    } else {
        ctx.nota("sin mkinitcpio: no toco el initramfs");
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

    if !ctx.opts.simular && crate::context::which("pacman").is_none() {
        ctx.fallo("no encuentro pacman: no puedo instalar paquetes");
        return;
    }
    // Sincronizar y actualizar en una sola orden: si falla, instalar después
    // dejaría una actualización parcial, que Arch no soporta.
    descargas_en_paralelo(ctx);
    // Primero las firmas: con un keyring viejo falla todo lo demás («unknown trust»).
    ctx.say("  sincronizando repositorios y firmas");
    if !ctx.pacman(&["-Syy", "--noconfirm"]) {
        ctx.fallo("no pude sincronizar los repositorios (¿sin conexión?): no instalo paquetes");
        return;
    }
    let llaveros: Vec<&str> = ["archlinux-keyring", "cachyos-keyring"]
        .into_iter()
        .filter(|k| crate::context::command_ok("pacman", &["-Si", k]))
        .collect();
    if !llaveros.is_empty() {
        let mut a = vec!["-S", "--needed", "--noconfirm"];
        a.extend(&llaveros);
        // Un llavero sin crear o dañado se rehace con las firmas que trae el sistema.
        if !ctx.pacman(&a)
            && !(ctx.run("pacman-key", &["--init"], true)
                && ctx.run("pacman-key", &["--populate"], true)
                && ctx.pacman(&a))
        {
            ctx.aviso("no pude actualizar las firmas: sigo, pero si falla prueba «sudo pacman -S archlinux-keyring»");
        }
    }
    ctx.say("  actualizando el sistema (pacman -Su)");
    if ctx.pacman(&["-Su", "--noconfirm"])
        || (!ctx.fallo_sistemico() && ctx.pacman(&["-Su", "--noconfirm", "--ask", "4"]))
    {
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
        ctx.fallo(frase!(
            "lista de paquetes vacía o ilegible: {lista_pacman}",
            lista_pacman = lista_pacman.display()
        ));
        return;
    }
    // Unattended, pacman would pick jack2; one that is already there stays, they conflict.
    if !crate::context::command_ok("pacman", &["-T", "jack"]) {
        lista.push("pipewire-jack".into());
    }
    let multilib = crate::context::multilib_activo();
    if !ctx.es_vm {
        if ctx.cpu_amd {
            lista.push("amd-ucode".into());
        }
        if ctx.cpu_intel {
            lista.push("intel-ucode".into());
            lista.push("thermald".into());
        }
    }
    let del_aur = match ctx.rama_nvidia {
        Some(rama) => agregar_nvidia(ctx, rama, &mut lista),
        None => Vec::new(),
    };
    if ctx.gpu_amd {
        for p in ["mesa", "vulkan-radeon", "vulkan-mesa-layers"] {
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
    let privativo = ctx.rama_nvidia > Some(RamaNvidia::Nouveau);
    if ctx.gpu_hibrida && privativo {
        lista.push("nvidia-prime".into());
        lista.push("switcheroo-control".into());
    }
    if ctx.es_portatil || ctx.es_surface {
        lista.push("upower".into());
        lista.push("sof-firmware".into());
        lista.push("alsa-ucm-conf".into());
    }
    // Modos de energía también en sobremesa; tuned-ppd ya da la misma interfaz.
    if !ctx.es_vm && !crate::hardware::power::hay_tuned() {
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
            "microsoft" => lista.push("hyperv".into()),
            _ => {}
        }
    }
    if multilib {
        lista.push("lib32-vulkan-icd-loader".into()); // juegos y Proton de 32 bits
    }
    lista.sort();
    lista.dedup();
    instalar_pacman(ctx, &lista);

    if ctx.aur {
        let mut aur = leer_lista(&lista_aur);
        aur.extend(del_aur);
        instalar_aur(ctx, aur);
    }
    // Después del AUR: el controlador puede venir de ahí.
    if privativo && !ctx.opts.simular {
        configurar_nvidia(ctx);
    }
}

fn instalar_aur(ctx: &mut Ctx, aur: Vec<String>) {
    let hace_falta = |p: &str| p.contains("nvidia");
    if let Some(helper) = asegurar_paru(ctx, aur.iter().any(|p| hace_falta(p))) {
        let mut faltan = Vec::new();
        for p in aur {
            if crate::context::command_ok("pacman", &["-Qq", &p]) {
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
                ctx.ok(frase!("AUR: {faltan}", faltan = faltan.join(" ")));
            } else {
                if ctx.fallo_sistemico() {
                    fallo_aur(
                        ctx,
                        faltan.iter().any(|p| hace_falta(p)),
                        frase!("AUR: no se instalaron {faltan}", faltan = faltan.join(" ")),
                    );
                    return;
                }
                ctx.aviso("AUR en bloque falló; uno a uno");
                for p in &faltan {
                    if !ctx.run(
                        helper.as_str(),
                        &["-S", "--needed", "--noconfirm", p.as_str()],
                        false,
                    ) {
                        fallo_aur(ctx, hace_falta(p), frase!("AUR: {p}", p));
                    }
                }
            }
        }
    }
}

/// Con Limine el initramfs y sus entradas los genera su propia orden.
pub fn regenerar_initramfs(ctx: &mut Ctx) -> bool {
    if crate::context::which("limine-mkinitcpio").is_some() {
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
            &["-n", "/etc/pacman.conf", "/etc/pacman.conf.macdots-backup"],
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
        println!("  [sim] {path}");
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
        ctx.fallo(frase!("no pude preparar {ruta}: {e}", ruta = path, e));
        return;
    }
    let tmp_s = tmp.to_string_lossy().to_string();
    if ctx.run("install", &["-Dm", modo, tmp_s.as_str(), path], true) {
        ctx.ok(frase!("instalado: {path}", path));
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

    use super::{RamaNvidia, nvidia_dropin, nvidia_modprobe, rama_nvidia};

    #[test]
    fn cada_nvidia_con_su_controlador() {
        for (id, rama) in [
            (0x1187, RamaNvidia::Nouveau), // GTX 760
            (0x12b9, RamaNvidia::Nouveau), // Quadro K610M
            (0x134d, RamaNvidia::R580),    // 940MX
            (0x1d10, RamaNvidia::R580),    // MX150
            (0x1c03, RamaNvidia::R580),    // GTX 1060
            (0x1d81, RamaNvidia::R580),    // TITAN V
            (0x1e04, RamaNvidia::Abierto), // RTX 2080 Ti
            (0x1f97, RamaNvidia::Abierto), // MX450
            (0x2584, RamaNvidia::Abierto), // RTX 3050
        ] {
            assert_eq!(rama_nvidia(id), rama, "{id:x}");
        }
        assert!(Some(RamaNvidia::R580) > Some(RamaNvidia::Nouveau));
        assert!(None < Some(RamaNvidia::Nouveau));
    }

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
