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

use macdots_proto::system;

use crate::context::{BINARIOS, Ctx, orden_sudo};
use crate::frase;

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
const OTRAS: [&str; 34] = [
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
    // Datos de KDE Plasma (baloo se deja fuera: es un índice que se regenera).
    ".local/share/kwalletd",
    ".local/share/plasma",
    ".local/share/plasmashell",
    ".local/share/kactivitymanagerd",
    ".local/share/konsole",
    ".local/share/dolphin",
    ".local/share/kxmlgui5",
    ".local/share/knewstuff3",
    ".local/share/color-schemes",
    ".local/share/aurorae",
    ".local/share/kscreen",
    ".local/share/plasma-systemmonitor",
    ".local/share/user-places.xbel",
    ".local/share/recently-used.xbel",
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
const PROPIAS: [&str; 23] = [
    "fish",
    "fontconfig",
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
    "community.url",
    "systemd",
];

/// Archivos de sistema que el instalador puede escribir o cambiar.
pub const SISTEMA: [&str; 63] = [
    "etc/security/faillock.conf",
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
    "etc/pam.d/sddm",
    "var/lib/sddm/state.conf",
    "etc/xdg/autostart",
    "etc/sdboot-manage.conf",
    "etc/ssh/sshd_config",
    "etc/dracut.conf.d",
    "etc/booster.yaml",
    "boot/grub/grub.cfg",
    "boot/efi/limine.conf",
    "boot/efi/limine/limine.conf",
    "boot/efi/EFI/limine/limine.conf",
    "boot/efi/EFI/arch-limine/limine.conf",
    "boot/efi/EFI/BOOT/limine.conf",
    "boot/efi/loader/loader.conf",
    "boot/efi/loader/entries",
    "boot/EFI/arch-limine/limine.conf",
    "efi/limine/limine.conf",
    "efi/EFI/limine/limine.conf",
    "efi/EFI/arch-limine/limine.conf",
    "efi/EFI/BOOT/limine.conf",
    "efi/loader/loader.conf",
    "efi/loader/entries",
    "boot/boot/limine.conf",
    "boot/limine.conf",
    "boot/loader/loader.conf",
    "boot/loader/entries",
    "boot/syslinux/syslinux.cfg",
    "boot/limine/limine.conf",
    "boot/EFI/limine/limine.conf",
    "boot/EFI/BOOT/limine.conf",
    "efi/limine.conf",
    "boot/EFI/refind/refind.conf",
    "boot/efi/EFI/refind/refind.conf",
    "efi/EFI/refind/refind.conf",
];

/// Cachés: se regeneran solas y pesan mucho.
const EXCLUIR: [&str; 13] = [
    "--exclude-caches",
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

/// Qué entra en la copia de la carpeta personal, qué se deja fuera por tamaño
/// y (con KDE, que se copia todo) qué carpetas grandes entran igualmente.
#[allow(clippy::type_complexity)]
fn elegir(home: &Path, kde: bool) -> (Vec<String>, Vec<(String, u64)>, Vec<(String, u64)>) {
    let mut hay = Vec::new();
    let mut fuera = Vec::new();
    let mut grandes = Vec::new();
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
                if !kde {
                    fuera.push((rel, t));
                    continue;
                }
                grandes.push((rel.clone(), t));
            }
        }
        hay.push(rel);
    }
    for rel in SUELTOS.iter().chain(OTRAS.iter()) {
        if existe(&home.join(rel)) {
            hay.push((*rel).to_string());
        }
    }
    if kde {
        // Estado de Plasma: `.local/state/*staterc`.
        let mut estados: Vec<String> = fs::read_dir(home.join(".local/state"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with("staterc"))
            .map(|n| format!(".local/state/{n}"))
            .collect();
        estados.sort();
        hay.extend(estados);
    }
    for nombre in BINARIOS.iter().chain(["mac"].iter()) {
        let rel = format!(".local/bin/{nombre}");
        if existe(&home.join(&rel)) && !hay.iter().any(|h| h == ".local/bin") {
            hay.push(rel);
        }
    }
    (hay, fuera, grandes)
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

/// De estas rutas de `/`, las que existen. Con `sudo`: /boot suele estar cerrado a los demás, y
/// lo que no se ve parecería que no está y se quedaría sin copia.
fn existentes(rutas: &[&str], root: bool) -> Vec<String> {
    if !root {
        return rutas
            .iter()
            .filter(|r| existe(&Path::new("/").join(r)))
            .map(|r| (*r).to_string())
            .collect();
    }
    // Acaba mal en cuanto falta una, pero enseña las demás.
    orden_sudo()
        .args(["ls", "-1d", "--"])
        .args(rutas.iter().map(|r| format!("/{r}")))
        .env("LC_ALL", "C")
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter_map(|l| l.strip_prefix('/'))
                .map(str::to_string)
                .collect()
        })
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
    // Versiones exactas y motivo de instalación (dependencia o explícito).
    fs::write(
        dir.join("paquetes-versiones.txt"),
        salida("pacman", &["-Q"]),
    )?;
    fs::write(dir.join("dependencias.txt"), salida("pacman", &["-Qqd"]))?;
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
    let posibles: Vec<&str> = system::OWN
        .into_iter()
        .flat_map(|r| [Some(r), system::previous(r)])
        .flatten()
        .collect();
    let hay = existentes(&posibles, ctx.do_sistema);
    let nuevos: Vec<&str> = system::OWN
        .into_iter()
        .filter(|r| {
            !hay.iter()
                .any(|h| h == r || Some(h.as_str()) == system::previous(r))
        })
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

