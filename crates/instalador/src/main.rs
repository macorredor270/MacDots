//! Instalador de TypeTest: reconocimiento, paquetes, configuración y verificación.

mod backup;
mod ctx;
mod equipo;
mod links;
mod packages;
mod reconocimiento;
mod system;
mod verify;
mod wifi;

use std::fs;
use std::io::{self, Write};
use std::process::Command;
use std::thread;
use std::time::Duration;

use ctx::{which, Ctx, Options};

const BANNER_UTF8: [&str; 6] = [
    "  ███╗   ███╗  █████╗   ██████╗",
    "  ████╗ ████║ ██╔══██╗ ██╔════╝",
    "  ██╔████╔██║ ███████║ ██║     ",
    "  ██║╚██╔╝██║ ██╔══██║ ██║     ",
    "  ██║ ╚═╝ ██║ ██║  ██║ ╚██████╗",
    "  ╚═╝     ╚═╝ ╚═╝  ╚═╝  ╚═════╝",
];

const BANNER_ASCII: [&str; 5] = [
    "  M   M   AAA    CCCC",
    "  MM MM  A   A  C    ",
    "  M M M  AAAAA  C    ",
    "  M   M  A   A  C    ",
    "  M   M  A   A   CCCC",
];

/// Mapa 2D de las letras MAC para extrusión en 3D (7x21).
const MAC_GLYPH: [&str; 7] = [
    "##   ##  #####   ##### ",
    "### ### ##   ## ##   ##",
    "####### ##   ## ##     ",
    "## # ## ####### ##     ",
    "##   ## ##   ## ##     ",
    "##   ## ##   ## ##   ##",
    "##   ## ##   ##  ##### ",
];

fn render_3d_frame(angle_y: f64, tilt_x: f64, width: usize, height: usize) -> Vec<String> {
    let mut zbuf = vec![f64::NEG_INFINITY; width * height];
    let mut shade = vec![0u8; width * height];

    let cos_y = angle_y.cos();
    let sin_y = angle_y.sin();
    let cos_x = tilt_x.cos();
    let sin_x = tilt_x.sin();

    let rows = MAC_GLYPH.len() as f64;
    let cols = MAC_GLYPH[0].len() as f64;
    let cx = (cols - 1.0) * 0.5;
    let cy = (rows - 1.0) * 0.5;

    // Extrusión en profundidad Z (5 capas para volumen real al girar)
    for (gy, line) in MAC_GLYPH.iter().enumerate() {
        for (gx, ch) in line.bytes().enumerate() {
            if ch != b'#' {
                continue;
            }
            let x0 = (gx as f64 - cx) * 1.15;
            let y0 = (gy as f64 - cy) * 1.15;

            for layer in -2i32..=2i32 {
                let z0 = layer as f64 * 0.65;
                // Rotación Y (giro principal)
                let xr = x0 * cos_y + z0 * sin_y;
                let zr1 = -x0 * sin_y + z0 * cos_y;
                // Inclinación X sutil para perspectiva 3D
                let yr = y0 * cos_x - zr1 * sin_x;
                let zr = y0 * sin_x + zr1 * cos_x;

                let dist = 28.0 - zr;
                if dist <= 1.0 {
                    continue;
                }
                let scale = 30.0 / dist;
                let sx = (width as f64 * 0.5 + xr * scale * 1.35).round() as isize;
                let sy = (height as f64 * 0.5 + yr * scale * 0.68).round() as isize;
                if sx < 0 || sy < 0 || sx >= width as isize || sy >= height as isize {
                    continue;
                }
                let idx = sy as usize * width + sx as usize;
                if zr > zbuf[idx] {
                    zbuf[idx] = zr;
                    // Iluminación combinando profundidad + cara frontal/trasera
                    let face_light = if layer.abs() == 2 { 1.0 } else { 0.72 };
                    let depth_norm = ((zr + 12.0) / 24.0).clamp(0.0, 1.0);
                    let lum = (depth_norm * 0.75 + face_light * 0.25).clamp(0.0, 1.0);
                    shade[idx] = match (lum * 4.99) as u8 {
                        4 => 5,
                        3 => 4,
                        2 => 3,
                        1 => 2,
                        _ => 1,
                    };
                }
            }
        }
    }

    let mut out = Vec::with_capacity(height);
    for y in 0..height {
        let mut row = String::with_capacity(width * 12);
        let mut last_lvl = 0u8;
        for x in 0..width {
            let lvl = shade[y * width + x];
            if lvl != last_lvl {
                match lvl {
                    0 => row.push_str("\x1b[0m"),
                    5 => row.push_str("\x1b[1;38;5;255m"),
                    4 => row.push_str("\x1b[38;5;250m"),
                    3 => row.push_str("\x1b[38;5;244m"),
                    2 => row.push_str("\x1b[38;5;239m"),
                    _ => row.push_str("\x1b[38;5;236m"),
                }
                last_lvl = lvl;
            }
            let glyph = match lvl {
                5 => '█',
                4 => '▓',
                3 => '▒',
                2 => '░',
                1 => '·',
                _ => ' ',
            };
            row.push(glyph);
        }
        if last_lvl != 0 {
            row.push_str("\x1b[0m");
        }
        out.push(row);
    }
    out
}

