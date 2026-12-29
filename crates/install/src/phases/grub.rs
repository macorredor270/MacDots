//! Menú de GRUB: tema con logos, USBs arrancables, detección de sistemas y la
//! animación de entrada. Nunca quita entradas: solo añade y avisa.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::context::{Ctx, which};
use crate::frase;
use crate::phases::packages::{escribir_root, escribir_root_modo, instalar_pacman};

const TEMA: &str = "/boot/grub/themes/macdots";
const CFG: &str = "/boot/grub/grub.cfg";
const DEFAULT: &str = "/etc/default/grub";
const GRUB_D: &str = "/etc/grub.d";
const GENERADOR: &str = "/etc/grub.d/99_macdots";
/// Copias fuera de /etc/grub.d: allí una copia ejecutable duplicaría entradas.
const GUARDADO: &str = "/var/lib/macdots";
const SUBCARPETAS: [&str; 3] = ["", "icons", "intro"];

/// Gestor que ha arrancado este equipo cuando no es GRUB. Es frecuente que
/// quede un /boot/grub sin usar junto a Limine o systemd-boot.
fn gestor_de(efibootmgr: &str) -> Option<&'static str> {
    let actual = efibootmgr
        .lines()
        .find_map(|l| l.strip_prefix("BootCurrent:"))?
        .trim();
    let entrada = efibootmgr
        .lines()
        .find(|l| l.starts_with(&format!("Boot{actual}")))?
        .to_lowercase();
    [
        ("limine", "Limine"),
        ("systemd", "systemd-boot"),
        ("refind", "rEFInd"),
    ]
    .iter()
    .find(|(pista, _)| entrada.contains(pista))
    .map(|(_, nombre)| *nombre)
}

pub fn gestor_ajeno() -> Option<&'static str> {
    gestor_de(&orden("efibootmgr", &[]))
}

pub fn hay_grub() -> bool {
    Path::new("/boot/grub").is_dir() && which("grub-mkconfig").is_some() && gestor_ajeno().is_none()
}

/// Con arranque seguro GRUB rechaza módulos sueltos (tema incluido).
pub fn arranque_seguro() -> bool {
    fs::read_dir("/sys/firmware/efi/efivars")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("SecureBoot-"))
        .any(|e| fs::read(e.path()).is_ok_and(|v| v.last() == Some(&1)))
}

/// Módulos que el tema necesita. Con arranque seguro GRUB no carga módulos
/// sueltos (`insmod` está prohibido), así que tienen que ir dentro de la imagen.
const MODULOS_DEL_TEMA: [&str; 5] = ["gfxmenu", "gfxterm", "png", "font", "all_video"];

/// Nombres de los módulos incrustados en una imagen EFI de GRUB: sección PE
/// `mods` → `grub_module_info` («mimg») → cada objeto ELF y su `.modname`.
fn modulos_incrustados(imagen: &[u8]) -> Option<Vec<String>> {
    let u16_ = |d: &[u8], o: usize| Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?));
    let u32_ = |d: &[u8], o: usize| Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?));
    let u64_ = |d: &[u8], o: usize| Some(u64::from_le_bytes(d.get(o..o + 8)?.try_into().ok()?));

    let pe = u32_(imagen, 0x3c)? as usize;
    let secciones = u16_(imagen, pe + 6)? as usize;
    let tabla = pe + 24 + u16_(imagen, pe + 20)? as usize;
    let mods = (0..secciones).find_map(|i| {
        let s = tabla + 40 * i;
        let nombre = imagen.get(s..s + 8)?;
        if nombre.split(|b| *b == 0).next()? != b"mods" {
            return None;
        }
        let tam = u32_(imagen, s + 16)? as usize;
        let ini = u32_(imagen, s + 20)? as usize;
        imagen.get(ini..ini + tam)
    })?;
    if u32_(mods, 0)? != 0x676d_696d {
        return None;
    }
    let (mut p, fin) = (
        u64_(mods, 8)? as usize,
        (u64_(mods, 16)? as usize).min(mods.len()),
    );
    let mut nombres = Vec::new();
    while p + 8 <= fin {
        let (tipo, tam) = (u32_(mods, p)?, u32_(mods, p + 4)? as usize);
        if tam < 8 {
            break;
        }
        // Tipo 0: módulo ELF.
        if let (0, Some(elf)) = (tipo, mods.get(p + 8..p + tam)) {
            let shoff = u64_(elf, 0x28)? as usize;
            let (shent, shnum, shstr) = (
                u16_(elf, 0x3a)? as usize,
                u16_(elf, 0x3c)? as usize,
                u16_(elf, 0x3e)? as usize,
            );
            let sec = |j: usize| {
                let b = shoff + j * shent;
                Some((
                    u32_(elf, b)? as usize,
                    u64_(elf, b + 24)? as usize,
                    u64_(elf, b + 32)? as usize,
                ))
            };
            let (_, str_off, _) = sec(shstr)?;
            for j in 0..shnum {
                let (n, off, tam) = sec(j)?;
                let nombre = elf.get(str_off + n..)?.split(|b| *b == 0).next()?;
                if nombre == b".modname" {
                    let m = elf.get(off..off + tam)?.split(|b| *b == 0).next()?;
                    nombres.push(String::from_utf8_lossy(m).into_owned());
                }
            }
        }
        p += tam;
    }
    Some(nombres)
}