/// `true` si la copia del sistema quedó hecha.
fn copia_sistema(ctx: &mut Ctx) -> bool {
    if !ctx.do_sistema {
        ctx.nota("sin sudo: se saltan los pasos de sistema");
        return false;
    }
    let rutas = existentes(&SISTEMA, true);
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
        ctx.ok(frase!(
            "copia del sistema: {destino}",
            destino = destino.display()
        ));
        true
    } else {
        let _ = ctx.run("rm", &["-f", &destino_s], true);
        ctx.fallo("no pude copiar /etc y /boot: no toco el sistema");
        ctx.do_paquetes = false;
        ctx.do_sistema = false;
        ctx.do_rendimiento = false;
        false
    }
}

/// Carpeta con los `.pkg` exactos de lo que se quita.
pub fn carpeta_paquetes(home: &Path, stamp: &str) -> PathBuf {
    home.join(format!(".dotfiles-backup-{stamp}-paquetes"))
}

/// Pura: el paquete `nombre-version-arch.pkg.tar.*` de la caché (sin `.sig`).
fn pkg_en_cache(archivos: &[String], nombre: &str, version: &str) -> Option<String> {
    let prefijo = format!("{nombre}-{version}-");
    archivos
        .iter()
        .find(|a| {
            !a.ends_with(".sig")
                && a.strip_prefix(&prefijo)
                    .is_some_and(|r| r.contains(".pkg.tar") && !r.contains('-'))
        })
        .cloned()
}

/// Pura: de `pacman -Q` (`nombre version`), las versiones de estos nombres.
fn versiones_de(salida: &str, nombres: &[String]) -> Vec<(String, String)> {
    salida
        .lines()
        .filter_map(|l| l.split_once(' '))
        .filter(|(n, _)| nombres.iter().any(|x| x == n))
        .map(|(n, v)| (n.to_string(), v.trim().to_string()))
        .collect()
}

