//! Arranque: la M-A-C en 3D sobre Plymouth (encender, reiniciar y apagar) y el
//! tema del menú de GRUB. Todo es reversible: ver «Arranque y fondo» en el README.

use std::fs;
use std::path::Path;

use crate::context::{Ctx, which};
use crate::frase;
use crate::phases::packages::{escribir_root, instalar_pacman, regenerar_initramfs};
use crate::phases::stability::mb_libres;
use crate::phases::{grub, loaders};

const TEMA: &str = "/usr/share/plymouth/themes/macdots";
const DROPIN: &str = "/etc/mkinitcpio.conf.d/90-macdots-plymouth.conf";
const GRUB_DEFAULT: &str = "/etc/default/grub";
const CMDLINE: &str = "/etc/kernel/cmdline";

/// Mete `plymouth` justo detrás de `systemd` o `udev`, sin tocar mkinitcpio.conf.
const DROPIN_CONTENIDO: &str = r#"# Generado por MAC: animación de arranque. Bórralo y ejecuta `mkinitcpio -P` para quitarla.
if [[ " ${HOOKS[*]} " != *" plymouth "* ]]; then
_mac_h=()
for _mac_x in "${HOOKS[@]}"; do
_mac_h+=("$_mac_x")
[[ $_mac_x == systemd || $_mac_x == udev ]] && _mac_h+=(plymouth)
done
HOOKS=("${_mac_h[@]}")
unset _mac_h _mac_x
fi
"#;

fn tiene_splash(linea: &str) -> bool {
    linea
        .split(|c: char| c.is_whitespace() || c == '"' || c == '\'')
        .any(|p| p == "splash")
}

/// Añade `splash` a `GRUB_CMDLINE_LINUX_DEFAULT`. `None` si no encuentra la
/// línea entrecomillada: en ese caso no se toca nada.
fn grub_con_splash(actual: &str) -> Option<String> {
    let mut hecho = false;
    let lineas: Vec<String> = actual
        .lines()
        .map(|l| {
            let Some(valor) = l.strip_prefix("GRUB_CMDLINE_LINUX_DEFAULT=") else {
                return l.to_string();
            };
            let Some(comilla) = valor.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
                return l.to_string();
            };
            let Some(fin) = valor[1..].rfind(comilla) else {
                return l.to_string();
            };
            hecho = true;
            if tiene_splash(valor) {
                return l.to_string();
            }
            let dentro = &valor[1..=fin];
            let sep = if dentro.is_empty() { "" } else { " " };
            format!(
                "GRUB_CMDLINE_LINUX_DEFAULT={comilla}{dentro}{sep}splash{comilla}{}",
                &valor[fin + 2..]
            )
        })
        .collect();
    hecho.then(|| lineas.join("\n") + "\n")
}

/// Apunta `GRUB_THEME` a nuestro tema sin tocar nada más.
fn grub_con_tema(actual: &str) -> String {
    let linea = "GRUB_THEME=\"/boot/grub/themes/macdots/theme.txt\"";
    let mut puesta = false;
    let mut lineas: Vec<&str> = actual
        .lines()
        .filter_map(|l| {
            if !l.trim_start().starts_with("GRUB_THEME=") {
                return Some(l);
            }
            (!std::mem::replace(&mut puesta, true)).then_some(linea)
        })
        .collect();
    if !puesta {
        lineas.push(linea);
    }
    lineas.join("\n") + "\n"
}

/// La consola de texto ignora cualquier tema.
fn consola_de_texto(grub: &str) -> bool {
    grub.lines().any(|l| {
        let l = l.trim().replace(['"', '\''], "");
        l == "GRUB_TERMINAL_OUTPUT=console" || l == "GRUB_TERMINAL=console"
    })
}

/// Archivos de `origen` que faltan o difieren en `destino`.
fn distintos(origen: &Path, destino: &str) -> Vec<String> {
    fs::read_dir(origen)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            fs::read(e.path()).ok() != fs::read(Path::new(destino).join(e.file_name())).ok()
        })
        .map(|e| e.path().to_string_lossy().into_owned())
        .collect()
}