/// Ruta del cargador de la entrada BootCurrent, dentro de la ESP (`\EFI\X\Y.EFI`).
fn cargador_actual(efibootmgr: &str) -> Option<String> {
    let actual = efibootmgr
        .lines()
        .find_map(|l| l.strip_prefix("BootCurrent:"))?
        .trim();
    let linea = efibootmgr
        .lines()
        .find(|l| l.starts_with(&format!("Boot{actual}")))?;
    let i = linea.find(")/\\")? + 2;
    let ruta = &linea[i..];
    let fin = ruta.to_ascii_lowercase().find(".efi")? + 4;
    Some(ruta[..fin].to_string())
}

/// Busca una ruta de la ESP sin distinguir mayúsculas (FAT no las distingue).
fn en_esp(esp: &Path, ruta: &str) -> Option<PathBuf> {
    let mut p = esp.to_path_buf();
    for parte in ruta.split('\\').filter(|s| !s.is_empty()) {
        p = fs::read_dir(&p)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(parte))?
            .path();
    }
    Some(p)
}

/// ¿El GRUB que ha arrancado este equipo puede dibujar el tema con arranque
/// seguro? Sí, si lleva dentro los módulos del tema (por ejemplo, el GRUB que
/// arranca a través de shim con los módulos incrustados). Si no se puede
/// saber, se responde que no, como antes.
pub fn tema_con_arranque_seguro() -> bool {
    let Some(ruta) = cargador_actual(&orden("efibootmgr", &[])) else {
        return false;
    };
    ["/boot", "/boot/efi", "/efi"].iter().any(|esp| {
        let Some(mut archivo) = en_esp(Path::new(esp), &ruta) else {
            return false;
        };
        // shim arranca el grubx64.efi de su misma carpeta.
        let nombre = archivo
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        if nombre.starts_with("shim") {
            match archivo.parent().and_then(|d| en_esp(d, "grubx64.efi")) {
                Some(g) => archivo = g,
                None => return false,
            }
        }
        fs::read(&archivo)
            .ok()
            .and_then(|d| modulos_incrustados(&d))
            .is_some_and(|m| MODULOS_DEL_TEMA.iter().all(|x| m.iter().any(|y| y == x)))
    })
}

/// Alto en píxeles de la pantalla integrada del portátil, si la hay.
pub fn alto_del_panel() -> Option<u32> {
    fs::read_dir("/sys/class/drm")
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains("-eDP-"))
        .find_map(|e| {
            let modos = fs::read_to_string(e.path().join("modes")).ok()?;
            modos.lines().next()?.split_once('x')?.1.parse().ok()
        })
}

/// En pantallas muy densas el texto de GRUB sale diminuto y la entrada lenta:
/// se pide un modo menor, salvo que ya haya uno elegido a mano.
pub fn gfxmode_legible(grub: &str, alto: Option<u32>) -> String {
    let propio = grub.lines().any(|l| {
        l.trim_start()
            .strip_prefix("GRUB_GFXMODE=")
            .is_some_and(|v| v.trim_matches(['"', '\'']) != "auto")
    });
    if propio || alto.is_none_or(|a| a < 1600) {
        return grub.to_string();
    }
    let linea = "GRUB_GFXMODE=\"1920x1200,1920x1080,auto\"";
    let mut lineas: Vec<&str> = grub
        .lines()
        .filter(|l| !l.trim_start().starts_with("GRUB_GFXMODE="))
        .collect();
    lineas.push(linea);
    lineas.join("\n") + "\n"
}

