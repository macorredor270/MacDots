//! KDE Plasma: se sustituye por Hyprland, con copia de todo antes.
//!
//! Solo se quitan paquetes cuando la copia (tar de casa, tar de sistema,
//! los `.pkg` exactos y la instantánea de snapper) terminó bien; si algo falla
//! no se quita nada. `mac restaurar original --sistema --paquetes` lo deja
//! como estaba (mismos paquetes y versiones, mismos motivos de instalación).

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::conflictos::registro;
use crate::ctx::{command_ok, which, Ctx};
use crate::links::respaldar;
use crate::packages::{escribir_root, leer_lista};

const SESION_HYPRLAND: &str = "/usr/share/wayland-sessions/hyprland.desktop";
const STATE_SDDM: &str = "/var/lib/sddm/state.conf";

/// Nombres que empiezan así son de Plasma o de sus aplicaciones.
const PATRON: &str = "^(plasma|kde|kf6|kwin|kwallet|kscreen|breeze|dolphin|konsole|kate|spectacle|ark|okular|gwenview|discover|powerdevil|bluedevil|kinfocenter|systemsettings|sddm-kcm|kdeplasma|xdg-desktop-portal-kde)";

/// Lo que se queda aunque case con el patrón: lo usa MacDots, o no es de Plasma.
const CONSERVADOS: [&str; 6] = [
    "polkit-kde-agent",
    "sddm",
    "dolphin-emu",
    "kdenlive",
    "kdiskmark",
    "kdsingleapplication",
];

/// ¿Hay Plasma instalado o en uso?
pub fn hay_kde() -> bool {
    command_ok("pacman", &["-Q", "plasma-workspace"])
        || std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.to_uppercase().contains("KDE"))
}

/// ¿Esta sesión es la de Plasma? (No se mata lo que está en marcha.)
fn en_plasma() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.to_uppercase().contains("KDE"))
}

/// Pura: de la salida de pacman (un paquete por línea: grupos y búsqueda)
/// deja los de KDE que se pueden quitar, sin repetidos y ordenados.
pub fn paquetes_kde_de(salida: &str, propios: &[String]) -> Vec<String> {
    let mut v: Vec<String> = salida
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.contains(char::is_whitespace))
        .filter(|l| !CONSERVADOS.contains(l))
        .filter(|l| !l.starts_with("qt6"))
        .filter(|l| !propios.iter().any(|p| p == l))
        .map(String::from)
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Pura: paquetes que pacman dice que no se pueden quitar porque otro los necesita
/// («removing X breaks dependency 'X' required by Y»).
pub fn rompen_dependencias(error: &str) -> Vec<String> {
    error
        .lines()
        .filter(|l| l.contains("breaks dependency"))
        .filter_map(|l| {
            let resto = l.split("removing ").nth(1)?;
            resto.split_whitespace().next().map(String::from)
        })
        .collect()
}

fn pacman(args: &[&str]) -> Option<(bool, String, String)> {
    let o = Command::new("pacman").args(args).output().ok()?;
    Some((
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    ))
}

/// Paquetes de KDE instalados que se pueden quitar sin romper nada que se quede.
/// Solo consulta (`pacman -Q…` y `-Rn --print`), no cambia nada.
pub fn paquetes_kde(repo: &Path) -> Vec<String> {
    if !command_ok("pacman", &["-Q", "plasma-workspace"]) {
        return Vec::new();
    }
    let mut salida = String::new();
    for args in [
        vec!["-Qgq", "plasma", "kde-applications"],
        vec!["-Qqs", PATRON],
    ] {
        if let Some((_, o, _)) = pacman(&args) {
            salida.push_str(&o);
        }
    }
    let propios = leer_lista(&repo.join("packages/pacman.txt"));
    let mut lista = paquetes_kde_de(&salida, &propios);
    // Lo que necesita otro paquete que se queda no se toca: se repite hasta que
    // pacman acepta la lista entera.
    for _ in 0..50 {
        if lista.is_empty() {
            break;
        }
        let mut args = vec!["-Rn", "--print", "--print-format", "%n"];
        args.extend(lista.iter().map(String::as_str));
        match pacman(&args) {
            Some((true, _, _)) => return lista,
            Some((false, _, err)) => {
                let fuera = rompen_dependencias(&err);
                let antes = lista.len();
                lista.retain(|p| !fuera.contains(p));
                if lista.len() == antes {
                    return Vec::new();
                }
            }
            None => return Vec::new(),
        }
    }
    Vec::new()
}