/// Tema, detección de sistemas y `splash` en un solo cambio y un solo menú nuevo.
fn ajustar_grub(ctx: &mut Ctx, animacion: bool) {
    let actual = fs::read_to_string(GRUB_DEFAULT).unwrap_or_default();
    // Con arranque seguro el tema solo funciona si el GRUB que arranca lleva
    // dentro sus módulos (insmod está prohibido); se comprueba en su imagen.
    let seguro = grub::arranque_seguro() && !grub::tema_con_arranque_seguro();
    if seguro {
        ctx.aviso("arranque seguro activado y tu GRUB no lleva dentro los módulos del tema: lo dejo sin él");
    }
    let (tema, mut cambiado) = if seguro {
        (false, false)
    } else {
        grub::copiar_tema(ctx)
    };
    let mut nuevo = grub::detectar_sistemas(ctx, &actual);
    nuevo = grub::idioma_de_entradas(
        &nuevo,
        crate::language::elegido(&ctx.home),
        crate::language::del_sistema(),
    );
    if tema {
        nuevo = grub::gfxmode_legible(&nuevo, grub::alto_del_panel());
        if consola_de_texto(&actual) {
            ctx.aviso(frase!("GRUB usa la consola de texto: quita GRUB_TERMINAL…=console de {GRUB_DEFAULT} para ver el tema", GRUB_DEFAULT));
        }
        nuevo = grub_con_tema(&nuevo);
        cambiado |= grub::preparar_entradas(ctx);
    }
    if animacion {
        match grub_con_splash(&nuevo) {
            Some(con) => nuevo = con,
            None => ctx.aviso(frase!(
                "no entiendo {GRUB_DEFAULT}: añade «splash» a mano a GRUB_CMDLINE_LINUX_DEFAULT",
                GRUB_DEFAULT
            )),
        }
    }
    let ajustes = (nuevo.trim_end() != actual.trim_end()).then_some(nuevo.as_str());
    if (ajustes.is_some() || cambiado) && !grub::regenerar(ctx, ajustes) {
        return;
    }
    if tema {
        ctx.ok("menú de arranque con el tema MacDots, logos y USBs");
    }
}

/// Sin GRUB solo se puede avisar de que falta `splash`.
fn avisar_splash(ctx: &mut Ctx) {
    let puesto = fs::read_to_string("/proc/cmdline").is_ok_and(|c| tiene_splash(&c))
        || fs::read_to_string(CMDLINE).is_ok_and(|c| tiene_splash(&c));
    if !puesto {
        ctx.aviso(
            "añade «splash» a la línea del kernel en tu gestor de arranque para ver la animación",
        );
    }
}

/// Copia el tema al sistema. Devuelve `true` si algo ha cambiado.
fn copiar_tema(ctx: &mut Ctx) -> bool {
    let distintos = distintos(&ctx.repo.join("extras/plymouth/macdots"), TEMA);
    if distintos.is_empty() {
        return false;
    }
    let mut args = vec!["-Dm", "644", "-t", TEMA];
    args.extend(distintos.iter().map(String::as_str));
    ctx.run("install", &args, true)
}

fn tema_elegido() -> bool {
    fs::read_to_string("/etc/plymouth/plymouthd.conf")
        .is_ok_and(|c| c.lines().any(|l| l.trim() == "Theme=macdots"))
}

/// Instala la animación de Plymouth. Devuelve `true` si quedó puesta.
fn preparar_animacion(ctx: &mut Ctx) -> bool {
    if which("mkinitcpio").is_none() {
        ctx.nota("sin mkinitcpio: no toco el initramfs");
        return false;
    }
    // El initramfs crece unos MB; si /boot se llena a medias no arranca.
    if mb_libres("/boot").is_some_and(|mb| mb < 100) {
        ctx.aviso("/boot tiene menos de 100 MB libres: no toco el arranque");
        return false;
    }
    instalar_pacman(ctx, &["plymouth".to_string()]);
    if !ctx.opts.simular && which("plymouth-set-default-theme").is_none() {
        ctx.fallo("no se instaló plymouth: el arranque queda como estaba");
        return false;
    }

    let tema_nuevo = copiar_tema(ctx);
    let pendiente = tema_nuevo || !Path::new(DROPIN).is_file() || !tema_elegido();
    if pendiente {
        escribir_root(ctx, DROPIN, DROPIN_CONTENIDO);
        if !ctx.run("plymouth-set-default-theme", &["macdots"], true) || !regenerar_initramfs(ctx) {
            // Vuelta atrás: el initramfs se reconstruye sin Plymouth.
            ctx.run("rm", &["-f", DROPIN], true);
            if regenerar_initramfs(ctx) {
                ctx.fallo(
                    "no pude preparar la animación de arranque: deshecho, arranca como antes",
                );
            } else {
                ctx.fallo("animación de arranque: el initramfs quedó sin regenerar, NO reinicies sin ejecutar sudo mkinitcpio -P");
            }
            return false;
        }
    }
    ctx.ok("animación de arranque, reinicio y apagado lista");
    true
}

