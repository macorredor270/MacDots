//! `mac restaurar`: vuelve a dejar el escritorio como estaba antes de MacDots
//! (Omarchy, otra configuración o tus dotfiles) usando la copia del instalador.
//!
//! Nunca borra: lo que hay ahora se aparta en `~/.dotfiles-before-restore-FECHA/`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use macdots_proto::system;

use crate::util;

/// Lo que MacDots gestiona en `~/.config` (igual que en el instalador).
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

/// ¿Lo cambia MacDots? Lo demás (navegador, editor…) se deja como está ahora.
fn de_macdots(r: &str, instaladas: &BTreeSet<String>) -> bool {
    instaladas.contains(r)
        || r.strip_prefix(".config/")
            .is_some_and(|n| PROPIAS.contains(&n))
        || r.starts_with(".claude/")
        || r.starts_with(".local/bin/")
        || matches!(
            r,
            ".zshrc" | ".bashrc" | ".local/state/fondos" | ".local/share/fonts"
        )
}

struct Copia {
    fecha: String,
    tar: PathBuf,
    sistema: Option<PathBuf>,
}

fn copias(home: &Path) -> Vec<Copia> {
    let mut v: Vec<Copia> = fs::read_dir(home)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            let fecha = n
                .strip_prefix(".dotfiles-backup-")?
                .strip_suffix(".tar.gz")?
                .to_string();
            let sis = home.join(format!(".dotfiles-sistema-{fecha}.tar.gz"));
            Some(Copia {
                fecha,
                tar: e.path(),
                sistema: sis.exists().then_some(sis),
            })
        })
        .collect();
    v.sort_by(|a, b| a.fecha.cmp(&b.fecha));
    v
}

fn humano(bytes: u64) -> String {
    const MB: u64 = 1024 * 1024;
    if bytes >= 1024 * MB {
        format!("{:.1} GB", bytes as f64 / (1024 * MB) as f64)
    } else {
        format!("{} MB", bytes.div_ceil(MB))
    }
}

fn legible(fecha: &str) -> String {
    // 20261215-101530 → 2026-12-15 10:15
    let b = fecha.as_bytes();
    if b.len() >= 13 && b[8] == b'-' {
        format!(
            "{}-{}-{} {}:{}",
            &fecha[0..4],
            &fecha[4..6],
            &fecha[6..8],
            &fecha[9..11],
            &fecha[11..13]
        )
    } else {
        fecha.to_string()
    }
}

/// Unidad que se aparta entera: `.config/X`, `.claude/X`, `.local/{bin,share,state}/X`
/// o el propio dotfile de la carpeta personal. `None` si no se debe tocar.
fn raiz(rel: &str) -> Option<String> {
    let rel = rel.trim_start_matches("./").trim_end_matches('/');
    let partes: Vec<&str> = rel.split('/').filter(|p| !p.is_empty()).collect();
    match partes.as_slice() {
        [] => None,
        [".local", "state", "dotfiles", ..] => None,
        [".config" | ".claude", x, ..] => Some(format!("{}/{x}", partes[0])),
        [".local", sub @ ("bin" | "share" | "state"), x, ..] => Some(format!(".local/{sub}/{x}")),
        [uno] if uno.starts_with('.') && !matches!(*uno, ".config" | ".claude" | ".local") => {
            Some((*uno).to_string())
        }
        [uno, ..] if matches!(*uno, ".themes" | ".icons" | ".fonts") => Some((*uno).to_string()),
        _ => None,
    }
}

