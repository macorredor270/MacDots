//! Reconocimiento del equipo: CPU, GPU, RAM, discos, red, audio, pantallas,
//! batería, chasis, firmware, arranque, entrada y paquetes clave.
//!
//! Solo lee el sistema. No pide sudo y no tarda: los comandos son de consulta
//! rápida y el informe completo queda en ~/.local/state/dotfiles/.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::ctx::{tiene_bateria, Ctx};

fn leer(ruta: &str) -> String {
    fs::read_to_string(ruta)
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn salida(programa: &str, args: &[&str]) -> String {
    Command::new(programa)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn existe(ruta: &str) -> bool {
    Path::new(ruta).exists()
}

fn chasis() -> (String, bool, String, String, String, String) {
    let tipo = leer("/sys/class/dmi/id/chassis_type")
        .parse::<u32>()
        .unwrap_or(0);
    let etiqueta = match tipo {
        3 | 4 | 5 | 6 | 7 | 15 | 16 => "sobremesa",
        8 | 9 | 10 | 14 => "portátil",
        30 | 31 => "convertible",
        17 | 23 => "servidor",
        0 => "desconocido",
        _ => "otro",
    };
    let bateria = tiene_bateria();
    let portatil = matches!(tipo, 8 | 9 | 10 | 14 | 30 | 31) || bateria;
    (
        format!("{etiqueta} (chasis {tipo})"),
        portatil,
        leer("/sys/class/dmi/id/sys_vendor"),
        leer("/sys/class/dmi/id/product_name"),
        leer("/sys/class/dmi/id/board_name"),
        leer("/sys/class/dmi/id/bios_version"),
    )
}

fn cpu() -> (String, usize, String, String) {
    let info = leer("/proc/cpuinfo");
    let modelo = info
        .lines()
        .find_map(|l| {
            l.strip_prefix("model name")
                .map(|v| v.trim_start_matches(':').trim())
        })
        .unwrap_or("CPU desconocida")
        .to_string();
    let nucleos = info
        .lines()
        .filter(|l| l.starts_with("processor"))
        .count()
        .max(1);
    let vendor = info
        .lines()
        .find_map(|l| {
            l.strip_prefix("vendor_id")
                .map(|v| v.trim_start_matches(':').trim())
        })
        .unwrap_or("")
        .to_string();
    let flags = info
        .lines()
        .find_map(|l| l.strip_prefix("flags").map(str::to_string))
        .unwrap_or_default();
    let mut extra = Vec::new();
    if flags.contains("vmx") {
        extra.push("VT-x");
    }
    if flags.contains("svm") {
        extra.push("AMD-V");
    }
    if flags.contains("avx2") {
        extra.push("AVX2");
    }
    (modelo, nucleos, vendor, extra.join(" "))
}

fn gpu(ctx: &mut Ctx, lspci: &str) -> Vec<String> {
    let mut gpus = Vec::new();
    let lineas: Vec<&str> = lspci.lines().collect();
    let mut i = 0;
    while i < lineas.len() {
        let l = lineas[i];
        if l.contains("VGA compatible controller")
            || l.contains("3D controller")
            || l.contains("Display controller")
        {
            let mut texto = l.trim().to_string();
            for extra in lineas.iter().skip(i + 1).take(4) {
                let t = extra.trim();
                if t.starts_with("Kernel driver in use:") || t.starts_with("Kernel modules:") {
                    texto.push_str(" · ");
                    texto.push_str(t);
                }
                if t.starts_with('[') && !t.starts_with("[AMD]") {
                    break;
                }
            }
            gpus.push(texto);
        }
        i += 1;
    }
    let nvidia_name = salida("nvidia-smi", &["--query-gpu=name", "--format=csv,noheader"]);
    ctx.gpu_nvidia = lspci.contains("[10de:");
    ctx.gpu_amd = lspci.contains("[1002:");
    ctx.gpu_intel = lspci.contains("[8086:");
    ctx.gpu_vieja = nvidia_name.contains("GTX 6")
        || nvidia_name.contains("GTX 7")
        || nvidia_name.contains("GTX 9")
        || nvidia_name.contains("GTX 10")
        || nvidia_name.contains("GT ")
        || lspci.contains("GeForce GTX 6")
        || lspci.contains("GeForce GTX 7")
        || lspci.contains("GeForce GTX 9")
        || lspci.contains("GeForce GTX 10")
        || lspci.contains("GeForce GT ")
        || lspci.contains("Quadro K")
        || lspci.contains("Quadro M")
        || lspci.contains("Quadro P");
    if !nvidia_name.is_empty() {
        gpus.push(format!("NVIDIA: {nvidia_name}"));
    }
    if gpus.is_empty() {
        gpus.push("sin GPU PCI detectada".to_string());
    }
    gpus
}

fn memoria() -> (f64, String) {
    let mem = leer("/proc/meminfo");
    let kb = mem
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:").map(str::trim))
        .and_then(|v| v.split_whitespace().next())
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0);
    let gb = kb / 1024.0 / 1024.0;
    let texto = format!("{gb:.1} GB");
    (gb, texto)
}

fn discos() -> (bool, String) {
    let lsblk = salida(
        "lsblk",
        &["-dno", "NAME,SIZE,ROTA,TRAN,MODEL", "--exclude", "7"],
    );
    let mut lineas = Vec::new();
    let mut ssd = false;
    for l in lsblk.lines() {
        let campos: Vec<&str> = l.split_whitespace().collect();
        if campos.len() < 4 {
            continue;
        }
        if campos[2] == "0" || campos[3] == "nvme" {
            ssd = true;
        }
        lineas.push(l.trim().to_string());
    }
    if lineas.is_empty() {
        lineas.push("sin discos visibles".to_string());
    }
    (ssd, lineas.join("\n    "))
}

fn red(lspci: &str) -> (bool, String) {
    let mut ifaces = Vec::new();
    let mut wifi = false;
    if let Ok(rd) = fs::read_dir("/sys/class/net") {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name == "lo" {
                continue;
            }
            let inalambrica = e.path().join("wireless").is_dir();
            if inalambrica {
                wifi = true;
            }
            ifaces.push(format!(
                "{name} ({})",
                if inalambrica { "wifi" } else { "cable" }
            ));
        }
    }
    let mut texto = if ifaces.is_empty() {
        "sin interfaces".to_string()
    } else {
        ifaces.join(", ")
    };
    for l in lspci.lines() {
        if l.contains("Network controller") || l.contains("Ethernet controller") {
            texto.push('\n');
            texto.push_str("  ");
            texto.push_str(l.trim());
        }
    }
    if let Ok(out) = Command::new("nmcli")
        .args(["-t", "-f", "DEVICE,TYPE,STATE", "device"])
        .output()
    {
        if out.status.success() {
            let devices = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !devices.is_empty() {
                texto.push_str("\n  nmcli: ");
                texto.push_str(&devices.replace('\n', " | "));
            }
        }
    }
    (wifi, texto)
}