pub(crate) fn orden(programa: &str, args: &[&str]) -> String {
    Command::new(programa)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// Sistema al que corresponde una entrada escrita a mano, por su título.
fn clase_de(titulo: &str) -> Option<&'static str> {
    let t = titulo.to_lowercase();
    [
        ("macos", "macos"),
        ("mac os", "macos"),
        ("windows", "windows"),
        ("ubuntu", "ubuntu"),
        ("debian", "debian"),
        ("fedora", "fedora"),
        ("arch linux", "arch"),
    ]
    .iter()
    .find(|(pista, _)| t.contains(pista))
    .map(|(_, clase)| *clase)
}

/// (sangría, comilla, título, resto) de una línea `menuentry`.
fn entrada(linea: &str) -> Option<(&str, char, &str, &str)> {
    let sin = linea.trim_start();
    let resto = sin.strip_prefix("menuentry ")?;
    let comilla = resto.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let fin = resto[1..].find(comilla)?;
    Some((
        &linea[..linea.len() - sin.len()],
        comilla,
        &resto[1..=fin],
        &resto[fin + 2..],
    ))
}

/// Añade `--class` a las entradas propias para que salga su logo.
fn con_clases(script: &str) -> String {
    let lineas: Vec<String> = script
        .lines()
        .map(|l| match entrada(l) {
            Some((sangria, q, titulo, cola)) => match clase_de(titulo) {
                Some(c) if !cola.contains(&format!("--class {c}")) => {
                    format!("{sangria}menuentry {q}{titulo}{q} --class {c}{cola}")
                }
                _ => l.to_string(),
            },
            None => l.to_string(),
        })
        .collect();
    lineas.join("\n") + "\n"
}

/// Títulos de macOS y Windows de un menú ya generado.
fn otros_sistemas(cfg: &str) -> Vec<&str> {
    cfg.lines()
        .filter_map(|l| entrada(l).map(|e| e.2))
        .filter(|t| matches!(clase_de(t), Some("macos" | "windows")))
        .collect()
}

/// `true` si algún disco tiene algo que pueda ser un Windows instalado.
fn hay_windows(lsblk: &str) -> bool {
    let t = lsblk.to_lowercase();
    [
        "ntfs",
        "bitlocker",
        "refs",
        "microsoft basic data",
        "microsoft reserved",
    ]
    .iter()
    .any(|p| t.contains(p))
}

/// Añade `clave=valor` solo si la clave no está definida: lo que haya, manda.
fn si_falta(grub: &str, clave: &str, valor: &str) -> String {
    let inicio = format!("{clave}=");
    if grub.lines().any(|l| l.trim_start().starts_with(&inicio)) {
        return grub.to_string();
    }
    format!("{}\n{clave}={valor}\n", grub.trim_end())
}

/// Que el menú liste los demás sistemas, y no un Windows que ya no existe.
pub fn detectar_sistemas(ctx: &mut Ctx, grub: &str) -> String {
    // El menú de un USB no debe listar los sistemas del equipo en el que está hoy.
    if ctx.usb.is_some() {
        return si_falta(grub, "GRUB_DISABLE_OS_PROBER", "true");
    }
    let mut nuevo = si_falta(grub, "GRUB_DISABLE_OS_PROBER", "false");
    if nuevo != grub {
        instalar_pacman(ctx, &["os-prober".to_string()]);
    }
    let resto = ["/boot", "/boot/efi", "/efi"]
        .iter()
        .map(|esp| Path::new(esp).join("EFI/Microsoft/Boot/bootmgfw.efi"))
        .find(|p| p.is_file());
    if let Some(cargador) = resto {
        let discos = orden("lsblk", &["-nro", "FSTYPE,PARTTYPENAME"]);
        let uuid = orden(
            "findmnt",
            &["-no", "UUID", "-T", &cargador.to_string_lossy()],
        );
        let uuid = uuid.trim();
        if !discos.is_empty() && !hay_windows(&discos) && !uuid.is_empty() {
            ctx.aviso("queda el arranque de un Windows que ya no está: lo oculto del menú");
            nuevo = si_falta(
                &nuevo,
                "GRUB_OS_PROBER_SKIP_LIST",
                &format!("\"{uuid}@/EFI/Microsoft/Boot/bootmgfw.efi\""),
            );
        }
    }
    nuevo
}