fn leer_tar(tar: &Path, miembro: &str) -> String {
    Command::new("tar")
        .arg("-xzOf")
        .arg(tar)
        .arg(miembro)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn miembros(tar: &Path) -> Result<Vec<String>, String> {
    let o = Command::new("tar")
        .arg("-tzf")
        .arg(tar)
        .output()
        .map_err(|e| format!("no pude leer {}: {e}", tar.display()))?;
    if !o.status.success() {
        return Err(format!("la copia {} está dañada", tar.display()));
    }
    Ok(String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(String::from)
        .collect())
}

fn listar(home: &Path, lista: &[Copia]) {
    if lista.is_empty() {
        println!(
            "No hay copias de seguridad del instalador en {}.",
            home.display()
        );
        return;
    }
    println!("Copias de seguridad:\n");
    for (i, c) in lista.iter().enumerate() {
        let peso = fs::metadata(&c.tar).map(|m| m.len()).unwrap_or(0);
        let info = leer_tar(
            &c.tar,
            &format!(".local/state/dotfiles/copia-{}/info.txt", c.fecha),
        );
        let distro = info
            .lines()
            .find_map(|l| l.strip_prefix("distro="))
            .unwrap_or("");
        let omarchy = info.contains("omarchy=true");
        println!(
            "  {}  {}  {:>7}  {}{}{}",
            c.fecha,
            legible(&c.fecha),
            humano(peso),
            if i == 0 { "antes de MacDots" } else { "" },
            if c.sistema.is_some() {
                " · con sistema"
            } else {
                ""
            },
            match (omarchy, distro.is_empty()) {
                (true, _) => " · Omarchy".to_string(),
                (false, false) => format!(" · {distro}"),
                _ => String::new(),
            }
        );
    }
    println!(
        "\nPara volver a como estabas antes de MacDots:\n  mac restaurar original\n\
         Con el sistema y los paquetes, el equipo entero como antes:\n  mac restaurar original --completo"
    );
}

fn confirmar(texto: &str) -> bool {
    print!("{texto} Escribe «si» para seguir: ");
    let _ = io::stdout().flush();
    let mut r = String::new();
    io::stdin().read_line(&mut r).is_ok() && r.trim().eq_ignore_ascii_case("si")
}

fn apartar(origen: &Path, guardado: &Path, rel: &str) -> Result<(), String> {
    let dst = guardado.join(rel);
    if let Some(d) = dst.parent() {
        fs::create_dir_all(d).map_err(|e| format!("no pude crear {}: {e}", d.display()))?;
    }
    fs::rename(origen, &dst).map_err(|e| format!("no pude apartar {}: {e}", origen.display()))
}

fn sudo(args: &[&str]) -> bool {
    let mut c = Command::new("sudo");
    if std::env::var_os("SUDO_ASKPASS").is_some() {
        c.arg("-A");
    }
    c.args(args).status().map(|s| s.success()).unwrap_or(false)
}

/// Vuelve a activar los servicios de usuario que el instalador paró o tapó.
fn servicios_usuario(home: &Path, copia: &Copia) {
    let ficha = format!(".local/state/dotfiles/copia-{}", copia.fecha);
    let antes = leer_tar(&copia.tar, &format!("{ficha}/servicios-usuario.txt"));
    let activos: Vec<&str> = antes
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|u| u.ends_with(".service") || u.ends_with(".socket") || u.ends_with(".timer"))
        .collect();
    let registro =
        fs::read_to_string(home.join(".local/state/dotfiles/conflicts")).unwrap_or_default();
    let tocados: BTreeSet<&str> = registro
        .lines()
        .filter_map(|l| {
            l.strip_prefix("tapado ")
                .or_else(|| l.strip_prefix("desactivado "))
        })
        .collect();
    if tocados.is_empty() {
        return;
    }
    let ctl = |args: &[&str]| {
        Command::new("systemctl")
            .arg("--user")
            .args(args)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    let _ = ctl(&["daemon-reload"]);
    let mut vueltos = Vec::new();
    for u in &tocados {
        let _ = ctl(&["unmask", u]);
        if activos.contains(u) && ctl(&["enable", u]) {
            vueltos.push(*u);
        }
    }
    if !vueltos.is_empty() {
        println!(
            "✓ servicios de antes activados otra vez: {}",
            vueltos.join(", ")
        );
    }
}

/// Pura: de `pacman -Q` (`nombre version`), nombre → versión.
fn parsear_versiones(txt: &str) -> BTreeMap<String, String> {
    txt.lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(n, v)| (n.to_string(), v.trim().to_string()))
        .collect()
}