/// Guarda los `.pkg` exactos de lo que se va a quitar. `false` si no se pudo
/// guardar (disco, permisos); un paquete que ya no está en la caché ni en el
/// espejo solo se avisa: al restaurar quedará la versión del repositorio.
fn guardar_paquetes(ctx: &mut Ctx, lista: &[String]) -> bool {
    let dir = carpeta_paquetes(&ctx.home, &ctx.stamp);
    if let Err(e) = fs::create_dir_all(&dir) {
        ctx.aviso(frase!("no pude crear {ruta}: {e}", ruta = dir.display(), e));
        return false;
    }
    let cache: Vec<String> = fs::read_dir("/var/cache/pacman/pkg")
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let versiones = versiones_de(&salida("pacman", &["-Q"]), lista);
    let mut faltan: Vec<&(String, String)> = Vec::new();
    for par in &versiones {
        match pkg_en_cache(&cache, &par.0, &par.1) {
            Some(f) => {
                let origen = Path::new("/var/cache/pacman/pkg").join(&f);
                if let Err(e) = fs::copy(&origen, dir.join(&f)) {
                    ctx.aviso(frase!("no pude guardar {f}: {e}", f, e));
                    return false;
                }
            }
            None => faltan.push(par),
        }
    }
    if !faltan.is_empty() {
        // Los que ya no están en la caché se bajan; con espejo sin esa versión, queda la de repo.
        let dir_s = dir.to_string_lossy().into_owned();
        let nombres: Vec<&str> = faltan.iter().map(|p| p.0.as_str()).collect();
        let mut a = vec!["-Sw", "--noconfirm", "--cachedir", dir_s.as_str()];
        a.extend(&nombres);
        if !ctx.run("pacman", &a, true) {
            for n in &nombres {
                let _ = ctx.run(
                    "pacman",
                    &["-Sw", "--noconfirm", "--cachedir", dir_s.as_str(), n],
                    true,
                );
            }
        }
        let usuario = std::env::var("USER").unwrap_or_default();
        let _ = ctx.run("chown", &["-R", &usuario, &dir_s], true);
        let ahora: Vec<String> = fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        let sin: Vec<&str> = faltan
            .iter()
            .filter(|p| pkg_en_cache(&ahora, &p.0, &p.1).is_none())
            .map(|p| p.0.as_str())
            .collect();
        if !sin.is_empty() {
            ctx.aviso(frase!("{n} paquetes ya no están en su versión exacta (se restaurarán con la del repositorio): {sin}", n = sin.len(), sin = sin.join(" ")));
        }
    }
    ctx.ok(frase!(
        "paquetes de KDE guardados en {dir}",
        dir = dir.display()
    ));
    true
}

/// ¿La copia con esta fecha ya incluye KDE y sus paquetes?
fn copia_incluye_kde(home: &Path, tar: &Path) -> bool {
    let n = tar.file_name().unwrap_or_default().to_string_lossy();
    let Some(stamp) = n
        .strip_prefix(".dotfiles-backup-")
        .and_then(|r| r.strip_suffix(".tar.gz"))
    else {
        return false;
    };
    let ficha = home.join(format!(
        ".local/state/dotfiles/copia-{stamp}/paquetes-versiones.txt"
    ));
    fs::read_to_string(ficha).is_ok_and(|t| t.lines().any(|l| l.starts_with("plasma-workspace ")))
        && carpeta_paquetes(home, stamp).is_dir()
}