fn mostrar_banner(ctx: &mut Ctx) {
    let mut out = io::stdout();
    let animado = ctx.color();
    let utf8 = ctx.utf8();
    let lines: &[&str] = if utf8 { &BANNER_UTF8 } else { &BANNER_ASCII };
    let sub = if utf8 {
        "  TypeTest · Arch / CachyOS + Hyprland"
    } else {
        "  TypeTest - Arch / CachyOS + Hyprland"
    };

    if !animado || !utf8 {
        println!();
        for l in lines {
            println!("{l}");
        }
        println!("{sub}");
        ctx.log_line("== MAC · TypeTest ==");
        return;
    }

    let w = 44usize;
    let h = 8usize;
    let _ = writeln!(out, "\x1b[?25l");
    for _ in 0..h {
        let _ = writeln!(out);
    }

    // Giro 3D completo (0 -> 2π) con ease-out suave (~1.0 s a ~45 fps)
    let frames = 44usize;
    for i in 0..=frames {
        let t = i as f64 / frames as f64;
        // Ease-out cúbico para desacelerar con elegancia al aterrizar de frente
        let eased = 1.0 - (1.0 - t).powi(3);
        let angle = eased * std::f64::consts::TAU;
        let tilt = (t * std::f64::consts::PI).sin() * 0.28;
        let frame = render_3d_frame(angle, tilt, w, h);

        let _ = write!(out, "\x1b[{h}A");
        for line in frame {
            let _ = writeln!(out, "\x1b[2K{line}");
        }
        let _ = out.flush();
        thread::sleep(Duration::from_millis(22));
    }

    // Asentamiento limpio en el logo nítido final + subtítulo Geist
    let _ = write!(out, "\x1b[{h}A");
    for l in lines {
        let _ = writeln!(out, "\x1b[2K\x1b[1;38;5;255m{l}\x1b[0m");
    }
    let _ = writeln!(out, "\x1b[2K\x1b[38;5;244m{sub}\x1b[0m");
    let _ = writeln!(out, "\x1b[2K");
    let _ = write!(out, "\x1b[?25h");
    let _ = out.flush();
    ctx.log_line("== MAC · TypeTest ==");
}

