//! MacDots look for Limine, rEFInd, Syslinux and unified kernel images. It never removes an entry, keeps a copy of the
//! configuration and leaves alone what a signature protects.

use std::fs;
use std::path::Path;

use crate::context::{Ctx, orden_sudo};
use crate::frase;
use crate::phases::grub;
use crate::phases::packages::regenerar_initramfs;
use crate::phases::stability::mb_libres;

/// Places where the EFI partition is usually mounted.
const ESPS: [&str; 3] = ["/boot", "/boot/efi", "/efi"];
const BEGIN: &str = "# >>> MacDots";
const END: &str = "# <<< MacDots";
/// What MacDots comments out in the user's configuration: never deleted.
const OFF: &str = "#macdots# ";
const BACKGROUND: &str = "extras/grub/macdots/background.png";

const LIMINE_THEME: &str = "wallpaper: boot():/macdots/background.png
wallpaper_style: stretched
interface_branding: MacDots
interface_branding_colour: ededed
term_background: ff000000
term_foreground: ededed
interface_help_colour: 8a8a8a
interface_help_colour_bright: ededed
term_palette: 161619;ff6166;46a758;f5a623;52a8ff;bf7af0;0ac7e0;a0a0a0
term_palette_bright: 666666;ff8589;62c073;ffbd4a;7cc0ff;d4a1f8;4cd8eb;ededed
";

pub const SYSLINUX_CONF: &str = "/boot/syslinux/syslinux.cfg";

const SYSLINUX_THEME: &str = "UI vesamenu.c32
MENU TITLE MacDots
MENU BACKGROUND macdots.png
MENU WIDTH 36
MENU MARGIN 1
MENU HSHIFT 4
MENU VSHIFT 4
MENU COLOR border 30;44 #00000000 #00000000 none
MENU COLOR title 1;36;44 #ffededed #00000000 none
MENU COLOR sel 7;37;40 #ff0a0a0a #ffededed none
MENU COLOR unsel 37;44 #ffededed #00000000 none
MENU COLOR tabmsg 31;40 #ff8a8a8a #00000000 none
MENU COLOR timeout_msg 37;40 #ff666666 #00000000 none
MENU COLOR timeout 1;37;40 #ffededed #00000000 none
";

const PRESETS: &str = "/etc/mkinitcpio.d";
const SPLASH: &str = "/usr/share/macdots/splash.bmp";
/// The picture that the preset of Arch suggests for unified kernel images.
const ARCH_SPLASH: &str = "/usr/share/systemd/bootctl/splash-arch.bmp";

/// Other systems that live on the same EFI partition: title and loader.
const OTHERS: [(&str, &str); 3] = [
    ("Windows", "EFI/Microsoft/Boot/bootmgfw.efi"),
    ("macOS (OpenCore)", "EFI/OC/OpenCore.efi"),
    ("Windows (VeraCrypt)", "EFI/VeraCrypt/DcsBoot.efi"),
];

/// Reads a file of the EFI partition, which is often closed to normal users.
fn read(ctx: &Ctx, path: &str) -> Option<Vec<u8>> {
    if let Ok(data) = fs::read(path) {
        return Some(data);
    }
    if ctx.opts.simular {
        return None;
    }
    let output = orden_sudo().args(["cat", "--", path]).output().ok()?;
    output.status.success().then_some(output.stdout)
}

/// `\EFI\limine\limine_x64.efi` of the entry that booted this computer, without the first slash.
fn booted_loader(efibootmgr: &str) -> Option<String> {
    let current = efibootmgr
        .lines()
        .find_map(|line| line.strip_prefix("BootCurrent:"))?
        .trim();
    let entry = efibootmgr
        .lines()
        .find(|line| line.starts_with(&format!("Boot{current}")))?;
    let lower = entry.to_ascii_lowercase();
    let start = lower.find("\\efi\\")?;
    let end = start + lower[start..].find(".efi")? + ".efi".len();
    Some(entry[start + 1..end].replace('\\', "/"))
}

/// Whether someone enrolled the hash of the configuration into Limine: then any change to
/// `limine.conf` stops the boot.
fn enrolled(binary: &[u8]) -> bool {
    const SIGNATURE: &[u8] = b"++CONFIG_B2SUM_SIGNATURE++";
    binary
        .windows(SIGNATURE.len() + 128)
        .filter(|window| window.starts_with(SIGNATURE))
        .any(|window| {
            let hash = &window[SIGNATURE.len()..];
            hash.iter().all(u8::is_ascii_hexdigit) && hash.iter().any(|b| *b != b'0')
        })
}