fn bluetooth(lspci: &str) -> bool {
    existe("/sys/class/bluetooth/hci0")
        || lspci.to_lowercase().contains("bluetooth")
        || salida("lsusb", &[]).to_lowercase().contains("bluetooth")
}

fn audio() -> String {
    let cards = leer("/proc/asound/cards");
    let mut texto = if cards.is_empty() {
        "sin tarjetas de sonido".to_string()
    } else {
        cards
    };
    for l in salida("pactl", &["info"]).lines() {
        if l.starts_with("Server Name:") || l.starts_with("Default Sink:") {
            texto.push('\n');
            texto.push_str("  ");
            texto.push_str(l);
        }
    }
    texto
}

fn bateria() -> String {
    let Some(dir) = fs::read_dir("/sys/class/power_supply").ok().and_then(|rd| {
        rd.flatten().map(|e| e.path()).find(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().starts_with("BAT"))
                .unwrap_or(false)
        })
    }) else {
        return "sin batería (sobremesa)".to_string();
    };
    let cap = leer(&format!("{}/capacity", dir.display()));
    let estado = leer(&format!("{}/status", dir.display()));
    let salud = leer(&format!("{}/health", dir.display()));
    let ciclos = leer(&format!("{}/cycle_count", dir.display()));
    let mut t = format!("{}% · {estado}", if cap.is_empty() { "?" } else { &cap });
    if !salud.is_empty() {
        t.push_str(&format!(" · salud {salud}"));
    }
    if !ciclos.is_empty() {
        t.push_str(&format!(" · {ciclos} ciclos"));
    }
    t
}