fn main() {
    if let Err(e) = run() {
        eprintln!("\n  FALLO  {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let opts = Options::parse(std::env::args().skip(1))?;
    let mut ctx = Ctx::new(opts)?;
    instalar(&mut ctx)
}

fn preflight(ctx: &mut Ctx) -> Result<(), String> {
    ctx.fase("Comprobaciones previas");
    let uid = Command::new("id")
        .arg("-u")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    if uid == "0" {
        return Err("no lo ejecutes como root: usa tu usuario y deja que pida sudo".to_string());
    }
    if std::env::var_os("SUDO_USER").is_some() {
        ctx.aviso("lo has lanzado con sudo: mejor ejecútalo sin sudo");
    }

    let faltan: Vec<&str> = ["tar", "install", "mktemp", "df", "git", "cargo"]
        .into_iter()
        .filter(|p| which(p).is_none())
        .collect();
    if !faltan.is_empty() {
        return Err(format!(
            "faltan herramientas básicas: {} (instala base-devel, tar y rust)",
            faltan.join(", ")
        ));
    }

    if ctx.es_arch() {
        ctx.ok(&format!("distro: {}", ctx.pretty_os()));
    } else {
        ctx.aviso(&format!(
            "distro no basada en Arch ({}): solo se enlazan las configuraciones",
            ctx.pretty_os()
        ));
        ctx.do_paquetes = false;
        ctx.do_sistema = false;
        ctx.do_rendimiento = false;
    }

    let libre = Command::new("df")
        .args(["-BG", "--output=avail", "/"])
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .last()
                .unwrap_or("")
                .trim()
                .trim_end_matches('G')
                .parse::<u64>()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    if libre >= 10 {
        ctx.ok(&format!("espacio libre en /: {libre} GB"));
    } else {
        ctx.aviso(&format!("poco espacio libre en /: {libre} GB"));
    }

    if !ctx.repo.join("config").is_dir() {
        return Err(format!(
            "no encuentro {}",
            ctx.repo.join("config").display()
        ));
    }
    ctx.ok(&format!("repositorio: {}", ctx.repo.display()));
    let repo_s = ctx.repo.to_string_lossy().to_string();
    if ["/tmp/", "/var/tmp/", "/run/", "/media/", "/mnt/"]
        .iter()
        .any(|p| repo_s.starts_with(p))
    {
        ctx.aviso("el repositorio está en una ruta temporal: los enlaces dejarían de cargar");
    }

    let necesita_root = ctx.quiere("paquetes")
        || ctx.quiere("sistema")
        || ctx.quiere("servicios")
        || ctx.quiere("shell");
    if necesita_root && (ctx.do_paquetes || ctx.do_sistema) && !ctx.opts.simular {
        let red = Command::new("curl")
            .args([
                "-fsS",
                "-m",
                "8",
                "-o",
                "/dev/null",
                "https://archlinux.org",
            ])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if red {
            ctx.ok("red: archlinux.org responde");
        } else {
            ctx.aviso("sin red: los pasos que descargan fallarán");
        }
        if Command::new("sudo")
            .arg("-v")
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            ctx.ok("sudo listo");
        } else {
            ctx.fallo("sin sudo: se saltan los pasos de sistema");
            ctx.do_paquetes = false;
            ctx.do_sistema = false;
            ctx.do_rendimiento = false;
        }
    } else if ctx.opts.simular {
        ctx.nota("[sim] sin red ni sudo");
    }

    for d in [".local/state", ".local/bin", ".local/share/applications"] {
        if !ctx.opts.simular {
            let _ = fs::create_dir_all(ctx.home.join(d));
        }
    }
    Ok(())
}

fn instalar(ctx: &mut Ctx) -> Result<(), String> {
    mostrar_banner(ctx);
    preflight(ctx)?;
    reconocimiento::fase_reconocimiento(ctx);
    equipo::fase_perfil(ctx);

    backup::fase_copia(ctx)?;
    packages::fase_paquetes(ctx);
    links::fase_enlaces(ctx);
    equipo::fase_equipo(ctx);
    system::fase_shell(ctx);
    system::fase_servicios(ctx);
    system::fase_tema(ctx);
    system::fase_sistema(ctx);
    verify::fase_verificar(ctx);
    resumen(ctx);

    if ctx.counts.fallos == 0 && !ctx.pendiente_reinicio && !ctx.opts.simular {
        ctx.marcar_aplicado();
    }
    if ctx.counts.fallos > 0 {
        std::process::exit(1);
    }
    Ok(())
}

fn resumen(ctx: &mut Ctx) {
    let titulo = if ctx.counts.fallos > 0 {
        "Terminó con fallos — revisa los errores arriba"
    } else if ctx.counts.avisos > 0 {
        "Instalación lista con avisos"
    } else {
        "Todo listo"
    };
    let ok = ctx.counts.ok;
    let avisos = ctx.counts.avisos;
    let fallos = ctx.counts.fallos;
    let secs = ctx.inicio.elapsed().as_secs_f32();
    let log = ctx.log.display().to_string();

    if ctx.color() && ctx.utf8() {
        let head_plain = format!("MAC · {titulo} ({secs:.1}s)");
        let stats_plain = format!("{ok} ok · {avisos} avisos · {fallos} fallos");
        let log_plain = format!("Registro: {log}");
        let inner = head_plain
            .chars()
            .count()
            .max(stats_plain.chars().count())
            .max(log_plain.chars().count())
            .max(46);
        let pad_head = " ".repeat(inner - head_plain.chars().count());
        let pad_stats = " ".repeat(inner - stats_plain.chars().count());
        let pad_log = " ".repeat(inner - log_plain.chars().count());
        let bar = "─".repeat(inner + 4);

        println!("\n  \x1b[38;5;239m╭{bar}╮\x1b[0m");
        println!(
            "  \x1b[38;5;239m│\x1b[0m  \x1b[1;38;5;255mMAC\x1b[0m \x1b[38;5;244m·\x1b[0m \x1b[1;38;5;252m{titulo}\x1b[0m \x1b[38;5;242m({secs:.1}s)\x1b[0m{pad_head}  \x1b[38;5;239m│\x1b[0m"
        );
        println!(
            "  \x1b[38;5;239m│\x1b[0m  \x1b[38;5;114m{ok} ok\x1b[0m \x1b[38;5;240m·\x1b[0m \x1b[38;5;221m{avisos} avisos\x1b[0m \x1b[38;5;240m·\x1b[0m \x1b[38;5;203m{fallos} fallos\x1b[0m{pad_stats}  \x1b[38;5;239m│\x1b[0m"
        );
        println!(
            "  \x1b[38;5;239m│\x1b[0m  \x1b[38;5;243mRegistro: {log}\x1b[0m{pad_log}  \x1b[38;5;239m│\x1b[0m"
        );
        println!("  \x1b[38;5;239m╰{bar}╯\x1b[0m");
    } else {
        ctx.say("");
        ctx.say(&format!("> MAC - {titulo} ({secs:.1}s)"));
        ctx.say(&format!("  {ok} ok - {avisos} avisos - {fallos} fallos"));
        ctx.say(&format!("  Registro: {log}"));
    }
    ctx.log_line(&format!(
        "Resumen: {ok} ok, {avisos} avisos, {fallos} fallos ({secs:.1}s, {titulo})"
    ));
    if fallos == 0 {
        ctx.nota("Cierra sesión y vuelve a entrar para aplicar tema, shell y servicios.");
    }
}
