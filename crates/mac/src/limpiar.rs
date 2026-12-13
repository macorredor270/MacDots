//! `mac limpiar`: enseña qué ocupa espacio sin necesidad y borra solo lo que
//! confirmes, categoría por categoría. Sin `--aplicar` no toca nada.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

const DIAS_PAPELERA: u64 = 30;

enum Accion {
    /// Borrar estas rutas (siempre dentro de tu carpeta personal).
    Borrar(Vec<PathBuf>),
    /// Ejecutar una orden (normalmente con sudo).
    Orden(Vec<String>),
}

struct Categoria {
    nombre: &'static str,
    bytes: u64,
    detalle: String,
    accion: Accion,
}

/// Tamaño real de un árbol sin seguir enlaces.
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
        .map(|e| tamano(&e.path()))
        .sum()
}

fn humano(bytes: u64) -> String {
    const MB: u64 = 1024 * 1024;
    if bytes >= 1024 * MB {
        format!("{:.1} GB", bytes as f64 / (1024 * MB) as f64)
    } else {
        format!("{} MB", bytes / MB)
    }
}

fn hijos(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    v.sort();
    v
}

fn salida(programa: &str, args: &[&str]) -> String {
    Command::new(programa)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn antiguo(ruta: &Path, dias: u64) -> bool {
    fs::symlink_metadata(ruta)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|d| d > Duration::from_secs(dias * 86_400))
}

/// Archivos de la papelera borrados hace más de `DIAS_PAPELERA`, con su ficha.
/// La fecha útil es la de la ficha `.trashinfo`: se crea al tirar el archivo.
fn papelera(home: &Path) -> Vec<PathBuf> {
    let base = home.join(".local/share/Trash");
    let mut out = Vec::new();
    for ficha in hijos(&base.join("info")) {
        if !antiguo(&ficha, DIAS_PAPELERA) {
            continue;
        }
        let Some(nombre) = ficha.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some(original) = nombre.strip_suffix(".trashinfo") else {
            continue;
        };
        out.push(base.join("files").join(original));
        out.push(ficha);
    }
    out
}