fn pantallas() -> Vec<String> {
    let mut res = Vec::new();
    if let Ok(out) = Command::new("hyprctl")
        .args(["monitors", "all", "-j"])
        .output()
    {
        if out.status.success() {
            if let Ok(v) = serde_json::from_slice::<Value>(&out.stdout) {
                if let Some(arr) = v.as_array() {
                    for m in arr {
                        let name = m.get("name").and_then(Value::as_str).unwrap_or("?");
                        let w = m.get("width").and_then(Value::as_u64).unwrap_or(0);
                        let h = m.get("height").and_then(Value::as_u64).unwrap_or(0);
                        let r = m.get("refreshRate").and_then(Value::as_f64).unwrap_or(0.0);
                        let s = m.get("scale").and_then(Value::as_f64).unwrap_or(1.0);
                        let modos = m
                            .get("availableModes")
                            .and_then(Value::as_array)
                            .map(|a| a.len())
                            .unwrap_or(0);
                        res.push(format!(
                            "{name}: {w}x{h} @ {r:.2} Hz · escala {s} · {modos} modos"
                        ));
                    }
                }
            }
        }
    }
    if res.is_empty() {
        if let Ok(rd) = fs::read_dir("/sys/class/drm") {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !name.starts_with("card") || !name.contains('-') {
                    continue;
                }
                if leer(&format!("{}/status", e.path().display())) == "connected" {
                    let modes = leer(&format!("{}/modes", e.path().display()));
                    let first = modes.lines().next().unwrap_or("?");
                    res.push(format!("{name}: {first} (DRM, sin sesión Hyprland)"));
                }
            }
        }
    }
    if res.is_empty() {
        res.push("sin pantallas detectadas".to_string());
    }
    res
}

fn si(v: bool) -> &'static str {
    if v {
        "sí"
    } else {
        "no"
    }
}

fn entrada() -> String {
    let devices = leer("/proc/bus/input/devices");
    let nombres: Vec<String> = devices
        .lines()
        .filter_map(|l| l.strip_prefix("N: Name="))
        .map(|n| n.trim_matches('"').to_string())
        .collect();
    let minus = devices.to_lowercase();
    let touchpad = minus.contains("touchpad") || minus.contains("trackpad");
    let webcam = fs::read_dir("/sys/class/video4linux")
        .map(|rd| rd.flatten().next().is_some())
        .unwrap_or(false);
    let fingerprint = salida("lsusb", &[]).to_lowercase().contains("fingerprint");
    format!(
        "touchpad: {} · webcam: {} · huella: {}\n    dispositivos: {}",
        si(touchpad),
        si(webcam),
        si(fingerprint),
        if nombres.is_empty() {
            "sin datos".to_string()
        } else {
            nombres.join(", ")
        }
    )
}

fn firmware() -> String {
    let uefi = existe("/sys/firmware/efi");
    let secure = salida("mokutil", &["--sb-state"]);
    let secure = if secure.to_lowercase().contains("enabled") {
        "activado"
    } else if secure.to_lowercase().contains("disabled") {
        "desactivado"
    } else {
        "no detectable"
    };
    let boot = if existe("/boot/loader/loader.conf") {
        "systemd-boot"
    } else if existe("/etc/default/grub") {
        "GRUB"
    } else if existe("/boot/limine.conf") || existe("/etc/default/limine") {
        "Limine"
    } else {
        "desconocido"
    };
    format!(
        "{} · Secure Boot {secure} · arranque {boot}\n  cmdline: {}",
        if uefi { "UEFI" } else { "BIOS/legacy" },
        leer("/proc/cmdline")
    )
}

fn paquetes() -> String {
    let todos = salida("pacman", &["-Qq"]);
    let claves = [
        "hyprland",
        "hyprlock",
        "hypridle",
        "ags",
        "playerctl",
        "ffmpeg",
        "rofi",
        "kitty",
        "pipewire",
        "wireplumber",
        "networkmanager",
        "iwd",
        "bluez",
        "mesa",
        "nvidia-open-dkms",
        "nvidia-dkms",
        "sddm",
        "greetd",
        "zsh",
        "starship",
        "fastfetch",
    ];
    let mut hay = Vec::new();
    for p in claves {
        if todos.lines().any(|l| l == p) {
            hay.push(p);
        }
    }
    if hay.is_empty() {
        "ninguno de los clave".to_string()
    } else {
        hay.join(", ")
    }
}