pub fn fase_copia(ctx: &mut Ctx) -> Result<(), String> {
    // Con --solo=kde la copia previa a quitar Plasma se hace igualmente.
    let solo_kde = ctx.opts.solo.as_deref() == Some("kde");
    if !ctx.quiere("copia") && !solo_kde {
        return Ok(());
    }
    let kde = crate::phases::kde::hay_kde();
    if solo_kde && !kde {
        return Ok(());
    }
    ctx.fase("Copia de seguridad");
    let existentes = tars(&ctx.home);
    // También si la primera instalación se quedó a medias: la copia buena es la de antes.
    if (ctx.applied.exists() || ctx.manifest.exists()) && !existentes.is_empty() {
        // Con KDE, una copia anterior sin KDE no vale: se hace otra.
        let con_kde = existentes
            .last()
            .is_some_and(|t| copia_incluye_kde(&ctx.home, t));
        if !kde || con_kde {
            ctx.ok("ya existe la copia de antes de la primera instalación: no se acumulan más");
            ctx.nota("para volver a como estaba: mac restaurar");
            ctx.kde_copia_ok = kde && con_kde;
            return Ok(());
        }
        ctx.nota("hay KDE y la copia anterior no lo incluye: hago una nueva");
    }

    let (mut hay, fuera, grandes) = elegir(&ctx.home, kde);
    for (rel, t) in &fuera {
        ctx.nota(frase!(
            "no copio ~/{rel} ({t}): MacDots no lo toca",
            rel,
            t = humano(*t)
        ));
    }
    if !grandes.is_empty() {
        let total: u64 = grandes.iter().map(|g| g.1).sum();
        ctx.aviso(frase!(
            "con KDE se copia todo: {n} carpetas grandes de ~/.config suman {total} ({lista})",
            n = grandes.len(),
            total = humano(total),
            lista = grandes
                .iter()
                .map(|g| g.0.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if ctx.opts.simular {
        println!("  [sim] ~ → {}", hay.len());
        return Ok(());
    }

    let ficha_rel = format!(".local/state/dotfiles/copia-{}", ctx.stamp);
    match ficha(ctx, &ctx.home.join(&ficha_rel)) {
        Ok(()) => hay.push(ficha_rel),
        Err(e) => ctx.aviso(frase!(
            "no pude guardar la lista de paquetes y servicios: {e}",
            e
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
        ctx.ok(frase!(
            "copia completa: {destino} ({peso})",
            destino = destino.display(),
            peso = humano(peso)
        ));
        let sistema_ok = copia_sistema(ctx);
        if kde {
            let lista = crate::phases::kde::paquetes_kde(&ctx.repo);
            let pkgs_ok = guardar_paquetes(ctx, &lista);
            ctx.kde_copia_ok = sistema_ok && pkgs_ok;
            ctx.kde_paquetes = lista;
        }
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
        let (hay, fuera, _) = elegir(&h, false);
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
    fn con_kde_copia_sus_datos() {
        let h = tmp("kde");
        fs::create_dir_all(h.join(".local/share/kwalletd")).unwrap();
        fs::create_dir_all(h.join(".local/share/baloo")).unwrap();
        fs::create_dir_all(h.join(".local/state")).unwrap();
        fs::write(h.join(".local/state/plasmashellstaterc"), "x").unwrap();
        let (hay, _, _) = elegir(&h, true);
        assert!(hay.iter().any(|x| x == ".local/share/kwalletd"));
        assert!(hay.iter().any(|x| x == ".local/state/plasmashellstaterc"));
        assert!(!hay.iter().any(|x| x.contains("baloo")));
        let (sin, _, _) = elegir(&h, false);
        assert!(!sin.iter().any(|x| x.contains("staterc")));
        let _ = fs::remove_dir_all(&h);
    }

    #[test]
    fn busca_el_pkg_exacto() {
        let c: Vec<String> = [
            "kio-6.1.0-1-x86_64.pkg.tar.zst",
            "kio-6.1.0-1-x86_64.pkg.tar.zst.sig",
            "kio-extras-6.1.0-1-x86_64.pkg.tar.zst",
            "kio-6.2.0-1-x86_64.pkg.tar.zst",
        ]
        .map(String::from)
        .into();
        assert_eq!(
            pkg_en_cache(&c, "kio", "6.1.0-1").as_deref(),
            Some("kio-6.1.0-1-x86_64.pkg.tar.zst")
        );
        assert_eq!(pkg_en_cache(&c, "kio", "6.3.0-1"), None);
        let v = versiones_de(
            "kio 6.1.0-1
bash 5.2-1
",
            &["kio".to_string()],
        );
        assert_eq!(v, vec![("kio".to_string(), "6.1.0-1".to_string())]);
    }

    #[test]
    fn detecta_caches() {
        assert!(es_cache("GPUCache"));
        assert!(es_cache("cache"));
        assert!(!es_cache("hypr"));
    }
}