/// Copias del instalador que sobran. La copia `.tar.gz` más antigua es tu
/// configuración de antes de instalar nada: esa se conserva siempre.
fn copias_sobrantes(entradas: &[PathBuf]) -> Vec<PathBuf> {
    let nombre = |p: &PathBuf| {
        p.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let mut tars: Vec<&PathBuf> = entradas
        .iter()
        .filter(|p| nombre(p).starts_with(".dotfiles-backup-") && nombre(p).ends_with(".tar.gz"))
        .collect();
    tars.sort();
    let original = tars.first().copied();
    entradas
        .iter()
        .filter(|p| nombre(p).starts_with(".dotfiles-backup-") && Some(*p) != original)
        .cloned()
        .collect()
}

fn en_bytes(valor: &str, unidad: &str) -> u64 {
    let factor = match unidad {
        "KiB" => 1024.0,
        "MiB" => 1024.0 * 1024.0,
        "GiB" => 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    (valor.parse::<f64>().unwrap_or(0.0) * factor) as u64
}

/// Lo que `paccache -d` anuncia como «disk space saved: 131.25 MiB».
fn ahorro_paccache(salida: &str) -> u64 {
    salida
        .split_once("disk space saved:")
        .map(|(_, resto)| resto.trim_end_matches([')', '\n', ' ']))
        .and_then(|resto| {
            let mut c = resto.split_whitespace();
            Some(en_bytes(c.next()?, c.next()?))
        })
        .unwrap_or(0)
}

/// Suma los tamaños de `pacman -Qi` para una lista de paquetes.
fn tamano_paquetes(info: &str) -> u64 {
    info.lines()
        .filter_map(|l| l.strip_prefix("Installed Size"))
        .filter_map(|l| {
            let mut c = l.trim_start_matches([' ', ':']).split_whitespace();
            Some(en_bytes(c.next()?, c.next()?))
        })
        .sum()
}

fn categorias(home: &Path) -> Vec<Categoria> {
    let mut out = Vec::new();
    let mut rutas = |nombre: &'static str, detalle: String, lista: Vec<PathBuf>| {
        let bytes: u64 = lista.iter().map(|p| tamano(p)).sum();
        if bytes > 0 {
            out.push(Categoria {
                nombre,
                bytes,
                detalle,
                accion: Accion::Borrar(lista),
            });
        }
    };

    let cache = home.join(".cache");
    let mut aur = hijos(&cache.join("yay"));
    aur.extend(hijos(&cache.join("paru/clone")));
    rutas(
        "Compilaciones del AUR",
        "se vuelven a descargar al actualizar".into(),
        aur,
    );
    rutas(
        "Caché de npm",
        "se vuelve a descargar cuando haga falta".into(),
        hijos(&home.join(".npm/_cacache")),
    );
    rutas(
        "Miniaturas",
        "se regeneran solas".into(),
        hijos(&cache.join("thumbnails")),
    );
    rutas(
        "Papelera antigua",
        format!("tirado hace más de {DIAS_PAPELERA} días"),
        papelera(home),
    );
    let copias: Vec<PathBuf> = copias_sobrantes(&hijos(home))
        .into_iter()
        .filter(|p| antiguo(p, DIAS_PAPELERA))
        .collect();
    rutas(
        "Copias viejas del instalador",
        "se conserva tu copia original".into(),
        copias,
    );

    for (nombre, detalle, simular, borrar) in [
        (
            "Paquetes antiguos de pacman",
            "se conservan las 2 últimas versiones",
            "-dk2",
            "-rk2",
        ),
        (
            "Caché de paquetes desinstalados",
            "ya no están en tu sistema",
            "-duk0",
            "-ruk0",
        ),
    ] {
        let bytes = ahorro_paccache(&salida("paccache", &[simular]));
        if bytes > 0 {
            out.push(Categoria {
                nombre,
                bytes,
                detalle: detalle.into(),
                accion: Accion::Orden(["sudo", "paccache", borrar].map(String::from).to_vec()),
            });
        }
    }

    let huerfanos: Vec<String> = salida("pacman", &["-Qdtq"])
        .split_whitespace()
        .map(str::to_string)
        .collect();
    if !huerfanos.is_empty() {
        let mut args = vec!["-Qi"];
        args.extend(huerfanos.iter().map(String::as_str));
        let mut orden: Vec<String> = ["sudo", "pacman", "-Rns"].map(String::from).to_vec();
        orden.extend(huerfanos.clone());
        out.push(Categoria {
            nombre: "Paquetes que nada necesita",
            bytes: tamano_paquetes(&salida("pacman", &args)),
            detalle: huerfanos.join(" "),
            accion: Accion::Orden(orden),
        });
    }
    out
}

fn confirmar(pregunta: &str) -> bool {
    print!("  {pregunta} [s/N] ");
    let _ = io::stdout().flush();
    let mut r = String::new();
    io::stdin().read_line(&mut r).is_ok() && matches!(r.trim(), "s" | "S" | "si" | "sí")
}

fn aplicar(c: &Categoria, home: &Path) -> Result<(), String> {
    match &c.accion {
        Accion::Borrar(rutas) => {
            for p in rutas {
                if !p.starts_with(home) || p == home {
                    return Err(format!("no borro fuera de tu carpeta: {}", p.display()));
                }
                let Ok(meta) = fs::symlink_metadata(p) else {
                    continue;
                };
                let r = if meta.is_dir() {
                    fs::remove_dir_all(p)
                } else {
                    fs::remove_file(p)
                };
                r.map_err(|e| format!("no pude borrar {}: {e}", p.display()))?;
            }
            Ok(())
        }
        Accion::Orden(orden) => Command::new(&orden[0])
            .args(&orden[1..])
            .status()
            .map_err(|e| format!("no pude ejecutar {}: {e}", orden[0]))?
            .success()
            .then_some(())
            .ok_or_else(|| format!("falló: {}", orden.join(" "))),
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let borrar = match args {
        [] => false,
        [a] if a == "--aplicar" => true,
        _ => return Err("uso: mac limpiar [--aplicar]".to_string()),
    };
    if borrar && !io::stdin().is_terminal() {
        return Err("--aplicar pregunta antes de borrar: ejecútalo en una terminal".to_string());
    }
    let home = crate::util::home()?;
    let lista = categorias(&home);
    if lista.is_empty() {
        println!("  Nada que limpiar.");
        return Ok(());
    }
    for c in &lista {
        println!("  {:>9}  {} ({})", humano(c.bytes), c.nombre, c.detalle);
    }
    println!(
        "  {:>9}  en total",
        humano(lista.iter().map(|c| c.bytes).sum())
    );
    if !borrar {
        println!("\n  No he borrado nada. Para elegir qué borrar: mac limpiar --aplicar");
        return Ok(());
    }
    println!();
    let mut fallos = Vec::new();
    for c in &lista {
        if confirmar(&format!("¿Borrar «{}» ({})?", c.nombre, humano(c.bytes))) {
            if let Err(e) = aplicar(c, &home) {
                fallos.push(e);
            }
        }
    }
    if fallos.is_empty() {
        Ok(())
    } else {
        Err(fallos.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conserva_la_copia_original() {
        let e: Vec<PathBuf> = [
            "/h/.dotfiles-backup-20260102-000000.tar.gz",
            "/h/.dotfiles-backup-20260101-000000.tar.gz",
            "/h/.dotfiles-backup-20260101-000000",
            "/h/.zshrc",
        ]
        .map(PathBuf::from)
        .to_vec();
        let sobran = copias_sobrantes(&e);
        assert_eq!(sobran.len(), 2);
        assert!(!sobran.contains(&e[1]));
        assert!(!sobran.contains(&e[3]));
    }

    #[test]
    fn suma_tamanos_de_pacman() {
        let info = "Installed Size  : 1.50 MiB\nName : x\nInstalled Size  : 2.00 KiB\n";
        assert_eq!(tamano_paquetes(info), 1_572_864 + 2048);
        assert_eq!(humano(3 * 1024 * 1024), "3 MB");
        let real = "==> finished dry run: 3 candidates (disk space saved: 131.25 MiB)\n";
        assert_eq!(ahorro_paccache(real), 137_625_600);
        assert_eq!(
            ahorro_paccache("==> no candidate packages found for pruning"),
            0
        );
    }

    #[test]
    fn no_borra_fuera_de_la_carpeta_personal() {
        let c = Categoria {
            nombre: "x",
            bytes: 1,
            detalle: String::new(),
            accion: Accion::Borrar(vec![PathBuf::from("/etc/hostname")]),
        };
        assert!(aplicar(&c, Path::new("/home/nadie")).is_err());
        assert!(Path::new("/etc/hostname").exists());
    }
}