/// Pura: ¿este inicio automático es de Plasma?
fn autostart_kde(nombre: &str, contenido: &str) -> bool {
    let n = nombre.to_ascii_lowercase();
    let prefijos = [
        "org.kde.",
        "plasma",
        "kde",
        "kwalletd",
        "baloo",
        "klipper",
        "xembedsniproxy",
        "pam_kwallet",
        "kaccess",
    ];
    prefijos.iter().any(|p| n.starts_with(p))
        || contenido
            .lines()
            .filter_map(|l| l.strip_prefix("Exec="))
            .any(|e| {
                [
                    "plasma",
                    "kwalletd",
                    "klipper",
                    "kded",
                    "baloo",
                    "kdeconnect",
                ]
                .iter()
                .any(|k| e.contains(k))
            })
}

/// Pura: de `systemctl --user list-unit-files --state=enabled`, los de Plasma.
fn servicios_plasma(salida: &str) -> Vec<String> {
    salida
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|u| u.ends_with(".service") || u.ends_with(".socket") || u.ends_with(".timer"))
        .filter(|u| {
            [
                "plasma-",
                "kded",
                "kactivitymanagerd",
                "baloo",
                "kdeconnect",
            ]
            .iter()
            .any(|p| u.starts_with(p))
        })
        .map(String::from)
        .collect()
}

/// Pura: pone `clave=valor` en `[seccion]` (la crea si falta) y deja lo demás igual.
fn fijar_clave(texto: &str, seccion: &str, clave: &str, valor: &str) -> String {
    let cab = format!("[{seccion}]");
    let linea = format!("{clave}={valor}");
    let mut out: Vec<String> = Vec::new();
    let (mut dentro, mut hecho, mut vista) = (false, false, false);
    for l in texto.lines() {
        let t = l.trim();
        if t.starts_with('[') && t.ends_with(']') {
            if dentro && !hecho {
                out.push(linea.clone());
                hecho = true;
            }
            dentro = t == cab;
            vista |= dentro;
            out.push(l.to_string());
            continue;
        }
        let es_clave = t.split_once('=').is_some_and(|(k, _)| k.trim() == clave);
        if dentro && !hecho && es_clave {
            out.push(linea.clone());
            hecho = true;
        } else {
            out.push(l.to_string());
        }
    }
    if dentro && !hecho {
        out.push(linea);
    } else if !vista {
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push(cab);
        out.push(linea);
    }
    out.join("\n") + "\n"
}

/// Pura: `state.conf` de SDDM con Hyprland como última sesión.
pub fn con_sesion_hyprland(actual: &str) -> String {
    fijar_clave(actual, "Last", "Session", SESION_HYPRLAND)
}

/// Pura: si el autologin de SDDM entra en Plasma, que entre en Hyprland.
/// Devuelve `None` si no hay nada que cambiar.
pub fn autologin_a_hyprland(actual: &str) -> Option<String> {
    let mut dentro = false;
    let mut cambio = false;
    let mut out: Vec<String> = Vec::new();
    for l in actual.lines() {
        let t = l.trim();
        if t.starts_with('[') && t.ends_with(']') {
            dentro = t == "[Autologin]";
        } else if dentro {
            if let Some((k, v)) = t.split_once('=') {
                if k.trim() == "Session" && v.trim().to_ascii_lowercase().starts_with("plasma") {
                    out.push("Session=hyprland".to_string());
                    cambio = true;
                    continue;
                }
            }
        }
        out.push(l.to_string());
    }
    cambio.then(|| out.join("\n") + "\n")
}

fn sesion_por_defecto(ctx: &mut Ctx) {
    if which("sddm").is_none() && !Path::new("/var/lib/sddm").is_dir() {
        return;
    }
    let actual = fs::read_to_string(STATE_SDDM).unwrap_or_default();
    let nuevo = con_sesion_hyprland(&actual);
    if nuevo != actual {
        ctx.run("mkdir", &["-p", "/var/lib/sddm"], true);
        escribir_root(ctx, STATE_SDDM, &nuevo);
        ctx.ok("Hyprland queda como sesión por defecto en SDDM");
    }
    let mut archivos = vec!["/etc/sddm.conf".to_string()];
    for e in fs::read_dir("/etc/sddm.conf.d")
        .into_iter()
        .flatten()
        .flatten()
    {
        archivos.push(e.path().to_string_lossy().into_owned());
    }
    for a in archivos {
        if let Some(nuevo) = fs::read_to_string(&a)
            .ok()
            .and_then(|t| autologin_a_hyprland(&t))
        {
            escribir_root(ctx, &a, &nuevo);
            ctx.ok(&format!("autologin de {a}: de Plasma a Hyprland"));
        }
    }
}