fn difiere(origen: &Path, destino: &Path) -> bool {
    let archivos = |d: &Path| -> Vec<PathBuf> {
        fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect()
    };
    SUBCARPETAS.iter().any(|sub| {
        let (o, d) = (origen.join(sub), destino.join(sub));
        let propios = archivos(&o);
        archivos(&d).len() != propios.len()
            || propios
                .iter()
                .any(|p| fs::read(p).ok() != p.file_name().and_then(|n| fs::read(d.join(n)).ok()))
    })
}

/// theme.txt con las frases traducidas y, en CJK, con su fuente.
fn tema_traducido(tema: &str, textos: &[(String, String)], idioma: &str) -> String {
    let mut out = tema.to_string();
    for (es, propio) in textos {
        out = out.replace(&format!("\"{es}\""), &format!("\"{propio}\""));
    }
    if matches!(idioma, "zh" | "ja" | "ko") {
        out = out.replace("\"MacDots Regular ", "\"MacDots CJK Regular ");
    }
    out
}

/// El tema tal como irá a /boot. Se prepara en tu carpeta, no en /tmp: de ahí
/// lo copia `sudo`.
fn preparar_tema(ctx: &Ctx) -> std::io::Result<PathBuf> {
    let origen = ctx.repo.join("extras/grub/macdots");
    let destino = ctx.home.join(".local/state/dotfiles/grub-theme");
    let idioma = crate::language::elegido(&ctx.home);
    let textos = crate::language::textos_grub(&ctx.repo, idioma);
    let _ = fs::remove_dir_all(&destino);
    for sub in SUBCARPETAS {
        fs::create_dir_all(destino.join(sub))?;
        for e in fs::read_dir(origen.join(sub))?.flatten() {
            let nombre = e.file_name().to_string_lossy().into_owned();
            // De las fuentes CJK solo va la del idioma elegido.
            if !e.path().is_file()
                || (nombre.starts_with("cjk-") && !nombre.starts_with(&format!("cjk-{idioma}")))
            {
                continue;
            }
            fs::copy(e.path(), destino.join(sub).join(&nombre))?;
        }
    }
    let tema = fs::read_to_string(origen.join("theme.txt"))?;
    fs::write(
        destino.join("theme.txt"),
        tema_traducido(&tema, &textos, idioma),
    )?;
    // Líneas que lee /etc/grub.d/99_macdots: «buscar USB» y «no hay USB».
    let de = |es: &str| {
        textos
            .iter()
            .find(|(k, _)| k == es)
            .map_or(es, |(_, v)| v.as_str())
            .to_string()
    };
    fs::write(
        destino.join("textos"),
        format!(
            "{}\n{}\n",
            de("Buscar más USB…"),
            de("No hay ningún USB arrancable")
        ),
    )?;
    Ok(destino)
}

/// `grub-mkconfig` titula sus entradas («Opciones avanzadas…») según LANGUAGE.
/// Una línea propia en /etc/default/grub la fija también tras cada kernel nuevo.
pub fn idioma_de_entradas(grub: &str, idioma: &str, sistema: &str) -> String {
    const MARCA: &str = "# macdots: idioma del menú";
    let mut lineas: Vec<String> = grub
        .lines()
        .filter(|l| !l.ends_with(MARCA))
        .map(String::from)
        .collect();
    if idioma != sistema {
        lineas.push(format!("export LANGUAGE={idioma} {MARCA}"));
    }
    lineas.join("\n") + "\n"
}

/// Copia el tema a /boot. Con `cp`, porque /boot suele ser vfat y no admite los
/// permisos de `install`. Devuelve (listo, hubo cambios).
pub fn copiar_tema(ctx: &mut Ctx) -> (bool, bool) {
    let origen = match preparar_tema(ctx) {
        Ok(o) => o,
        Err(e) => {
            ctx.fallo(frase!("no pude preparar el tema de GRUB: {e}", e));
            return (false, false);
        }
    };
    if !difiere(&origen, Path::new(TEMA)) {
        return (true, false);
    }
    // Carpeta propia: se rehace entera para no dejar fotogramas viejos.
    let mut ok = ctx.run("rm", &["-rf", TEMA], true);
    for sub in SUBCARPETAS {
        let destino = format!("{TEMA}/{sub}");
        let archivos: Vec<String> = fs::read_dir(origen.join(sub))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_file())
            .map(|e| e.path().to_string_lossy().into_owned())
            .collect();
        let mut args: Vec<&str> = archivos.iter().map(String::as_str).collect();
        args.push(&destino);
        ok = ok && ctx.run("mkdir", &["-p", &destino], true) && ctx.run("cp", &args, true);
    }
    if !ok {
        ctx.fallo("no pude copiar el tema de GRUB a /boot: el menú queda como estaba");
    }
    (ok, true)
}

