//! Animación de arranque, reinicio y apagado: la M-A-C en 3D sobre Plymouth.
//! Todo es reversible: borrar el drop-in y `sudo mkinitcpio -P` la quita.

use std::fs;
use std::path::Path;

use crate::ctx::{which, Ctx};
use crate::estabilidad::mb_libres;
use crate::packages::{escribir_root, instalar_pacman};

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

/// Sin `splash` en la línea del kernel, Plymouth no enseña nada.
fn activar_splash(ctx: &mut Ctx) {
    if Path::new("/boot/grub").is_dir() && which("grub-mkconfig").is_some() {
        let actual = fs::read_to_string(GRUB_DEFAULT).unwrap_or_default();
        match grub_con_splash(&actual) {
            Some(nuevo) if nuevo.trim_end() == actual.trim_end() => {}
            Some(nuevo) => {
                let copia = format!("{GRUB_DEFAULT}.antes-de-macdots");
                if !ctx.run("cp", &["-n", GRUB_DEFAULT, &copia], true) {
                    return;
                }
                escribir_root(ctx, GRUB_DEFAULT, &nuevo);
                if !ctx.run("grub-mkconfig", &["-o", "/boot/grub/grub.cfg"], true) {
                    ctx.fallo("no pude regenerar el menú de GRUB: ejecuta sudo grub-mkconfig -o /boot/grub/grub.cfg");
                }
            }
            None => ctx.aviso(&format!(
                "no entiendo {GRUB_DEFAULT}: añade «splash» a mano a GRUB_CMDLINE_LINUX_DEFAULT"
            )),
        }
        return;
    }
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
    let origen = ctx.repo.join("extras/plymouth/macdots");
    let distintos: Vec<String> = fs::read_dir(&origen)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| fs::read(e.path()).ok() != fs::read(Path::new(TEMA).join(e.file_name())).ok())
        .map(|e| e.path().to_string_lossy().into_owned())
        .collect();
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

pub fn fase_arranque(ctx: &mut Ctx) {
    if !ctx.quiere("arranque") || !ctx.do_sistema || !ctx.do_paquetes {
        return;
    }
    ctx.fase("Animación de arranque");
    if which("mkinitcpio").is_none() {
        ctx.nota("sin mkinitcpio: no configuro la animación de arranque (no es un error)");
        return;
    }
    // El initramfs crece unos MB; si /boot se llena a medias no arranca.
    if mb_libres("/boot").is_some_and(|mb| mb < 100) {
        ctx.aviso("/boot tiene menos de 100 MB libres: no toco el arranque");
        return;
    }
    instalar_pacman(ctx, &["plymouth".to_string()]);
    if !ctx.opts.simular && which("plymouth-set-default-theme").is_none() {
        ctx.fallo("no se instaló plymouth: el arranque queda como estaba");
        return;
    }

    let tema_nuevo = copiar_tema(ctx);
    let pendiente = tema_nuevo || !Path::new(DROPIN).is_file() || !tema_elegido();
    if pendiente {
        escribir_root(ctx, DROPIN, DROPIN_CONTENIDO);
        if !ctx.run("plymouth-set-default-theme", &["macdots"], true)
            || !ctx.run("mkinitcpio", &["-P"], true)
        {
            // Vuelta atrás: el initramfs se reconstruye sin Plymouth.
            ctx.run("rm", &["-f", DROPIN], true);
            if ctx.run("mkinitcpio", &["-P"], true) {
                ctx.fallo("no pude preparar la animación de arranque: deshecho, arranca como antes");
            } else {
                ctx.fallo("animación de arranque: el initramfs quedó sin regenerar, NO reinicies sin ejecutar sudo mkinitcpio -P");
            }
            return;
        }
    }
    activar_splash(ctx);
    ctx.ok("animación de arranque, reinicio y apagado lista");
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
    fn el_dropin_pone_plymouth_tras_systemd_o_udev() {
        for base in [
            "base systemd autodetect",
            "base udev autodetect",
            "base systemd plymouth",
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
