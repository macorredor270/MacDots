//! Pantalla de inicio de sesión: tema propio de SDDM en el idioma elegido.

use std::fs;
use std::path::{Path, PathBuf};

use crate::context::Ctx;
use crate::phases::packages::escribir_root;

const TEMA: &str = "/usr/share/sddm/themes/macdots";
// SDDM lee estos en orden alfabético y gana el último.
const CONF: &str = "/etc/sddm.conf.d/zz-macdots.conf";
const CONF_PROPIA: &str = "/etc/sddm.conf";

/// Claves de i18n/ui.jsonl que usa el tema.
const TEXTOS: [(&str, &str); 6] = [
    ("textPassword", "Contraseña"),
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
    let textos = crate::language::textos(repo, "i18n/ui.jsonl", idioma);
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

/// Lo elegido en Ajustes → Pantalla de bloqueo: SDDM se ve igual.
struct PrefBloqueo {
    fondo: Option<PathBuf>,
    fuente: String,
    tamano: u32,
    peso: u32,
}

impl PrefBloqueo {
    fn leer(home: &Path) -> Self {
        let json: serde_json::Value =
            fs::read_to_string(home.join(".config/typetest/settings.json"))
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_default();
        let texto = |k: &str| {
            json.get(k)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let num = |k: &str, d: u64, min: u64, max: u64| {
            json.get(k)
                .and_then(|v| v.as_u64())
                .unwrap_or(d)
                .clamp(min, max) as u32
        };
        // Fondo propio; si no, el del escritorio difuminado que usa el bloqueo.
        let propio =
            Some(PathBuf::from(texto("lockWallpaper"))).filter(|p| p.is_absolute() && p.is_file());
        let difuminado = fs::read_dir(home.join(".cache/typetest-lock"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_file())
            .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
            .map(|e| e.path());
        let fuente: String = texto("lockFont")
            .chars()
            .filter(|c| c.is_alphanumeric() || " ._-".contains(*c))
            .take(60)
            .collect();
        Self {
            fondo: propio.or(difuminado),
            fuente: if fuente.is_empty() {
                "Inter".into()
            } else {
                fuente
            },
            tamano: num("lockClockSize", 160, 72, 240),
            peso: num("lockClockWeight", 300, 100, 900),
        }
    }

    fn conf(&self) -> String {
        format!(
            "fuente=\"{}\"\ntamanoReloj={}\npesoReloj={}\n",
            self.fuente, self.tamano, self.peso
        )
    }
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
    let pref = PrefBloqueo::leer(&ctx.home);
    fs::copy(
        pref.fondo
            .clone()
            .unwrap_or_else(|| ctx.repo.join("samples/sample-01.jpg")),
        destino.join("background.jpg"),
    )?;
    fs::copy(
        ctx.repo.join("assets/mac-logo.png"),
        destino.join("logo.png"),
    )?;
    let idioma = crate::language::elegido(&ctx.home);
    let mut conf = theme_conf(&ctx.repo, idioma);
    conf.push_str(&pref.conf());
    fs::write(destino.join("theme.conf"), conf)?;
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

/// `instalador sddm`: vuelve a copiar el tema con lo elegido en Ajustes.
pub fn cli() -> i32 {
    let opts = crate::context::Options {
        si: true,
        ..Default::default()
    };
    let Ok(mut ctx) = Ctx::new(opts) else {
        return 1;
    };
    fase_login(&mut ctx);
    i32::from(ctx.counts.fallos > 0)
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
        for idioma in crate::language::IDIOMAS {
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
