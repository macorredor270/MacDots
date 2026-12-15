//! Copia de seguridad antes de enlazar.
//!
//! Antes de la primera instalación se guarda todo lo que define tu escritorio
//! (venga de Omarchy, de otra distro o de tus propios dotfiles):
//! - `~/.dotfiles-backup-FECHA.tar.gz`: toda `~/.config`, los dotfiles de la
//!   carpeta personal, `~/.local/{bin,share/…,state/…}` y `~/.claude`, más una
//!   ficha del sistema (paquetes, servicios, shell, distro).
//! - `~/.dotfiles-sistema-FECHA.tar.gz`: los archivos de `/etc` y `/boot` que
//!   el instalador puede tocar (con sudo).
//!
//! `mac restaurar` lo deshace de extremo a extremo.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::ctx::{orden_sudo, Ctx, BINARIOS};

/// Dotfiles sueltos de la carpeta personal.
const SUELTOS: [&str; 22] = [
    ".zshrc",
    ".zprofile",
    ".zshenv",
    ".zlogin",
    ".p10k.zsh",
    ".bashrc",
    ".bash_profile",
    ".bash_logout",
    ".profile",
    ".xprofile",
    ".xinitrc",
    ".Xresources",
    ".gitconfig",
    ".tmux.conf",
    ".vimrc",
    ".inputrc",
    ".gtkrc-2.0",
    ".themes",
    ".icons",
    ".fonts",
    ".XCompose",
    ".face",
];

/// Lo de `~/.local` y `~/.claude` que forma parte de la configuración.
const OTRAS: [&str; 20] = [
    ".local/bin",
    ".local/share/dbus-1",
    ".local/share/hyde",
    ".local/share/applications",
    ".local/share/fonts",
    ".local/share/icons",
    ".local/share/themes",
    ".local/share/omarchy",
    ".local/share/wallpapers",
    ".local/state/fondos",
    ".local/state/omarchy",
    ".claude/settings.json",
    ".claude/CLAUDE.md",
    ".claude/agents",
    ".claude/commands",
    ".claude/skills",
    ".claude/themes",
    ".claude/hooks",
    ".claude/scripts",
    ".claude/keybindings.json",
];

/// Una carpeta de `~/.config` más grande que esto que MacDots no toca (perfiles
/// de navegador, datos de apps Electron) no se copia: no corre peligro y
/// convertiría la copia en gigas.
const TOPE_AJENO: u64 = 300 * 1024 * 1024;

/// Lo que el instalador gestiona dentro de `~/.config`: se copia siempre.
const PROPIAS: [&str; 22] = [
    "fish",
    "macdots",
    "typetest",
    "qt6ct",
    "hypr",
    "rofi",
    "kitty",
    "mako",
    "fastfetch",
    "pipewire",
    "wireplumber",
    "gtk-3.0",
    "gtk-4.0",
    "waybar",
    "quickshell",
    "nano",
    "bat",
    "starship.toml",
    "mimeapps.list",
    "code-flags.conf",
    "comunidad.url",
    "systemd",
];

/// Archivos de sistema que el instalador puede escribir o cambiar.
pub const SISTEMA: [&str; 31] = [
    "etc/ssh/sshd_config.d",
    "etc/ufw",
    "etc/pacman.d/hooks",
    "etc/mkinitcpio.d",
    "etc/systemd/user",
    "etc/limine-snapper-sync.conf",
    "etc/default/grub",
    "etc/default/limine",
    "etc/grub.d",
    "etc/fstab",
    "etc/hostname",
    "etc/kernel/cmdline",
    "etc/mkinitcpio.conf",
    "etc/mkinitcpio.conf.d",
    "etc/modprobe.d",
    "etc/pacman.conf",
    "etc/plymouth",
    "etc/sddm.conf",
    "etc/sddm.conf.d",
    "etc/snapper",
    "etc/conf.d/snapper",
    "etc/sysctl.d",
    "etc/systemd/journald.conf.d",
    "etc/systemd/system",
    "etc/systemd/zram-generator.conf",
    "etc/systemd/logind.conf.d",
    "etc/greetd",
    "etc/environment",
    "boot/limine.conf",
    "boot/loader/loader.conf",
    "boot/loader/entries",
];