pub fn fase_arranque(ctx: &mut Ctx) {
    if !ctx.quiere("arranque") || !ctx.do_sistema || !ctx.do_paquetes {
        return;
    }
    ctx.fase("Arranque");
    if ctx.consola.is_some() {
        ctx.nota("consola: el arranque lo pone su cargador, no lo toco");
        return;
    }
    // En un USB, rehacer el initramfs en un equipo puede dejarlo sin arrancar en otro.
    let animacion = if ctx.usb.is_some() {
        ctx.nota("USB: sin animación de arranque, para que siga arrancando en otros equipos");
        false
    } else {
        preparar_animacion(ctx)
    };
    if animacion {
        loaders::uki(ctx);
    }
    if grub::hay_grub() {
        ajustar_grub(ctx, animacion);
        return;
    }
    match grub::gestor_ajeno() {
        Some("Limine") => loaders::limine(ctx),
        Some("rEFInd") => loaders::refind(ctx),
        Some(gestor) => ctx.nota(frase!(
            "arrancas con {gestor}, que no admite temas: su menú se queda como está",
            gestor
        )),
        None if Path::new(loaders::SYSLINUX_CONF).is_file()
            && !Path::new("/sys/firmware/efi").exists() =>
        {
            loaders::syslinux(ctx)
        }
        None => {}
    }
    if animacion {
        avisar_splash(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anade_splash_una_sola_vez_y_respeta_el_resto() {
        let g = "A=1\nGRUB_CMDLINE_LINUX_DEFAULT=\"quiet loglevel=3\" # nota\nB=2\n";
        let n = grub_con_splash(g).unwrap();
        assert_eq!(
            n,
            "A=1\nGRUB_CMDLINE_LINUX_DEFAULT=\"quiet loglevel=3 splash\" # nota\nB=2\n"
        );
        assert_eq!(grub_con_splash(&n).unwrap(), n);
        assert_eq!(
            grub_con_splash("GRUB_CMDLINE_LINUX_DEFAULT=''").unwrap(),
            "GRUB_CMDLINE_LINUX_DEFAULT='splash'\n"
        );
        assert!(grub_con_splash("GRUB_CMDLINE_LINUX=\"x\"\n").is_none());
        assert!(grub_con_splash("GRUB_CMDLINE_LINUX_DEFAULT=quiet\n").is_none());
    }

    #[test]
    fn pone_el_tema_una_vez_y_sustituye_el_anterior() {
        let linea = "GRUB_THEME=\"/boot/grub/themes/macdots/theme.txt\"\n";
        assert_eq!(grub_con_tema("A=1\n"), format!("A=1\n{linea}"));
        let n = grub_con_tema("GRUB_THEME=/x/theme.txt\nB=2\nGRUB_THEME=/y\n#GRUB_THEME=z\n");
        assert_eq!(n, format!("{linea}B=2\n#GRUB_THEME=z\n"));
        assert_eq!(grub_con_tema(&n), n);
        assert!(consola_de_texto("GRUB_TERMINAL_OUTPUT=\"console\""));
        assert!(!consola_de_texto("#GRUB_TERMINAL_OUTPUT=console"));
    }

    #[test]
    fn el_dropin_pone_plymouth_tras_systemd_o_udev() {
        for base in [
            "base systemd autodetect",
            "base udev autodetect",
            "base systemd plymouth",
            // With LUKS2, plymouth has to start before the passphrase is asked.
            "base systemd autodetect sd-encrypt",
            "base udev autodetect encrypt",
        ] {
            let out = std::process::Command::new("bash")
                .arg("-c")
                .arg(format!(
                    "HOOKS=({base})\n{DROPIN_CONTENIDO}\necho \"${{HOOKS[*]}}\""
                ))
                .output()
                .unwrap();
            let got = String::from_utf8_lossy(&out.stdout);
            let esperado = if base.ends_with("plymouth") {
                base.to_string()
            } else {
                base.replace(" autodetect", " plymouth autodetect")
            };
            assert_eq!(got.trim(), esperado);
        }
    }
}