/// `text` without the blocks that MacDots wrote before.
fn without_ours(text: &str) -> Vec<&str> {
    let mut inside = false;
    text.lines()
        .filter(|line| {
            if line.starts_with(BEGIN) {
                inside = true;
            }
            let keep = !inside;
            if line.starts_with(END) {
                inside = false;
            }
            keep
        })
        .collect()
}

/// `limine.conf` with the theme among the global options and the missing systems at the end.
fn limine_conf(actual: &str, others: &[(&str, &str)]) -> String {
    let lines = without_ours(actual);
    let first_entry = lines
        .iter()
        .position(|line| line.trim_start().starts_with('/'))
        .unwrap_or(lines.len());
    let ours: Vec<&str> = LIMINE_THEME
        .lines()
        .filter_map(|line| line.split(':').next())
        .collect();
    let mut out = format!("{BEGIN}\n{LIMINE_THEME}{END}\n");
    for (index, line) in lines.iter().enumerate() {
        let key = line
            .split(':')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        // A second wallpaper would make Limine pick one at random.
        if index < first_entry && line.contains(':') && ours.contains(&key.as_str()) {
            out.push_str(OFF);
        }
        out.push_str(line);
        out.push('\n');
    }
    let existing = lines.join("\n").to_ascii_lowercase();
    let missing: Vec<_> = others
        .iter()
        .filter(|(_, path)| !existing.contains(&path.to_ascii_lowercase()))
        .collect();
    if !missing.is_empty() {
        out.push_str(&format!("{BEGIN}\n"));
        for (title, path) in missing {
            out.push_str(&format!(
                "/{title}\n    protocol: efi\n    path: boot():/{path}\n"
            ));
        }
        out.push_str(&format!("{END}\n"));
    }
    out
}

/// `refind.conf` with the include at the end, where it wins over what is above.
fn refind_conf(actual: &str) -> String {
    let mut out = without_ours(actual).join("\n");
    out.push_str(&format!("\n{BEGIN}\ninclude macdots.conf\n{END}\n"));
    out
}

/// Copies a file of the project to the EFI partition. `cp` and not `install`: FAT has no modes.
fn copy(ctx: &mut Ctx, source: &str, target: &str) -> bool {
    let source = ctx.repo.join(source).to_string_lossy().into_owned();
    ctx.run("cp", &["--", &source, target], true)
}

/// Keeps the first configuration aside and writes the new one.
fn replace(ctx: &mut Ctx, path: &str, text: &str) -> bool {
    let backup = format!("{path}.macdots-backup");
    if !ctx.run("cp", &["-n", "--", path, &backup], true) {
        return false;
    }
    if ctx.opts.simular {
        return true;
    }
    let dir = ctx.home.join(".local/state/dotfiles");
    let draft = dir.join("loader.conf.new");
    if let Err(error) = fs::create_dir_all(&dir).and_then(|()| fs::write(&draft, text)) {
        ctx.fallo(frase!(
            "no pude preparar {ruta}: {e}",
            ruta = path,
            e = error
        ));
        return false;
    }
    let done = ctx.run("cp", &["--", &draft.to_string_lossy(), path], true);
    // A leftover draft is harmless: the next run writes over it.
    let _ = fs::remove_file(&draft);
    done
}

pub fn limine(ctx: &mut Ctx) {
    if grub::arranque_seguro() {
        ctx.nota("arranque seguro: Limine protege su configuración, no la toco");
        return;
    }
    let loader = booted_loader(&grub::orden("efibootmgr", &[]));
    let found = loader.as_deref().and_then(|loader| {
        ESPS.iter().find_map(|esp| {
            read(ctx, &format!("{esp}/{loader}")).map(|binary| (*esp, loader, binary))
        })
    });
    let Some((esp, loader, binary)) = found else {
        ctx.nota("Limine: no encuentro el programa que arrancó, no toco su configuración");
        return;
    };
    if enrolled(&binary) {
        ctx.nota("Limine lleva grabada la suma de su configuración: no la toco");
        return;
    }
    // The order in which Limine itself looks for it.
    let beside = loader.rsplit_once('/').map_or("", |(dir, _)| dir);
    let found = [
        format!("{beside}/limine.conf"),
        "boot/limine/limine.conf".into(),
        "boot/limine.conf".into(),
        "limine/limine.conf".into(),
        "limine.conf".into(),
    ]
    .iter()
    .find_map(|name| {
        let path = format!("{esp}/{name}");
        read(ctx, &path).map(|data| (path, data))
    });
    let Some((path, data)) = found else {
        ctx.nota(frase!("no encuentro {ruta}", ruta = "limine.conf"));
        return;
    };
    let Ok(actual) = String::from_utf8(data) else {
        ctx.aviso(frase!("{path} no es texto: no lo toco", path));
        return;
    };
    let others: Vec<_> = OTHERS
        .into_iter()
        .filter(|(_, loader)| read(ctx, &format!("{esp}/{loader}")).is_some())
        .collect();
    let new = limine_conf(&actual, &others);
    if new == actual {
        return;
    }
    let dir = format!("{esp}/macdots");
    if ctx.run("mkdir", &["-p", &dir], true)
        && copy(ctx, BACKGROUND, &format!("{dir}/background.png"))
        && replace(ctx, &path, &new)
    {
        ctx.ok("menú de Limine con el tema MacDots");
    }
}