fn instantanea(ctx: &mut Ctx) -> bool {
    if which("snapper").is_none() || !Path::new("/etc/snapper/configs/root").exists() {
        ctx.nota("sin snapper: no hay instantánea previa (la copia en tu carpeta sí está)");
        return true;
    }
    ctx.run(
        "snapper",
        &[
            "-c",
            "root",
            "create",
            "-t",
            "pre",
            "-d",
            "macdots: sustituir KDE",
        ],
        true,
    )
}

fn quitar(ctx: &mut Ctx, lista: &[String]) {
    let mut a = vec!["-Rn", "--noconfirm"];
    a.extend(lista.iter().map(String::as_str));
    if ctx.run("pacman", &a, true) {
        ctx.ok(&format!("{} paquetes de KDE quitados", lista.len()));
        return;
    }
    // Alguno lo necesita otro: se quitan de uno en uno los que se puedan.
    let mut quitados = 0;
    for p in lista {
        if ctx.run("pacman", &["-Rn", "--noconfirm", p], true) {
            quitados += 1;
        }
    }
    ctx.aviso(&format!(
        "quité {quitados} de {} paquetes de KDE (el resto lo necesita otro paquete)",
        lista.len()
    ));
}

pub fn fase_kde(ctx: &mut Ctx) {
    if !ctx.quiere("kde") || !hay_kde() {
        return;
    }
    ctx.fase("Sustituir KDE Plasma");
    // Sin copia completa no se toca nada de KDE: ni sesión, ni servicios, ni paquetes.
    if !ctx.opts.simular && !ctx.kde_copia_ok {
        ctx.aviso("la copia de seguridad no se completó: dejo KDE tal cual (nada se ha tocado)");
        return;
    }
    ctx.ok("detectado KDE Plasma: se sustituye por Hyprland (todo queda en la copia)");
    let mut hecho: Vec<String> = Vec::new();
    let dentro = en_plasma();

    // 1. Inicio automático de Plasma.
    let autostart = ctx.home.join(".config/autostart");
    let mut apartados = 0;
    for e in fs::read_dir(&autostart).into_iter().flatten().flatten() {
        let p = e.path();
        let nombre = e.file_name().to_string_lossy().into_owned();
        if nombre.ends_with(".desktop")
            && autostart_kde(&nombre, &fs::read_to_string(&p).unwrap_or_default())
            && respaldar(ctx, &p)
        {
            apartados += 1;
            hecho.push(format!("apartado {}", p.display()));
        }
    }
    if apartados > 0 {
        ctx.ok(&format!("{apartados} inicios automáticos de KDE apartados"));
    }

    // 2. Servicios de usuario de Plasma.
    if ctx.systemd_activo() {
        let activos = Command::new("systemctl")
            .args([
                "--user",
                "list-unit-files",
                "--state=enabled",
                "--no-legend",
                "--no-pager",
            ])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        for u in servicios_plasma(&activos) {
            // Dentro de Plasma no se para lo que está en marcha: se cierra la sesión luego.
            let args: Vec<&str> = if dentro {
                vec!["--user", "disable", &u]
            } else {
                vec!["--user", "disable", "--now", &u]
            };
            if ctx.opts.simular {
                ctx.run("systemctl", &args, false);
                continue;
            }
            let _ = ctx.run("systemctl", &args, false);
            if command_ok("systemctl", &["--user", "is-enabled", "--quiet", &u]) {
                let _ = ctx.run("systemctl", &["--user", "mask", &u], false);
                hecho.push(format!("tapado {u}"));
            } else {
                hecho.push(format!("desactivado {u}"));
            }
        }
    }

    // 3. Sesión por defecto.
    if ctx.do_sistema {
        sesion_por_defecto(ctx);
    } else {
        ctx.nota("sin sudo: no cambio la sesión por defecto de SDDM");
    }

    // 4. Paquetes.
    paquetes(ctx);

    if !hecho.is_empty() && !ctx.opts.simular {
        let r = registro(&ctx.home);
        let anterior = fs::read_to_string(&r).unwrap_or_default();
        let _ = fs::write(
            &r,
            format!("{anterior}# {} kde\n{}\n", ctx.stamp, hecho.join("\n")),
        );
    }
    // 5. La sesión de Plasma sigue abierta hasta cerrarla.
    if dentro {
        ctx.pendiente("cierra la sesión de Plasma y entra en Hyprland desde SDDM");
    }
}