/// Lo que solo crea MacDots: si no existía antes, al restaurar se aparta.
pub const SISTEMA_PROPIO: [&str; 16] = [
    "etc/sddm.conf.d/zz-macdots.conf",
    "etc/grub.d/99_macdots",
    "etc/mkinitcpio.conf.d/90-macdots-plymouth.conf",
    "etc/mkinitcpio.conf.d/99-mac-nvidia.conf",
    "etc/modprobe.d/99-wifi-rendimiento.conf",
    "etc/modprobe.d/mt7925e.conf",
    "etc/modprobe.d/nvidia-dotfiles.conf",
    "etc/sysctl.d/99-macdots-usb.conf",
    "etc/systemd/journald.conf.d/20-macdots-usb.conf",
    "etc/systemd/system/max-performance.service",
    "etc/systemd/system/scx-sched.service",
    "etc/systemd/system/display-manager.service",
    "etc/systemd/system/getty@tty1.service.d",
    "etc/snapper/configs/root",
    "etc/sysctl.d/99-macdots-seguridad.conf",
    "etc/ssh/sshd_config.d/50-macdots.conf",
];

/// Cachés: se regeneran solas y pesan mucho.
const EXCLUIR: [&str; 16] = [
    "--exclude-caches",
    "--exclude=*/bak",
    "--exclude=*.bak*",
    "--exclude=*/node_modules",
    "--exclude=*/Cache",
    "--exclude=*/cache",
    "--exclude=*/Code Cache",
    "--exclude=*/GPUCache",
    "--exclude=*/CacheStorage",
    "--exclude=*/ShaderCache",
    "--exclude=*/GrShaderCache",
    "--exclude=*/DawnGraphiteCache",
    "--exclude=*/DawnWebGPUCache",
    "--exclude=*/Crashpad",
    "--exclude=*/logs",
    "--exclude=*.sock",
];

fn tars(home: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(home)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    let n = p.file_name().unwrap_or_default().to_string_lossy();
                    n.starts_with(".dotfiles-backup-") && n.ends_with(".tar.gz")
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

fn es_cache(nombre: &str) -> bool {
    let n = nombre.to_ascii_lowercase();
    n.contains("cache") || n == "node_modules" || n == "crashpad"
}

/// Tamaño sin seguir enlaces ni contar cachés.
fn tamano(ruta: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(ruta) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    fs::read_dir(ruta)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| !es_cache(&e.file_name().to_string_lossy()))
        .map(|e| tamano(&e.path()))
        .sum()
}

fn humano(bytes: u64) -> String {
    const MB: u64 = 1024 * 1024;
    if bytes >= 1024 * MB {
        format!("{:.1} GB", bytes as f64 / (1024 * MB) as f64)
    } else {
        format!("{} MB", bytes.div_ceil(MB))
    }
}

fn existe(p: &Path) -> bool {
    p.exists() || p.is_symlink()
}

