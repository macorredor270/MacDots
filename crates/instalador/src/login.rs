//! Pantalla de inicio de sesión: tema propio de SDDM en el idioma elegido.

use std::fs;
use std::path::{Path, PathBuf};

use crate::ctx::Ctx;
use crate::packages::escribir_root;

const TEMA: &str = "/usr/share/sddm/themes/macdots";
// SDDM lee estos en orden alfabético y gana el último.
const CONF: &str = "/etc/sddm.conf.d/zz-macdots.conf";
const CONF_PROPIA: &str = "/etc/sddm.conf";

/// Claves de i18n/ui.jsonl que usa el tema.
const TEXTOS: [(&str, &str); 6] = [
    ("textPassword", "Introduce tu contraseña"),
    ("textWrong", "Contraseña incorrecta"),
    ("textCaps", "Bloq Mayús activado"),
    ("textSuspend", "Suspender"),
    ("textReboot", "Reiniciar"),
    ("textPowerOff", "Apagar"),
];

/// Gestor de inicio habilitado («sddm», «gdm»…), por su enlace de systemd.
pub fn gestor_habilitado() -> Option<String> {
    let destino = fs::read_link("/etc/systemd/system/display-manager.service").ok()?;
    Some(destino.file_stem()?.to_string_lossy().into_owned())
}

/// Entrada sin contraseña en tty1: quien la puso no quiere otra pantalla delante.
pub fn entra_sin_login() -> bool {
    fs::read_dir("/etc/systemd/system/getty@tty1.service.d")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "conf"))
        .any(|e| fs::read_to_string(e.path()).is_ok_and(|t| t.contains("--autologin")))
}

fn theme_conf(repo: &Path, idioma: &str) -> String {
    let textos = crate::idioma::textos(repo, "i18n/ui.jsonl", idioma);
    let mut out = format!("[General]\nbackground=background.jpg\nlogo=logo.png\nidioma={idioma}\n");
    for (clave, es) in TEXTOS {
        let propio = textos
            .iter()
            .find(|(k, _)| k == es)
            .map_or(es, |(_, v)| v.as_str());
        out.push_str(&format!(
            "{clave}=\"{}\"\n",
            propio.replace(['"', '\\'], "")
        ));
    }
    out
}

/// El tema tal como irá a /usr/share. Se prepara en tu carpeta, no en /tmp.
fn preparar(ctx: &Ctx) -> std::io::Result<PathBuf> {
    let destino = ctx.home.join(".local/state/dotfiles/sddm-tema");
    let _ = fs::remove_dir_all(&destino);
    fs::create_dir_all(&destino)?;
    let origen = ctx.repo.join("extras/sddm/macdots");
    for nombre in ["Main.qml", "metadata.desktop"] {
        fs::copy(origen.join(nombre), destino.join(nombre))?;
    }
    fs::copy(
        ctx.repo.join("samples/sample-01.jpg"),
        destino.join("background.jpg"),
    )?;
    fs::copy(
        ctx.repo.join("assets/mac-logo.png"),
        destino.join("logo.png"),
    )?;
    let idioma = crate::idioma::elegido(&ctx.home);
    fs::write(destino.join("theme.conf"), theme_conf(&ctx.repo, idioma))?;
    Ok(destino)
}

fn difiere(origen: &Path) -> bool {
    fs::read_dir(origen).map_or(true, |d| {
        d.flatten()
            .any(|e| fs::read(e.path()).ok() != fs::read(Path::new(TEMA).join(e.file_name())).ok())
    })
}

/// `/etc/sddm.conf` manda sobre sddm.conf.d: si fija otro tema, se cambia ahí.
fn con_tema(conf: &str) -> String {
    let lineas: Vec<String> = conf
        .lines()
        .map(|l| match l.trim_start().starts_with("Current=") {
            true => "Current=macdots".to_string(),
            false => l.to_string(),
        })
        .collect();
    lineas.join("\n") + "\n"
}

pub fn fase_login(ctx: &mut Ctx) {
    if !ctx.quiere("login") || !ctx.do_sistema {
        return;
    }
    ctx.fase("Inicio de sesión");
    match gestor_habilitado().as_deref() {
        Some("sddm") => {}
        Some(otro) => {
            let msg =
                format!("usas {otro} para iniciar sesión: la pantalla de MacDots es para SDDM");
            ctx.pendiente(&msg);
            return;
        }
        None if entra_sin_login() => {
            ctx.nota("entras sin pantalla de inicio (autologin en tty1): la dejo así");
            return;
        }
        // En simulación o si no se pudo habilitar antes, se deja el tema listo.
        None => {}
    }
    let origen = match preparar(ctx) {
        Ok(o) => o,
        Err(e) => {
            ctx.fallo(&format!("no pude preparar la pantalla de inicio: {e}"));
            return;
        }
    };
    if difiere(&origen) {
        let origen_s = format!("{}/.", origen.display());
        if !ctx.run("mkdir", &["-p", TEMA], true) || !ctx.run("cp", &["-r", &origen_s, TEMA], true)
        {
            ctx.fallo("no pude instalar la pantalla de inicio de sesión");
            return;
        }
    }
    if ctx.run("mkdir", &["-p", "/etc/sddm.conf.d"], true) {
        escribir_root(ctx, CONF, "[Theme]\nCurrent=macdots\n");
    }
    if let Ok(actual) = fs::read_to_string(CONF_PROPIA) {
        let nueva = con_tema(&actual);
        if nueva.trim_end() != actual.trim_end() {
            ctx.run(
                "cp",
                &["-n", CONF_PROPIA, "/etc/sddm.conf.antes-de-macdots"],
                true,
            );
            escribir_root(ctx, CONF_PROPIA, &nueva);
        }
    }
    ctx.ok("pantalla de inicio de sesión de MacDots instalada");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_tema_sale_traducido_y_pisa_solo_el_tema_anterior() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for idioma in crate::idioma::IDIOMAS {
            let conf = theme_conf(&repo, idioma);
            assert_eq!(conf.lines().count(), 4 + TEXTOS.len(), "{idioma}");
            assert_eq!(conf.contains("\"Apagar\""), idioma == "es", "{idioma}");
        }
        assert_eq!(
            con_tema("[Theme]\nCurrent=breeze\nX=1\n"),
            "[Theme]\nCurrent=macdots\nX=1\n"
        );
    }
}