pub fn fase_reconocimiento(ctx: &mut Ctx) {
    ctx.fase("Reconocimiento del equipo");
    let (chasis_txt, portatil, fabricante, modelo, placa, bios) = chasis();
    let (cpu_modelo, nucleos, cpu_vendor, cpu_flags) = cpu();
    let lspci = salida("lspci", &["-nnk"]);
    let gpus = gpu(ctx, &lspci);
    let (ram_gb, ram_txt) = memoria();
    let (ssd, discos_txt) = discos();
    let (wifi, red_txt) = red(&lspci);
    let bt = bluetooth(&lspci);
    let monitores = pantallas();
    let bateria_txt = bateria();
    let firmware_txt = firmware();
    let paquetes_txt = paquetes();
    let kernel = salida("uname", &["-r"]);
    let arch = salida("uname", &["-m"]);
    let os = leer("/etc/os-release");
    let distro = os
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .map(|v| v.trim_matches('"').to_string())
        .unwrap_or_else(|| "Arch Linux".to_string());
    let hostname = leer("/etc/hostname");
    let locale = salida("localectl", &["status"])
        .lines()
        .filter(|l| l.contains("LANG=") || l.contains("VC Keymap") || l.contains("X11 Layout"))
        .collect::<Vec<_>>()
        .join(" · ");
    let zona = salida("timedatectl", &["show", "-p", "Timezone", "--value"]);
    let sesion = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "desconocida".to_string());
    let escritorio = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let aplicado = if ctx.applied.exists() { "sí" } else { "no" };

    ctx.cpu_amd = cpu_vendor.contains("AMD");
    ctx.cpu_intel = cpu_vendor.contains("Intel");
    ctx.tiene_wifi = wifi;
    ctx.tiene_bluetooth = bt;
    ctx.tiene_ssd = ssd;
    if !ctx.perfil_guardado {
        ctx.es_portatil = portatil;
        if !ctx.opts.simular {
            if let Some(dir) = ctx.perfil.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let texto = if portatil {
                "portatil\n"
            } else {
                "escritorio\n"
            };
            if fs::write(&ctx.perfil, texto).is_ok() {
                ctx.perfil_guardado = true;
            }
        }
    }

    let fecha = salida("date", &["+%F %T"]);
    let entrada_txt = entrada();
    let audio_txt = audio();
    let gpus_txt = gpus.join("\n    ");
    let monitores_txt = monitores.join("\n    ");
    let mut informe = String::new();
    let _ = writeln!(informe, "MAC · reconocimiento del equipo");
    let _ = writeln!(informe, "================================");
    let _ = writeln!(informe, "Cuándo: {fecha}");
    let _ = writeln!(informe, "Equipo: {distro} · {hostname}");
    let _ = writeln!(informe, "Chasis: {chasis_txt} · {fabricante} {modelo}");
    let _ = writeln!(informe, "Placa: {placa} · BIOS {bios}");
    let _ = writeln!(
        informe,
        "Kernel: {kernel} ({arch}) · sesión {sesion} {escritorio}"
    );
    let _ = writeln!(
        informe,
        "CPU: {cpu_modelo} · {nucleos} hilos · {cpu_vendor} {cpu_flags}"
    );
    let _ = writeln!(informe, "GPU:\n    {gpus_txt}");
    let _ = writeln!(informe, "RAM: {ram_txt}");
    let _ = writeln!(informe, "Discos:\n    {discos_txt}");
    let _ = writeln!(informe, "Red:\n    {red_txt}");
    let _ = writeln!(informe, "Bluetooth: {}", si(bt));
    let _ = writeln!(informe, "Audio:\n    {audio_txt}");
    let _ = writeln!(informe, "Pantallas:\n    {monitores_txt}");
    let _ = writeln!(informe, "Batería: {bateria_txt}");
    let _ = writeln!(informe, "Entrada: {entrada_txt}");
    let _ = writeln!(informe, "Firmware: {firmware_txt}");
    let _ = writeln!(informe, "Locale: {locale} · zona {zona}");
    let _ = writeln!(informe, "Paquetes clave: {paquetes_txt}");
    let _ = writeln!(informe, "Instalación previa: {aplicado}");

    // Resumen corto para la terminal; el detalle completo va al archivo.
    ctx.say(&format!(
        "  {} · {} · kernel {}",
        if portatil { "portátil" } else { "sobremesa" },
        distro,
        kernel
    ));
    ctx.say(&format!(
        "  CPU {} · {} hilos · RAM {}",
        cpu_modelo, nucleos, ram_txt
    ));
    ctx.say(&format!("  GPU: {}", gpus.join(" · ")));
    ctx.say(&format!(
        "  Red: wifi={} · bluetooth={} · SSD={}",
        if wifi { "sí" } else { "no" },
        if bt { "sí" } else { "no" },
        if ssd { "sí" } else { "no" }
    ));
    ctx.say(&format!("  Pantallas: {}", monitores.join(" · ")));
    ctx.say(&format!("  Batería: {bateria_txt}"));

    let ruta = ctx.home.join(".local/state/dotfiles/reconocimiento.txt");
    if ctx.opts.simular {
        ctx.nota(&format!(
            "[sim] escribiría el informe en {}",
            ruta.display()
        ));
    } else {
        if let Some(dir) = ruta.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if fs::write(&ruta, informe).is_ok() {
            ctx.ok(&format!("informe completo: {}", ruta.display()));
        } else {
            ctx.aviso("no pude escribir el informe de reconocimiento");
        }
    }
    if ram_gb < 4.0 {
        ctx.aviso("menos de 4 GB de RAM: el sistema puede ir justo con apps pesadas");
    }
}