/// Qué entra en la copia de la carpeta personal y qué se deja fuera por tamaño.
fn elegir(home: &Path) -> (Vec<String>, Vec<(String, u64)>) {
    let mut hay = Vec::new();
    let mut fuera = Vec::new();
    let mut config: Vec<String> = fs::read_dir(home.join(".config"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    config.sort();
    for nombre in config {
        let rel = format!(".config/{nombre}");
        if es_cache(&nombre) {
            continue;
        }
        if !PROPIAS.contains(&nombre.as_str()) {
            let t = tamano(&home.join(&rel));
            if t > TOPE_AJENO {
                fuera.push((rel, t));
                continue;
            }
        }
        hay.push(rel);
    }
    for rel in SUELTOS.iter().chain(OTRAS.iter()) {
        if existe(&home.join(rel)) {
            hay.push((*rel).to_string());
        }
    }
    for nombre in BINARIOS.iter().chain(["mac"].iter()) {
        let rel = format!(".local/bin/{nombre}");
        if existe(&home.join(&rel)) && !hay.iter().any(|h| h == ".local/bin") {
            hay.push(rel);
        }
    }
    (hay, fuera)
}

fn salida(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// Ficha del sistema: lo necesario para volver a dejarlo como estaba.
fn ficha(ctx: &Ctx, dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let usuario = std::env::var("USER").unwrap_or_default();
    let shell = salida("getent", &["passwd", &usuario])
        .trim()
        .rsplit(':')
        .next()
        .unwrap_or_default()
        .to_string();
    let distro = fs::read_to_string("/etc/os-release")
        .unwrap_or_default()
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .unwrap_or("?")
        .trim_matches('"')
        .to_string();
    let omarchy = ctx.home.join(".local/share/omarchy").is_dir();
    let escritorio = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let dm = fs::read_link("/etc/systemd/system/display-manager.service")
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    fs::write(
        dir.join("info.txt"),
        format!(
            "fecha={}\ndistro={distro}\nescritorio={escritorio}\nomarchy={omarchy}\nshell={shell}\ngestor_sesion={dm}\n",
            ctx.stamp
        ),
    )?;
    fs::write(dir.join("shell"), &shell)?;
    fs::write(dir.join("paquetes.txt"), salida("pacman", &["-Qqe"]))?;
    fs::write(dir.join("aur.txt"), salida("pacman", &["-Qqm"]))?;
    let servicios = [
        "list-unit-files",
        "--state=enabled",
        "--no-legend",
        "--no-pager",
    ];
    fs::write(dir.join("servicios.txt"), salida("systemctl", &servicios))?;
    let mut usuario_srv = vec!["--user"];
    usuario_srv.extend(servicios);
    fs::write(
        dir.join("servicios-usuario.txt"),
        salida("systemctl", &usuario_srv),
    )?;
    let nuevos: Vec<&str> = SISTEMA_PROPIO
        .iter()
        .copied()
        .filter(|r| !existe(&Path::new("/").join(r)))
        .collect();
    fs::write(dir.join("sistema-nuevo.txt"), nuevos.join("\n") + "\n")?;
    Ok(())
}

/// Ejecuta tar aceptando el código 1 («un archivo cambió mientras se leía»).
fn tar(ctx: &mut Ctx, args: &[String], sudo: bool) -> bool {
    let texto = format!("{}tar {}", if sudo { "sudo " } else { "" }, args.join(" "));
    ctx.log_line(&format!("  $ {texto}"));
    let mut cmd = if sudo {
        let mut c = orden_sudo();
        c.arg("tar");
        c
    } else {
        Command::new("tar")
    };
    match cmd.args(args).output() {
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr);
            for l in err.lines().take(20) {
                ctx.log_line(&format!("    {l}"));
            }
            match o.status.code() {
                Some(0) => true,
                Some(1) => {
                    ctx.nota("algún archivo cambió mientras se copiaba (normal con apps abiertas)");
                    true
                }
                _ => false,
            }
        }
        Err(e) => {
            ctx.log_line(&format!("    {e}"));
            false
        }
    }
}

fn copia_sistema(ctx: &mut Ctx) {
    if !ctx.do_sistema {
        ctx.nota("sin sudo: no copio los archivos de sistema (/etc, /boot)");
        return;
    }
    let rutas: Vec<String> = SISTEMA
        .iter()
        .filter(|r| existe(&Path::new("/").join(r)))
        .map(|r| (*r).to_string())
        .collect();
    let destino = ctx
        .home
        .join(format!(".dotfiles-sistema-{}.tar.gz", ctx.stamp));
    let destino_s = destino.to_string_lossy().into_owned();
    let mut args: Vec<String> = vec![
        "-C".into(),
        "/".into(),
        "--ignore-failed-read".into(),
        "-czpf".into(),
        destino_s.clone(),
    ];
    args.extend(rutas);
    let usuario = std::env::var("USER").unwrap_or_default();
    if tar(ctx, &args, true) && ctx.run("chown", &[&usuario, &destino_s], true) {
        ctx.ok(&format!("copia del sistema: {}", destino.display()));
    } else {
        let _ = ctx.run("rm", &["-f", &destino_s], true);
        ctx.aviso("no pude copiar /etc y /boot: sigo, la carpeta personal sí está a salvo");
    }
}

pub fn fase_copia(ctx: &mut Ctx) -> Result<(), String> {
    if !ctx.quiere("copia") {
        return Ok(());
    }
    ctx.fase("Copia de seguridad");
    let existentes = tars(&ctx.home);
    if ctx.applied.exists() && !existentes.is_empty() {
        ctx.ok("ya existe la copia de antes de la primera instalación: no se acumulan más");
        ctx.nota("para volver a como estaba: mac restaurar");
        return Ok(());
    }

    let (mut hay, fuera) = elegir(&ctx.home);
    for (rel, t) in &fuera {
        ctx.nota(&format!(
            "no copio ~/{rel} ({}): MacDots no lo toca",
            humano(*t)
        ));
    }
    if ctx.opts.simular {
        println!("  [sim] copiar {} rutas de tu carpeta personal", hay.len());
        return Ok(());
    }

    let ficha_rel = format!(".local/state/dotfiles/copia-{}", ctx.stamp);
    match ficha(ctx, &ctx.home.join(&ficha_rel)) {
        Ok(()) => hay.push(ficha_rel),
        Err(e) => ctx.aviso(&format!(
            "no pude guardar la lista de paquetes y servicios: {e}"
        )),
    }
    if hay.is_empty() {
        ctx.ok("no hay configuraciones previas que guardar");
        return Ok(());
    }

    let destino = ctx
        .home
        .join(format!(".dotfiles-backup-{}.tar.gz", ctx.stamp));
    let mut args: Vec<String> = vec![
        "-C".into(),
        ctx.home.to_string_lossy().into_owned(),
        "-czpf".into(),
        destino.to_string_lossy().into_owned(),
    ];
    args.extend(EXCLUIR.iter().map(|s| (*s).to_string()));
    args.push("--".into());
    args.extend(hay);
    if tar(ctx, &args, false) {
        let peso = fs::metadata(&destino).map(|m| m.len()).unwrap_or(0);
        ctx.ok(&format!(
            "copia completa: {} ({})",
            destino.display(),
            humano(peso)
        ));
        copia_sistema(ctx);
        ctx.nota("para volver a como estaba: mac restaurar");
        Ok(())
    } else {
        let _ = fs::remove_file(&destino);
        ctx.fallo("no se pudo hacer la copia completa (¿disco lleno?)");
        Err("fallo en la copia de seguridad".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("macdots-copia-{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn copia_toda_config_menos_caches_y_lo_enorme_ajeno() {
        let h = tmp("elegir");
        for d in ["hypr", "waybar", "walker", "omarchy", "nvim", "cache"] {
            fs::create_dir_all(h.join(".config").join(d)).unwrap();
        }
        fs::write(h.join(".bashrc"), "x").unwrap();
        fs::create_dir_all(h.join(".local/share/omarchy")).unwrap();
        let (hay, fuera) = elegir(&h);
        for r in [
            ".config/hypr",
            ".config/waybar",
            ".config/walker",
            ".config/omarchy",
            ".config/nvim",
            ".bashrc",
            ".local/share/omarchy",
        ] {
            assert!(hay.iter().any(|x| x == r), "falta {r}: {hay:?}");
        }
        assert!(!hay.iter().any(|x| x == ".config/cache"));
        assert!(fuera.is_empty());
        let _ = fs::remove_dir_all(&h);
    }

    #[test]
    fn detecta_caches() {
        assert!(es_cache("GPUCache"));
        assert!(es_cache("cache"));
        assert!(!es_cache("hypr"));
    }
}