/// Instala el generador y pone logo a las entradas escritas a mano.
pub fn preparar_entradas(ctx: &mut Ctx) -> bool {
    let mut cambiado = false;
    let origen = ctx.repo.join("extras/grub/99_macdots");
    if fs::read(&origen).ok() != fs::read(GENERADOR).ok() {
        cambiado = ctx.run(
            "install",
            &["-Dm", "755", &origen.to_string_lossy(), GENERADOR],
            true,
        );
    }
    let propias: Vec<PathBuf> = fs::read_dir(GRUB_D)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    for ruta in propias {
        let Ok(actual) = fs::read_to_string(&ruta) else {
            continue;
        };
        // Solo archivos de entradas a mano («exec tail»), no los generadores.
        if !actual.lines().any(|l| l.starts_with("exec tail")) {
            continue;
        }
        let nuevo = con_clases(&actual);
        if nuevo.trim_end() == actual.trim_end() {
            continue;
        }
        let Some(nombre) = ruta.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let ruta = ruta.to_string_lossy().into_owned();
        let copia = format!("{GUARDADO}/grub.d/{nombre}");
        if ctx.run("mkdir", &["-p", &format!("{GUARDADO}/grub.d")], true)
            && ctx.run("cp", &["-n", &ruta, &copia], true)
        {
            escribir_root_modo(ctx, &ruta, &nuevo, "755");
            cambiado = true;
        }
    }
    cambiado
}