fn paquetes(ctx: &mut Ctx) {
    if ctx.opts.mantener_kde {
        ctx.nota("--mantener-kde: dejo los paquetes de KDE instalados");
        return;
    }
    let lista = if ctx.kde_paquetes.is_empty() {
        paquetes_kde(&ctx.repo)
    } else {
        ctx.kde_paquetes.clone()
    };
    if lista.is_empty() {
        ctx.ok("no hay paquetes de KDE que quitar");
        return;
    }
    println!(
        "  paquetes de KDE a quitar ({}): {}",
        lista.len(),
        lista.join(" ")
    );
    ctx.log_line(&format!("kde: quitar {}", lista.join(" ")));
    if !ctx.do_sistema {
        ctx.aviso("sin sudo: no quito los paquetes de KDE");
        return;
    }
    if !ctx.opts.simular && !ctx.kde_copia_ok {
        ctx.aviso("la copia de seguridad no se completó: no quito KDE (nada se ha tocado)");
        return;
    }
    // Sin Hyprland instalado no se deja el equipo sin escritorio.
    if !command_ok("pacman", &["-Q", "hyprland"])
        && (!ctx.do_paquetes
            || !ctx.run(
                "pacman",
                &["-S", "--needed", "--noconfirm", "hyprland", "sddm"],
                true,
            ))
    {
        ctx.aviso("Hyprland no está instalado: no quito KDE para no dejarte sin escritorio");
        return;
    }
    if !instantanea(ctx) {
        ctx.aviso("no pude crear la instantánea previa: no quito KDE (nada se ha tocado)");
        return;
    }
    quitar(ctx, &lista);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtra_paquetes_de_kde() {
        let salida = "plasma-desktop\nkwin\nbreeze\nsddm\npolkit-kde-agent\nqt6-base\n\
                      plasma-desktop\ndolphin\nkdenlive\nkitty\nhyprland-qt-support\n\
                      error: no se encontró el grupo\n";
        let propios = vec!["kitty".to_string(), "dolphin".to_string()];
        assert_eq!(
            paquetes_kde_de(salida, &propios),
            vec!["breeze", "hyprland-qt-support", "kwin", "plasma-desktop"]
        );
    }

    #[test]
    fn lee_dependencias_rotas() {
        let err = "error: failed to prepare transaction (could not satisfy dependencies)\n\
                   :: removing kcoreaddons breaks dependency 'kcoreaddons' required by foo\n\
                   :: kio: removing kio breaks dependency 'kio'\n";
        assert_eq!(rompen_dependencias(err), vec!["kcoreaddons", "kio"]);
    }

    #[test]
    fn state_conf_pone_hyprland() {
        assert_eq!(
            con_sesion_hyprland(""),
            format!("[Last]\nSession={SESION_HYPRLAND}\n")
        );
        let antes =
            "[Last]\nUser=m1ke\nSession=/usr/share/wayland-sessions/plasma.desktop\n\n[X]\nA=1\n";
        let despues = con_sesion_hyprland(antes);
        assert!(despues.contains(&format!("Session={SESION_HYPRLAND}")));
        assert!(!despues.contains("plasma.desktop"));
        assert!(despues.contains("User=m1ke") && despues.contains("[X]\nA=1"));
        // Sin la clave, se añade dentro de [Last].
        let sin = con_sesion_hyprland("[Last]\nUser=a\n[X]\nB=2\n");
        assert_eq!(
            sin,
            format!("[Last]\nUser=a\nSession={SESION_HYPRLAND}\n[X]\nB=2\n")
        );
        // Repetir no cambia nada.
        assert_eq!(con_sesion_hyprland(&despues), despues);
    }

    #[test]
    fn autologin_de_plasma_a_hyprland() {
        let t = "[Autologin]\nUser=m1ke\nSession=plasma\n[Theme]\nCurrent=breeze\n";
        assert_eq!(
            autologin_a_hyprland(t).as_deref(),
            Some("[Autologin]\nUser=m1ke\nSession=hyprland\n[Theme]\nCurrent=breeze\n")
        );
        assert_eq!(
            autologin_a_hyprland("[Autologin]\nSession=hyprland\n"),
            None
        );
        assert_eq!(autologin_a_hyprland("[Theme]\nSession=plasma\n"), None);
    }

    #[test]
    fn reconoce_autostart_y_servicios() {
        assert!(autostart_kde("org.kde.discover.notifier.desktop", ""));
        assert!(autostart_kde(
            "x.desktop",
            "[Desktop Entry]\nExec=/usr/bin/klipper\n"
        ));
        assert!(!autostart_kde("discord.desktop", "Exec=discord\n"));
        let s = "plasma-plasmashell.service enabled enabled\nkded6.service enabled enabled\n\
                 pipewire.service enabled enabled\n";
        assert_eq!(
            servicios_plasma(s),
            vec!["plasma-plasmashell.service", "kded6.service"]
        );
    }
}
