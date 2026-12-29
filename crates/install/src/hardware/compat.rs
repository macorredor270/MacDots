//! Lista de compatibilidad: antes de instalar dice cómo le fue a otros con el
//! mismo modelo; al terminar manda, sin datos personales, cómo fue aquí.
//! Se apaga con "no" en ~/.config/macdots/reports o MACDOTS_SIN_INFORMES=1.

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::context::{Ctx, which};
use crate::frase;
use crate::language::tr;

fn leer(ruta: &str) -> String {
    fs::read_to_string(ruta)
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// Rellenos que ponen los fabricantes cuando no hay nombre de verdad.
fn generico(t: &str) -> bool {
    let t = t.to_lowercase();
    t.is_empty()
        || [
            "to be filled",
            "system product name",
            "system manufacturer",
            "default string",
            "not applicable",
            "o.e.m",
        ]
        .iter()
        .any(|g| t.contains(g))
}

/// "LENOVO ThinkPad T14"; en sobremesas montadas a mano, la placa base.
pub fn modelo() -> String {
    unir(
        &leer("/sys/class/dmi/id/sys_vendor"),
        &leer("/sys/class/dmi/id/product_name"),
        &leer("/sys/class/dmi/id/board_vendor"),
        &leer("/sys/class/dmi/id/board_name"),
    )
}

fn unir(vendor: &str, producto: &str, placa_vendor: &str, placa: &str) -> String {
    let (v, p) = if generico(producto) {
        (placa_vendor, placa)
    } else {
        (vendor, producto)
    };
    let v = if generico(v) { "" } else { v };
    if generico(p) {
        return "Desconocido".into();
    }
    // "ASUSTeK COMPUTER INC." → "ASUSTeK"
    let marca = v
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_end_matches(',');
    if marca.is_empty() || p.to_lowercase().contains(&marca.to_lowercase()) {
        p.to_string()
    } else {
        format!("{marca} {p}")
    }
}

fn cpu() -> String {
    leer("/proc/cpuinfo")
        .lines()
        .find_map(|l| {
            l.strip_prefix("model name")
                .map(|v| v.trim_start_matches([':', ' ', '\t']).to_string())
        })
        .unwrap_or_default()
}

fn gpu() -> String {
    let Ok(o) = Command::new("lspci").output() else {
        return String::new();
    };
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter(|l| {
            l.contains("VGA") || l.contains("3D controller") || l.contains("Display controller")
        })
        .filter_map(|l| {
            l.split(": ")
                .nth(1)
                .map(|s| s.split(" (rev").next().unwrap_or(s).to_string())
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

fn arranque() -> &'static str {
    if Path::new("/boot/grub/grub.cfg").exists() {
        "grub"
    } else if Path::new("/boot/limine.conf").exists()
        || Path::new("/boot/limine/limine.conf").exists()
    {
        "limine"
    } else if Path::new("/boot/loader/loader.conf").exists() {
        "systemd-boot"
    } else {
        "otro"
    }
}

pub fn activado(home: &Path) -> bool {
    std::env::var_os("MACDOTS_SIN_INFORMES").is_none()
        && fs::read_to_string(home.join(".config/macdots/reports"))
            .map_or(true, |t| t.trim() != "no")
}

fn servidor(ctx: &Ctx) -> Option<String> {
    // MACDOTS_SERVIDOR: para pruebas contra un servidor local.
    if let Ok(propio) = std::env::var("MACDOTS_SERVIDOR") {
        return Some(propio.trim_end_matches('/').to_string());
    }
    [
        ctx.home.join(".config/macdots/community.url"),
        ctx.repo.join("config/community.url"),
    ]
    .iter()
    .filter_map(|p| fs::read_to_string(p).ok())
    .flat_map(|t| t.lines().map(|l| l.trim().to_string()).collect::<Vec<_>>())
    .find(|l| l.starts_with("https://") && !l.contains(char::is_whitespace))
    .map(|l| l.trim_end_matches('/').to_string())
}

fn codificar(t: &str) -> String {
    t.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Antes de instalar: cuántas veces se instaló en este modelo y dónde falló.
pub fn mostrar(ctx: &mut Ctx) {
    if !activado(&ctx.home) || which("curl").is_none() {
        return;
    }
    let Some(url) = servidor(ctx) else { return };
    let modelo = modelo();
    if modelo == "Desconocido" {
        return;
    }
    let Ok(o) = Command::new("curl")
        .args([
            "-sf",
            "--max-time",
            "5",
            &format!("{url}/compat?modelo={}", codificar(&modelo)),
        ])
        .output()
    else {
        return;
    };
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&o.stdout) else {
        return;
    };
    let Some(e) = v["equipos"].get(0) else {
        ctx.nota(frase!(
            "{modelo}: aún nadie lo ha instalado en este modelo",
            modelo
        ));
        return;
    };
    let total = e["instalaciones"].as_u64().unwrap_or(0);
    let bien = e["sin_fallos"].as_u64().unwrap_or(0);
    let fases: Vec<&str> = e["fases_con_fallos"]
        .as_array()
        .map(|a| a.iter().filter_map(|f| f.as_str()).collect())
        .unwrap_or_default();
    ctx.nota(frase!(
        "{modelo}: instalaciones: {total}, sin fallos: {bien}",
        modelo,
        total,
        bien
    ));
    if !fases.is_empty() {
        let fases: Vec<String> = fases.into_iter().map(tr).collect();
        ctx.nota(frase!(
            "fallos sobre todo en: {fases}",
            fases = fases.join(", ")
        ));
    }
}

/// Al terminar: el resultado de esta instalación, sin nada que identifique a la persona.
pub fn enviar(ctx: &mut Ctx) {
    if ctx.opts.simular || ctx.opts.solo.is_some() || !activado(&ctx.home) {
        return;
    }
    let resultado = if ctx.counts.fallos > 0 {
        "fallos"
    } else if ctx.counts.avisos > 0 {
        "avisos"
    } else {
        "ok"
    };
    if mandar(ctx, resultado) {
        ctx.nota("Resultado anónimo enviado a la lista de compatibilidad (MACDOTS_SIN_INFORMES=1 lo evita).");
    }
}

fn fases_pendientes(home: &Path) -> Vec<String> {
    fs::read_to_string(home.join(".local/state/macdots/install.tsv"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('\t').map(|(f, _)| f.to_string()))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn mandar(ctx: &Ctx, resultado: &str) -> bool {
    if which("curl").is_none() {
        return false;
    }
    let Some(url) = servidor(ctx) else {
        return false;
    };
    let equipo = resumen(&format!("macdots-informes:{}", leer("/etc/machine-id")));
    let cuerpo = serde_json::json!({
        "equipo": equipo,
        "version": env!("CARGO_PKG_VERSION"),
        "modelo": modelo(),
        "cpu": cpu(),
        "gpu": gpu(),
        "distro": ctx.pretty_os(),
        "arranque": arranque(),
        "resultado": resultado,
        "fases": fases_pendientes(&ctx.home),
    });
    let Ok(mut hijo) = Command::new("curl")
        .args([
            "-sf",
            "--max-time",
            "10",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ])
        .arg(format!("{url}/compat"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut e) = hijo.stdin.take() {
        let _ = e.write_all(cuerpo.to_string().as_bytes());
    }
    let ok = hijo.wait().is_ok_and(|s| s.success());
    if ok {
        // Cada versión cuenta una vez por equipo; la barra no lo repite.
        let marca = ctx.home.join(".local/state/macdots/reported");
        let _ = fs::create_dir_all(ctx.home.join(".local/state/macdots"));
        let _ = fs::write(marca, env!("CARGO_PKG_VERSION"));
    }
    ok
}

/// `macdots-install compat enviar`: tras actualizar, la barra cuenta este equipo en la versión nueva.
pub fn cli(args: &[String]) -> i32 {
    if args.first().map(String::as_str) != Some("enviar") {
        eprintln!("uso: macdots-install compat enviar");
        return 2;
    }
    let ctx = match Ctx::new(crate::context::Options {
        si: true,
        ..crate::context::Options::default()
    }) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    if !activado(&ctx.home) {
        return 0;
    }
    let hecho =
        fs::read_to_string(ctx.home.join(".local/state/macdots/reported")).unwrap_or_default();
    if hecho.trim() == env!("CARGO_PKG_VERSION") {
        return 0;
    }
    let resultado = if fases_pendientes(&ctx.home).is_empty() {
        "ok"
    } else {
        "avisos"
    };
    i32::from(!mandar(&ctx, resultado))
}

fn resumen(texto: &str) -> String {
    let Ok(mut hijo) = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    else {
        return String::new();
    };
    if let Some(mut e) = hijo.stdin.take() {
        let _ = e.write_all(texto.as_bytes());
    }
    hijo.wait_with_output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.split_whitespace().next().map(String::from))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modelo_legible() {
        assert_eq!(
            unir("LENOVO", "ThinkPad T14", "LENOVO", "20S0"),
            "LENOVO ThinkPad T14"
        );
        // Sobremesa montada: el producto es relleno, vale la placa.
        assert_eq!(
            unir(
                "System manufacturer",
                "System Product Name",
                "ASUSTeK COMPUTER INC.",
                "PRIME B550-PLUS"
            ),
            "ASUSTeK PRIME B550-PLUS"
        );
        assert_eq!(unir("Dell Inc.", "Dell XPS 13", "", ""), "Dell XPS 13");
        assert_eq!(
            unir("", "To Be Filled By O.E.M.", "", "Default string"),
            "Desconocido"
        );
    }

    #[test]
    fn codifica_la_consulta() {
        assert_eq!(
            codificar("ASUSTeK PRIME B550+"),
            "ASUSTeK%20PRIME%20B550%2B"
        );
    }
}