/// Regenera el menú y comprueba que no se haya perdido ningún otro sistema.
pub fn regenerar(ctx: &mut Ctx, ajustes: Option<&str>) -> bool {
    let antes = fs::read_to_string(CFG).unwrap_or_default();
    let copia = format!("{GUARDADO}/grub.cfg.antes");
    if ctx.run("mkdir", &["-p", GUARDADO], true) {
        ctx.run("cp", &[CFG, &copia], true);
    }
    if let Some(nuevo) = ajustes {
        let original = format!("{DEFAULT}.macdots-backup");
        if !ctx.run("cp", &["-n", DEFAULT, &original], true) {
            return false;
        }
        escribir_root(ctx, DEFAULT, nuevo);
    }
    // grub-mkconfig revisa la sintaxis y solo reemplaza el menú si es válida.
    if !ctx.run("grub-mkconfig", &["-o", CFG], true) {
        ctx.fallo(frase!(
            "no pude regenerar el menú de GRUB: ejecuta {orden}",
            orden = "sudo grub-mkconfig -o /boot/grub/grub.cfg"
        ));
        return false;
    }
    let despues = fs::read_to_string(CFG).unwrap_or_default();
    let perdidos: Vec<&str> = otros_sistemas(&antes)
        .into_iter()
        .filter(|t| !ctx.opts.simular && !otros_sistemas(&despues).contains(t))
        .collect();
    if !perdidos.is_empty() {
        ctx.fallo(frase!(
            "el menú de GRUB perdió {perdidos}: el anterior está en {copia}",
            copia,
            perdidos = perdidos.join(", ")
        ));
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pone_logo_a_las_entradas_a_mano_sin_repetirlo() {
        let s = "exec tail -n +3 $0\nmenuentry \"macOS (OpenCore)\" --class os {\n  x\n}\n";
        let n = con_clases(s);
        assert!(n.contains("menuentry \"macOS (OpenCore)\" --class macos --class os {"));
        assert_eq!(con_clases(&n), n);
        let otra = "menuentry 'Mi cosa' {\n";
        assert_eq!(con_clases(otra), otra);
    }

    #[test]
    fn traduce_el_tema_y_fija_el_idioma_de_las_entradas() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let tema = fs::read_to_string(repo.join("extras/grub/macdots/theme.txt")).unwrap();
        for idioma in crate::language::IDIOMAS.into_iter().skip(1) {
            let textos = crate::language::textos_grub(&repo, idioma);
            assert_eq!(textos.len(), 4, "{idioma}");
            let t = tema_traducido(&tema, &textos, idioma);
            assert!(
                !t.contains("Arranca solo") && !t.contains("Intro arrancar"),
                "{idioma}"
            );
            assert_eq!(
                t.contains("MacDots CJK"),
                ["zh", "ja", "ko"].contains(&idioma)
            );
            let con_fuente = ["zh", "ja", "ko"].contains(&idioma);
            let fuente = repo.join(format!("extras/grub/macdots/cjk-{idioma}22.pf2"));
            assert_eq!(fuente.is_file(), con_fuente, "{idioma}");
        }
        assert_eq!(
            tema_traducido(&tema, &crate::language::textos_grub(&repo, "es"), "es"),
            tema
        );
        let g = idioma_de_entradas("A=1\n", "de", "es");
        assert!(g.contains("export LANGUAGE=de "));
        assert_eq!(idioma_de_entradas(&g, "de", "es"), g);
        assert_eq!(idioma_de_entradas(&g, "es", "es"), "A=1\n");
    }

    #[test]
    fn distingue_windows_de_verdad() {
        assert!(hay_windows("ntfs Microsoft basic data\n"));
        assert!(!hay_windows(
            "vfat EFI System\nbtrfs Linux filesystem\napfs Apple APFS\n"
        ));
        assert_eq!(
            otros_sistemas("menuentry 'CachyOS Linux' {\nmenuentry 'macOS' {\n"),
            ["macOS"]
        );
    }

    #[test]
    fn reconoce_el_gestor_que_arranco() {
        let e = |ruta: &str| {
            format!("BootCurrent: 0001\nBoot0000* A\t\\EFI\\x\nBoot0001* B\tHD(1)/{ruta}\n")
        };
        assert_eq!(
            gestor_de(&e("\\EFI\\LIMINE\\LIMINE_X64.EFI")),
            Some("Limine")
        );
        assert_eq!(
            gestor_de(&e("\\EFI\\systemd\\systemd-bootx64.efi")),
            Some("systemd-boot")
        );
        assert_eq!(gestor_de(&e("\\EFI\\CACHYOS\\GRUBX64.EFI")), None);
        assert_eq!(gestor_de(""), None);
    }

    #[test]
    fn baja_la_resolucion_solo_en_pantallas_densas() {
        let g = "A=1\nGRUB_GFXMODE=auto\n";
        assert_eq!(gfxmode_legible(g, Some(1080)), g);
        assert_eq!(gfxmode_legible(g, None), g);
        let n = gfxmode_legible(g, Some(1800));
        assert_eq!(n, "A=1\nGRUB_GFXMODE=\"1920x1200,1920x1080,auto\"\n");
        assert_eq!(gfxmode_legible(&n, Some(1800)), n);
        let propio = "GRUB_GFXMODE=1280x720\n";
        assert_eq!(gfxmode_legible(propio, Some(1800)), propio);
    }

    #[test]
    fn no_pisa_lo_que_ya_este_definido() {
        let g = "A=1\nGRUB_DISABLE_OS_PROBER=true\n";
        assert_eq!(si_falta(g, "GRUB_DISABLE_OS_PROBER", "false"), g);
        assert_eq!(si_falta("A=1\n", "B", "2"), "A=1\nB=2\n");
    }

    #[test]
    fn cargador_de_la_entrada_actual() {
        let e = "BootCurrent: 0001\nBootOrder: 0001,0000\n\
                 Boot0000* CachyOS\tHD(1,GPT,3afa,0x800,0x200000)/\\EFI\\CACHYOS\\GRUBX64.EFI\n\
                 Boot0001* CachyOS Secure Boot\tHD(1,GPT,3afa,0x800,0x200000)/\\EFI\\cachyos-shim\\shimx64.efi\n";
        assert_eq!(
            cargador_actual(e).as_deref(),
            Some("\\EFI\\cachyos-shim\\shimx64.efi")
        );
        assert_eq!(cargador_actual("BootCurrent: 0002\n"), None);
    }

    #[test]
    fn modulos_de_una_imagen_que_no_es_grub() {
        assert_eq!(modulos_incrustados(b"MZ"), None);
        assert_eq!(modulos_incrustados(&[]), None);
    }

    /// Con una imagen real de GRUB (si este equipo la tiene) salen sus módulos.
    #[test]
    fn modulos_de_un_grub_real() {
        let Ok(d) = fs::read("/boot/EFI/cachyos-shim/grubx64.efi") else {
            return;
        };
        let m = modulos_incrustados(&d).expect("sección mods");
        assert!(m.iter().any(|x| x == "gfxmenu"), "{m:?}");
    }
}