pub fn refind(ctx: &mut Ctx) {
    let found = ESPS.iter().find_map(|esp| {
        let dir = format!("{esp}/EFI/refind");
        read(ctx, &format!("{dir}/refind.conf")).map(|data| (dir, data))
    });
    let Some((dir, data)) = found else {
        ctx.nota(frase!("no encuentro {ruta}", ruta = "refind.conf"));
        return;
    };
    let path = format!("{dir}/refind.conf");
    let Ok(actual) = String::from_utf8(data) else {
        ctx.aviso(frase!("{path} no es texto: no lo toco", path));
        return;
    };
    // The theme file and its folder of images, next to rEFInd.
    let theme = format!("{}/.", ctx.repo.join("extras/refind").display());
    let copied = ctx.run("cp", &["-r", "--", &theme, &dir], true);
    let new = refind_conf(&actual);
    if copied && (new == actual || replace(ctx, &path, &new)) {
        ctx.ok("menú de rEFInd con el tema MacDots; los USB y otros sistemas los detecta él");
    }
}

/// `syslinux.cfg` with our menu on top and the previous look commented out.
fn syslinux_conf(actual: &str) -> String {
    let ours: Vec<Vec<&str>> = SYSLINUX_THEME
        .lines()
        .map(|line| line.split_whitespace().take(2).collect())
        .collect();
    let mut out = format!("{BEGIN}\n{SYSLINUX_THEME}{END}\n");
    for line in without_ours(actual) {
        let words: Vec<_> = line
            .split_whitespace()
            .take(2)
            .map(str::to_ascii_uppercase)
            .collect();
        let replaced = match words.first().map(String::as_str) {
            Some("UI") => true,
            Some("MENU") => words.get(1).is_some_and(|word| {
                word == "RESOLUTION"
                    || ours
                        .iter()
                        .any(|o| o[0] == "MENU" && o[1].eq_ignore_ascii_case(word))
            }),
            _ => false,
        };
        if replaced {
            out.push_str(OFF);
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

pub fn syslinux(ctx: &mut Ctx) {
    // Without this module the new menu would not load.
    if !Path::new("/boot/syslinux/vesamenu.c32").is_file() {
        ctx.nota("Syslinux sin vesamenu.c32: su menú se queda como está");
        return;
    }
    let Some(actual) = read(ctx, SYSLINUX_CONF).and_then(|data| String::from_utf8(data).ok())
    else {
        ctx.nota("Syslinux: no puedo leer syslinux.cfg, no lo toco");
        return;
    };
    let new = syslinux_conf(&actual);
    if new != actual
        && copy(
            ctx,
            "extras/syslinux/macdots.png",
            "/boot/syslinux/macdots.png",
        )
        && replace(ctx, SYSLINUX_CONF, &new)
    {
        ctx.ok("menú de Syslinux con el tema MacDots");
    }
}

/// A preset of mkinitcpio that shows our picture. `None` if it builds no unified image or
/// the user already chose one.
fn preset_with_splash(actual: &str) -> Option<String> {
    let lines = without_ours(actual);
    let sets = |line: &str, suffix: &str| {
        !line.starts_with('#')
            && line
                .split_once('=')
                .is_some_and(|(key, _)| key.ends_with(suffix))
    };
    if !lines.iter().any(|line| sets(line, "_uki"))
        || lines.iter().any(|line| sets(line, "_splash"))
    {
        return None;
    }
    let mut out = String::new();
    for line in lines {
        if sets(line, "_options") {
            out.push_str(&line.replace(ARCH_SPLASH, SPLASH));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out.push_str(&format!("{BEGIN}\nALL_splash=\"{SPLASH}\"\n{END}\n"));
    Some(out)
}

/// The logo of a unified kernel image (EFI stub, systemd-boot, rEFInd, Limine).
pub fn uki(ctx: &mut Ctx) {
    let changes: Vec<(String, String, String)> = fs::read_dir(PRESETS)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "preset"))
        .filter_map(|path| {
            let actual = fs::read_to_string(&path).ok()?;
            let new = preset_with_splash(&actual)?;
            (new != actual).then(|| (path.to_string_lossy().into_owned(), actual, new))
        })
        .collect();
    if changes.is_empty() {
        return;
    }
    // A half written image does not boot.
    if ESPS
        .iter()
        .any(|esp| mb_libres(esp).is_some_and(|mb| mb < 100))
    {
        ctx.aviso("menos de 100 MB libres para la imagen del kernel: la dejo sin logo");
        return;
    }
    let source = ctx.repo.join("extras/uki/macdots.bmp");
    if !ctx.run(
        "install",
        &["-Dm644", &source.to_string_lossy(), SPLASH],
        true,
    ) {
        return;
    }
    let written = changes.iter().all(|(path, _, new)| replace(ctx, path, new));
    if written && regenerar_initramfs(ctx) {
        ctx.ok("imagen unificada del kernel con el logo MacDots");
        return;
    }
    for (path, actual, _) in &changes {
        replace(ctx, path, actual);
    }
    if regenerar_initramfs(ctx) {
        ctx.fallo("no pude poner el logo en la imagen del kernel: deshecho");
    } else {
        ctx.fallo("la imagen del kernel quedó sin regenerar, NO reinicies sin ejecutar sudo mkinitcpio -P");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limine_keeps_entries_and_is_stable() {
        let original = "timeout: 5\nwallpaper: boot():/old.png\n/Linux\n    protocol: linux\n";
        let windows = [OTHERS[0]];
        let new = limine_conf(original, &windows);
        assert!(new.contains("#macdots# wallpaper: boot():/old.png\n"));
        assert!(new.contains("timeout: 5\n"));
        assert!(new.contains("/Linux\n    protocol: linux\n"));
        assert!(new.contains("/Windows\n    protocol: efi\n"));
        assert!(new.find("interface_branding") < new.find("/Linux"));
        assert_eq!(limine_conf(&new, &windows), new);
    }

    #[test]
    fn limine_does_not_repeat_a_system_already_listed() {
        let original = "/Win\n    path: boot():/EFI/MICROSOFT/Boot/bootmgfw.efi\n";
        assert!(!limine_conf(original, &[OTHERS[0]]).contains("/Windows"));
    }

    #[test]
    fn refind_includes_the_theme_once() {
        let new = refind_conf("timeout 5\n");
        assert_eq!(new.matches("include macdots.conf").count(), 1);
        assert_eq!(refind_conf(&new), new);
    }

    #[test]
    fn syslinux_replaces_the_look_and_keeps_entries() {
        let original = "UI menu.c32\nMENU TITLE Arch\nLABEL arch\n  MENU LABEL Arch\n";
        let new = syslinux_conf(original);
        assert!(new.contains("#macdots# UI menu.c32\n#macdots# MENU TITLE Arch\n"));
        assert!(new.contains("LABEL arch\n  MENU LABEL Arch\n"));
        assert_eq!(syslinux_conf(&new), new);
    }

    #[test]
    fn a_preset_gets_the_splash_only_for_unified_images() {
        assert!(preset_with_splash("default_image=\"/boot/x.img\"\n#default_uki=x\n").is_none());
        assert!(preset_with_splash("default_uki=x\nALL_splash=mine\n").is_none());
        let original = format!("default_uki=x\ndefault_options=\"--splash {ARCH_SPLASH}\"\n");
        let new = preset_with_splash(&original).unwrap();
        assert!(!new.contains(ARCH_SPLASH));
        assert!(new.contains(&format!("ALL_splash=\"{SPLASH}\"")));
        assert_eq!(preset_with_splash(&new).unwrap(), new);
    }

    #[test]
    fn detects_an_enrolled_configuration() {
        let binary = |digit: &str| {
            format!("xx++CONFIG_B2SUM_SIGNATURE++{}yy", digit.repeat(128)).into_bytes()
        };
        assert!(!enrolled(&binary("0")));
        assert!(enrolled(&binary("a")));
    }

    #[test]
    fn finds_the_loader_that_booted() {
        let output =
            "BootCurrent: 0002\nBoot0002* Limine\tHD(1,GPT)/\\EFI\\limine\\limine_x64.efi\n";
        assert_eq!(
            booted_loader(output).as_deref(),
            Some("EFI/limine/limine_x64.efi")
        );
    }
}