/// Pura: un nombre por línea (`paquetes.txt`, `dependencias.txt`).
fn parsear_lista(txt: &str) -> BTreeSet<String> {
    txt.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// Pura: el `.pkg` de `nombre-version-arch.pkg.tar.*` entre estos archivos (sin `.sig`).
fn pkg_exacto(archivos: &[String], nombre: &str, version: &str) -> Option<String> {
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

fn archivos_de(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

/// Deja los paquetes como en la copia: mismas versiones (si el `.pkg` se guardó
/// o sigue en la caché) y mismo motivo de instalación. Enseña la lista antes de tocar nada.
fn restaurar_paquetes(home: &Path, copia: &Copia, si: bool) -> Result<(), String> {
    let ficha = format!(".local/state/dotfiles/copia-{}", copia.fecha);
    let antes = parsear_lista(&leer_tar(&copia.tar, &format!("{ficha}/paquetes.txt")));
    if antes.is_empty() {
        println!("! esta copia no tiene lista de paquetes: no los toco");
        return Ok(());
    }
    let versiones = parsear_versiones(&leer_tar(
        &copia.tar,
        &format!("{ficha}/paquetes-versiones.txt"),
    ));
    let deps = parsear_lista(&leer_tar(&copia.tar, &format!("{ficha}/dependencias.txt")));
    let ahora: BTreeSet<String> =
        parsear_lista(&util::output_trim("pacman", &["-Qqe"]).unwrap_or_default());
    let instalados = parsear_versiones(&util::output_trim("pacman", &["-Q"]).unwrap_or_default());
    let sobran: Vec<&str> = ahora.difference(&antes).map(String::as_str).collect();
    let mut faltan: Vec<&str> = antes.difference(&ahora).map(String::as_str).collect();
    // Con versiones guardadas faltan también las dependencias que ya no están.
    for n in versiones.keys() {
        if !instalados.contains_key(n) && !faltan.contains(&n.as_str()) {
            faltan.push(n);
        }
    }
    faltan.retain(|n| !instalados.contains_key(*n));
    let distintas: Vec<&str> = versiones
        .iter()
        .filter(|(n, v)| instalados.get(*n).is_some_and(|a| a != *v))
        .map(|(n, _)| n.as_str())
        .collect();
    if !sobran.is_empty() || !faltan.is_empty() {
        println!(
            "\nPaquetes instalados después de la copia ({}):\n  {}",
            sobran.len(),
            sobran.join(" ")
        );
        println!(
            "Paquetes que estaban y faltan ({}):\n  {}",
            faltan.len(),
            faltan.join(" ")
        );
        if !si && !confirmar("Se quitarán los primeros y se instalarán los segundos.") {
            println!("Paquetes sin tocar.");
            return Ok(());
        }
    }
    if !faltan.is_empty() {
        let propia = home.join(format!(".dotfiles-backup-{}-paquetes", copia.fecha));
        let en_propia = archivos_de(&propia);
        let en_cache = archivos_de(Path::new("/var/cache/pacman/pkg"));
        let mut ficheros: Vec<String> = Vec::new();
        let mut de_repo: Vec<&str> = Vec::new();
        for n in &faltan {
            let exacto = versiones.get(*n).and_then(|v| {
                pkg_exacto(&en_propia, n, v)
                    .map(|f| propia.join(f))
                    .or_else(|| {
                        pkg_exacto(&en_cache, n, v)
                            .map(|f| Path::new("/var/cache/pacman/pkg").join(f))
                    })
            });
            match exacto {
                Some(f) => ficheros.push(f.to_string_lossy().into_owned()),
                None => de_repo.push(n),
            }
        }
        if !ficheros.is_empty() {
            let mut a = vec!["pacman", "-U", "--needed", "--noconfirm"];
            a.extend(ficheros.iter().map(String::as_str));
            if sudo(&a) {
                println!(
                    "✓ {} paquetes reinstalados en su versión exacta",
                    ficheros.len()
                );
            } else {
                println!("! pacman -U falló: pruebo con las versiones del repositorio");
                for f in &ficheros {
                    let nombre = Path::new(f)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    if let Some(n) = faltan.iter().find(|n| nombre.starts_with(&format!("{n}-"))) {
                        de_repo.push(n);
                    }
                }
            }
        }
        if !de_repo.is_empty() {
            let mut a = vec!["pacman", "-S", "--needed", "--noconfirm"];
            a.extend(&de_repo);
            if sudo(&a) {
                println!(
                    "! sin el .pkg exacto: instalados con la versión del repositorio: {}",
                    de_repo.join(" ")
                );
            } else {
                println!(
                    "! no pude reinstalar todos (alguno puede ser del AUR: instálalo con paru)"
                );
            }
        }
    }
    if !distintas.is_empty() {
        println!(
            "! {} paquetes siguen con otra versión que en la copia (no se baja de versión el resto del sistema): {}",
            distintas.len(),
            distintas
                .iter()
                .take(20)
                .copied()
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
    // Motivo de instalación como estaba (antes de quitar nada, para que -s no se lleve lo que era explícito).
    if !deps.is_empty() || !antes.is_empty() {
        let ya = parsear_versiones(&util::output_trim("pacman", &["-Q"]).unwrap_or_default());
        let como_dep: Vec<&str> = deps
            .iter()
            .filter(|n| ya.contains_key(*n))
            .map(String::as_str)
            .collect();
        let como_exp: Vec<&str> = antes
            .iter()
            .filter(|n| ya.contains_key(*n))
            .map(String::as_str)
            .collect();
        for (marca, lista) in [("--asdeps", como_dep), ("--asexplicit", como_exp)] {
            if lista.is_empty() {
                continue;
            }
            let mut a = vec!["pacman", "-D", marca];
            a.extend(lista);
            if !sudo(&a) {
                println!("! no pude restaurar el motivo de instalación ({marca})");
            }
        }
        println!("✓ motivo de instalación (explícito/dependencia) como en la copia");
    }
    if !sobran.is_empty() {
        let mut a = vec!["pacman", "-Rns", "--noconfirm"];
        a.extend(&sobran);
        if !sudo(&a) {
            // Uno que otro depende de él: se quitan de uno en uno los que se puedan.
            for p in &sobran {
                let _ = sudo(&["pacman", "-Rns", "--noconfirm", p]);
            }
        }
    }
    println!("✓ paquetes como en la copia (lo que no se pudo quitar lo necesita otro paquete)");
    Ok(())
}

/// ¿La copia incluye KDE Plasma?
fn copia_con_kde(copia: &Copia) -> bool {
    let ficha = format!(".local/state/dotfiles/copia-{}", copia.fecha);
    leer_tar(&copia.tar, &format!("{ficha}/paquetes-versiones.txt"))
        .lines()
        .any(|l| l.starts_with("plasma-workspace "))
}

/// Datos de KDE de la carpeta personal (se restauran aunque existan si la copia tiene KDE).
fn es_kde(r: &str) -> bool {
    const SHARE: [&str; 14] = [
        "kwalletd",
        "plasma",
        "plasmashell",
        "kactivitymanagerd",
        "konsole",
        "dolphin",
        "kxmlgui5",
        "knewstuff3",
        "color-schemes",
        "aurorae",
        "kscreen",
        "plasma-systemmonitor",
        "user-places.xbel",
        "recently-used.xbel",
    ];
    if let Some(n) = r.strip_prefix(".local/share/") {
        return SHARE.contains(&n);
    }
    if let Some(n) = r.strip_prefix(".local/state/") {
        return n.ends_with("staterc");
    }
    r.strip_prefix(".config/").is_some_and(|n| {
        n.starts_with('k')
            || n.starts_with("plasma")
            || n.starts_with("breeze")
            || n.starts_with("baloo")
            || n.starts_with("Trolltech")
            || n.starts_with("gtk")
            || n.starts_with("menus")
            || n.starts_with("session")
            || n.starts_with("autostart")
    })
}

/// Lo que MacDots puso en el sistema después de la copia.
fn archivos_nuevos(lista: &str) -> Vec<&str> {
    let apuntados: Vec<&str> = lista.lines().map(system::current).collect();
    // Las copias de 1.x no los apuntaban todos: si aún no había MacDots, lo que lleva su nombre es nuevo.
    let sin_macdots = apuntados.contains(&"etc/sddm.conf.d/zz-macdots.conf");
    system::OWN
        .into_iter()
        .filter(|f| apuntados.contains(f) || (sin_macdots && f.contains("macdots")))
        .collect()
}

/// Los servicios que encendió MacDots y antes no estaban. Sin pararlos: podría ser tu red.
fn servicios_sistema(antes: &str) {
    let nombres = |t: &str| -> BTreeSet<String> {
        t.lines()
            .filter_map(|l| l.split_whitespace().next())
            .map(String::from)
            .collect()
    };
    let antes = nombres(antes);
    if antes.is_empty() {
        return;
    }
    let ahora = nombres(
        &util::output_trim(
            "systemctl",
            &[
                "list-unit-files",
                "--state=enabled",
                "--no-legend",
                "--no-pager",
            ],
        )
        .unwrap_or_default(),
    );
    let sobran: Vec<&str> = system::UNITS
        .into_iter()
        .filter(|u| ahora.contains(*u) && !antes.contains(*u))
        .collect();
    if sobran.is_empty() {
        return;
    }
    let mut a = vec!["systemctl", "disable"];
    a.extend(&sobran);
    if sudo(&a) {
        println!("✓ servicios que no tenías, apagados: {}", sobran.join(" "));
    } else {
        println!("! no pude apagar estos servicios: {}", sobran.join(" "));
    }
}

/// Configuración de un gestor de arranque en un sitio que la copia no conocía: el instalador
/// dejó la de antes a su lado.
fn cargadores_a_su_sitio(en_copia: &BTreeSet<String>) {
    let lista = Command::new("sudo")
        .args([
            "find",
            "/boot",
            "/efi",
            "/etc/mkinitcpio.d",
            "-xdev",
            "-name",
            "*.macdots-backup",
        ])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    for guardado in lista.lines() {
        let Some(suyo) = guardado.strip_suffix(".macdots-backup") else {
            continue;
        };
        if !en_copia.contains(suyo.trim_start_matches('/')) && !sudo(&["cp", "--", guardado, suyo])
        {
            println!("! no pude devolver {suyo}");
            continue;
        }
        let _ = sudo(&["rm", "-f", "--", guardado]);
        println!("✓ {suyo} como estaba");
    }
}

/// Las entradas de arranque de kernels que ya no están: volverían a un menú que no arranca.
fn entradas_muertas(miembros: &[String]) -> Vec<String> {
    miembros
        .iter()
        .filter(|m| m.contains("loader/entries/") && m.ends_with(".conf"))
        .filter(|m| {
            !Command::new("sudo")
                .args(["test", "-e", &format!("/{m}")])
                .status()
                .is_ok_and(|s| s.success())
        })
        .cloned()
        .collect()
}

fn regenerar_arranque() -> bool {
    let (orden, args): (&str, &[&str]) = if util::has("limine-mkinitcpio") {
        ("limine-mkinitcpio", &[])
    } else if util::has("mkinitcpio") {
        ("mkinitcpio", &["-P"])
    } else if util::has("dracut") {
        ("dracut", &["--regenerate-all", "--force"])
    } else if util::has("booster") {
        ("booster", &["build", "--force"])
    } else {
        return true;
    };
    let mut a = vec![orden];
    a.extend(args);
    let hecho = sudo(&a);
    if hecho {
        println!("✓ initramfs regenerado");
    } else {
        println!("! {} falló: revísalo antes de reiniciar", a.join(" "));
    }
    hecho
}

fn restaurar_sistema(home: &Path, copia: &Copia, guardado: &Path) -> Result<(), String> {
    let Some(sis) = &copia.sistema else {
        println!("· esta copia no tiene archivos de sistema: me salto /etc y /boot");
        return Ok(());
    };
    let ficha = format!(".local/state/dotfiles/copia-{}", copia.fecha);
    let nuevos = leer_tar(&copia.tar, &format!("{ficha}/sistema-nuevo.txt"));
    let nuevos = archivos_nuevos(&nuevos);

    // Servicios que solo pone MacDots.
    for u in ["max-performance.service", "scx-sched.service"] {
        if nuevos.contains(&format!("etc/systemd/system/{u}").as_str()) {
            let _ = sudo(&["systemctl", "disable", "--now", u]);
        }
    }
    let dst = guardado.join("sistema");
    let dst_s = dst.to_string_lossy().into_owned();
    for rel in &nuevos {
        let p = Path::new("/").join(rel);
        if p.exists() || p.is_symlink() {
            let destino = format!("{dst_s}/{rel}");
            let padre = Path::new(&destino)
                .parent()
                .map(|d| d.to_string_lossy().into_owned());
            let movido = padre.is_some_and(|d| sudo(&["mkdir", "-p", &d]))
                && sudo(&["mv", &p.to_string_lossy(), &destino]);
            if movido {
                println!("· apartado /{rel}");
            } else {
                println!("! no pude apartar /{rel}");
            }
        }
    }
    let sis_s = sis.to_string_lossy().into_owned();
    let en_copia = miembros(sis)?;
    let fuera: Vec<String> = entradas_muertas(&en_copia)
        .iter()
        .map(|m| format!("--exclude={m}"))
        .collect();
    let mut a = vec!["tar", "-C", "/", "-xzpf", sis_s.as_str()];
    a.extend(fuera.iter().map(String::as_str));
    // Aunque algo no se pueda escribir se sigue: sin rehacer el arranque quedaría a medias.
    let mut bien = sudo(&a);
    if bien {
        println!("✓ archivos de sistema restaurados");
    } else {
        println!("! algún archivo de sistema no se pudo restaurar: sigo con lo demás");
    }
    cargadores_a_su_sitio(&en_copia.into_iter().collect());
    let _ = sudo(&["systemctl", "daemon-reload"]);
    servicios_sistema(&leer_tar(&copia.tar, &format!("{ficha}/servicios.txt")));

    // La shell de antes (MacDots pone zsh).
    let shell = leer_tar(&copia.tar, &format!("{ficha}/shell"));
    let shell = shell.trim();
    let usuario = std::env::var("USER").unwrap_or_default();
    if !shell.is_empty() && Path::new(shell).exists() && !usuario.is_empty() {
        if sudo(&["chsh", "-s", shell, &usuario]) {
            println!("✓ shell de nuevo: {shell}");
        } else {
            println!("! no pude volver a poner la shell: chsh -s {shell}");
        }
    }

    // Arranque: initramfs y menú, porque /etc/mkinitcpio* y grub han vuelto.
    bien &= regenerar_arranque();
    if Path::new("/boot/grub/grub.cfg").exists() && util::has("grub-mkconfig") {
        if sudo(&["grub-mkconfig", "-o", "/boot/grub/grub.cfg"]) {
            println!("✓ menú de GRUB regenerado");
        } else {
            println!("! grub-mkconfig falló: revísalo antes de reiniciar");
            bien = false;
        }
    }
    if util::has("limine-update") {
        let _ = sudo(&["limine-update"]);
    }

    // Paquetes: se enseñan, no se quitan (podrías querer alguno).
    let antes: BTreeSet<String> = leer_tar(&copia.tar, &format!("{ficha}/paquetes.txt"))
        .lines()
        .map(String::from)
        .collect();
    if !antes.is_empty() {
        let ahora: BTreeSet<String> = util::output_trim("pacman", &["-Qqe"])
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect();
        let nuevos: Vec<&String> = ahora.difference(&antes).collect();
        let faltan: Vec<&String> = antes.difference(&ahora).collect();
        let informe = home.join(format!(
            ".dotfiles-before-restore-{}-paquetes.txt",
            copia.fecha
        ));
        let txt = format!(
            "# Instalados después de la copia (los puso MacDots o tú):\n{}\n\n# Estaban antes y ya no:\n{}\n",
            nuevos
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            faltan
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
        );
        let _ = fs::write(&informe, txt);
        println!(
            "· paquetes: {} nuevos desde la copia, {} que faltan (lista en {})",
            nuevos.len(),
            faltan.len(),
            informe.display()
        );
        if !faltan.is_empty() {
            println!(
                "  para reinstalar los que faltan: sudo pacman -S --needed {}",
                faltan
                    .iter()
                    .take(40)
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
    bien.then_some(())
        .ok_or_else(|| "el sistema no quedó restaurado del todo: mira los avisos de arriba".into())
}

pub fn run(args: &[String]) -> Result<(), String> {
    let home = util::home()?;
    let lista = copias(&home);
    let mut cual: Option<&str> = None;
    let mut sistema = false;
    let mut si = false;
    let mut todo = false;
    let mut paquetes = false;
    for a in args {
        match a.as_str() {
            "--sistema" => sistema = true,
            "--completo" => (sistema, paquetes) = (true, true),
            "--si" | "-y" => si = true,
            "--todo" => todo = true,
            "--paquetes" => paquetes = true,
            "-h" | "--help" | "ayuda" => {
                println!(
                    "mac restaurar                    lista las copias\n\
                     mac restaurar original [--sistema]   vuelve a antes de MacDots\n\
                     mac restaurar FECHA [--sistema]      vuelve a esa copia\n\
                     \n  --completo todo: --sistema y --paquetes, el equipo como antes de MacDots\n  --sistema  también /etc y /boot, shell, servicios e initramfs (pide sudo)\n  --paquetes quita lo instalado después de la copia y reinstala lo que faltaba con su versión exacta\n             (pacman -U desde ~/.dotfiles-backup-FECHA-paquetes o la caché) y el mismo motivo de instalación\n             (pide confirmación). Se hace antes que --sistema\n  Con KDE en la copia, --sistema devuelve también sus datos (kwallet, plasma, konsole…) y la sesión de SDDM\n  --todo     revierte también lo que MacDots no toca (navegador, editor…)\n  --si       no preguntar"
                );
                return Ok(());
            }
            otro if cual.is_none() => cual = Some(otro),
            otro => return Err(format!("argumento de más: {otro}")),
        }
    }
    let Some(cual) = cual else {
        listar(&home, &lista);
        return Ok(());
    };
    let copia = match cual {
        "original" | "primera" => lista.first(),
        "ultima" | "última" => lista.last(),
        f => lista
            .iter()
            .find(|c| c.fecha == f || c.fecha.starts_with(f)),
    }
    .ok_or_else(|| format!("no encuentro la copia «{cual}» (mac restaurar para verlas)"))?;

    let entradas = miembros(&copia.tar)?;
    let en_copia: BTreeSet<String> = entradas.iter().filter_map(|m| raiz(m)).collect();
    // Lo que creó MacDots y no estaba en la copia también se aparta.
    let instalado =
        fs::read_to_string(home.join(".local/state/dotfiles/installed")).unwrap_or_default();
    let prefijo = format!("{}/", home.display());
    let mut instaladas: BTreeSet<String> = instalado
        .lines()
        .filter_map(|l| l.strip_prefix(&prefijo).and_then(raiz))
        .collect();
    // Lo que apartó la fase «Otros escritorios» también vuelve.
    let conflictos =
        fs::read_to_string(home.join(".local/state/dotfiles/conflicts")).unwrap_or_default();
    instaladas.extend(
        conflictos
            .lines()
            .filter_map(|l| l.strip_prefix("apartado "))
            .filter_map(|r| raiz(r.strip_prefix(&prefijo).unwrap_or(r))),
    );
    let kde = copia_con_kde(copia);
    let existe = |r: &str| {
        let p = home.join(r);
        p.exists() || p.is_symlink()
    };
    // Sin --todo, lo que MacDots no toca y sigue ahí se respeta: puede tener
    // cambios tuyos posteriores a la copia.
    let (raices, respetadas): (BTreeSet<String>, BTreeSet<String>) =
        en_copia.union(&instaladas).cloned().partition(|r| {
            todo || (kde && sistema && es_kde(r)) || !existe(r) || de_macdots(r, &instaladas)
        });
    let presentes: Vec<&String> = raices.iter().filter(|r| existe(r)).collect();
    let excluir: Vec<String> = respetadas
        .iter()
        .flat_map(|r| [format!("--exclude={r}"), format!("--exclude={r}/*")])
        .collect();

    println!(
        "Copia {} ({}): {} elementos de tu configuración.",
        copia.fecha,
        legible(&copia.fecha),
        raices.len()
    );
    if !respetadas.is_empty() {
        println!(
            "Se quedan como están ahora {} cosas que MacDots no toca (--todo para revertirlas también).",
            respetadas.len()
        );
    }
    println!(
        "Lo que hay ahora ({} elementos) se aparta, sin borrar nada, en ~/.dotfiles-before-restore-*/",
        presentes.len()
    );
    if sistema {
        println!("También /etc y /boot, la shell y el arranque (con sudo).");
    }
    if !si {
        if !io::stdin().is_terminal() {
            return Err("necesito confirmación: añade --si".into());
        }
        if !confirmar("¿Seguimos?") {
            println!("No he tocado nada.");
            return Ok(());
        }
    }

    let ahora = util::output_trim("date", &["+%Y%m%d-%H%M%S"]).unwrap_or_else(|| "ahora".into());
    let guardado = home.join(format!(".dotfiles-before-restore-{ahora}"));
    let mut fallos = 0;
    for r in &presentes {
        if let Err(e) = apartar(&home.join(r), &guardado, r) {
            eprintln!("! {e}");
            fallos += 1;
        }
    }
    if fallos > 0 {
        return Err(format!(
            "{fallos} elementos no se pudieron apartar: no restauro para no mezclar (lo apartado está en {})",
            guardado.display()
        ));
    }
    let ok = Command::new("tar")
        .arg("-C")
        .arg(&home)
        .arg("-xzpf")
        .arg(&copia.tar)
        .args(&excluir)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        return Err(format!(
            "no pude extraer la copia; lo de antes sigue en {}",
            guardado.display()
        ));
    }
    println!("✓ configuración restaurada desde {}", copia.tar.display());
    if !presentes.is_empty() {
        println!("· lo que había está en {}", guardado.display());
    }
    servicios_usuario(&home, copia);
    // Primero los paquetes: así pacman no pisa el /etc que viene después.
    if paquetes {
        restaurar_paquetes(&home, copia, si)?;
    }
    if sistema {
        restaurar_sistema(&home, copia, &guardado)?;
    } else if copia.sistema.is_some() {
        println!(
            "· el sistema (/etc, /boot, shell) no se ha tocado: añade --sistema si quieres volver también"
        );
    }
    println!("\nReinicia el equipo para ver tu escritorio de antes: systemctl reboot");
    println!("Para volver a MacDots: ejecuta de nuevo el instalador.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copia_de_1x_sin_apuntar_todo() {
        let rendimiento = "etc/sysctl.d/99-macdots-performance.conf";
        let limpia = archivos_nuevos("etc/sddm.conf.d/zz-macdots.conf\n");
        assert!(limpia.contains(&rendimiento));
        // Podría ser tuyo: solo si está apuntado.
        assert!(!limpia.contains(&"etc/systemd/zram-generator.conf"));
        // Copia hecha con MacDots ya puesto: el archivo es de entonces.
        assert!(!archivos_nuevos("etc/snapper/configs/root\n").contains(&rendimiento));
    }

    #[test]
    fn raices() {
        assert_eq!(
            raiz(".config/hypr/hyprland.conf").as_deref(),
            Some(".config/hypr")
        );
        assert_eq!(raiz(".config/hypr/").as_deref(), Some(".config/hypr"));
        assert_eq!(raiz(".config/").as_deref(), None);
        assert_eq!(raiz(".bashrc").as_deref(), Some(".bashrc"));
        assert_eq!(raiz(".local/bin/mac").as_deref(), Some(".local/bin/mac"));
        assert_eq!(
            raiz(".local/share/omarchy/bin/x").as_deref(),
            Some(".local/share/omarchy")
        );
        assert_eq!(raiz(".local/state/dotfiles/copia-1/info.txt"), None);
        assert_eq!(
            raiz(".claude/skills/a/SKILL.md").as_deref(),
            Some(".claude/skills")
        );
        assert_eq!(raiz("Pictures/wallpapers/x.jpg"), None);
        assert_eq!(raiz(".icons/tema/x").as_deref(), Some(".icons"));
    }

    #[test]
    fn solo_lo_de_macdots() {
        let inst: BTreeSet<String> = [".zshrc".to_string()].into();
        assert!(de_macdots(".config/hypr", &inst));
        assert!(de_macdots(".zshrc", &inst));
        assert!(!de_macdots(".config/google-chrome", &inst));
        assert!(!de_macdots(".config/walker", &inst));
    }

    #[test]
    fn versiones_y_motivos() {
        let v = parsear_versiones("kio 6.1.0-1\nbash 5.2.026-2\n");
        assert_eq!(v.get("kio").map(String::as_str), Some("6.1.0-1"));
        assert_eq!(v.len(), 2);
        let d = parsear_lista("kio\n\nlibx\n");
        assert!(d.contains("kio") && d.contains("libx") && d.len() == 2);
        let c: Vec<String> = [
            "kio-6.1.0-1-x86_64.pkg.tar.zst",
            "kio-6.1.0-1-x86_64.pkg.tar.zst.sig",
            "kio-extras-6.1.0-1-x86_64.pkg.tar.zst",
        ]
        .map(String::from)
        .into();
        assert_eq!(
            pkg_exacto(&c, "kio", "6.1.0-1").as_deref(),
            Some("kio-6.1.0-1-x86_64.pkg.tar.zst")
        );
        assert_eq!(pkg_exacto(&c, "kio", "6.2.0-1"), None);
    }

    #[test]
    fn datos_de_kde() {
        assert!(es_kde(".local/share/kwalletd"));
        assert!(es_kde(".local/state/plasmashellstaterc"));
        assert!(es_kde(".config/kdeglobals"));
        assert!(!es_kde(".local/share/baloo"));
        assert!(!es_kde(".config/google-chrome"));
    }

    #[test]
    fn fecha_legible() {
        assert_eq!(legible("20261215-101530"), "2026-12-15 10:15");
    }
}
