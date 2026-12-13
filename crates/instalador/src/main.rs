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

/// Mapa sólido de las letras MAC (6x27) para giro 3D continuo sin huecos.
const MAC_SOLID: [&str; 6] = [
    "███   ███   █████    ██████",
    "████ ████  ██   ██  ██     ",
    "██ ███ ██  ███████  ██     ",
    "██  █  ██  ██   ██  ██     ",
    "██     ██  ██   ██  ██     ",
    "██     ██  ██   ██   ██████",
];

/// Renderiza una rotación 3D limpia alrededor del eje Y (efecto placa extruida).
/// Al usar muestreo continuo por columna + canto extruido proporcional a sin(θ),
/// nunca aparecen huecos ni píxeles rotos y aterriza sin salto en el logo final.
fn render_mac_spin(angle_y: f64, canvas_w: usize) -> Vec<String> {
    let cos_a = angle_y.cos();
    let sin_a = angle_y.sin();
    let abs_cos = cos_a.abs();

    // Brillo Lambertiano de la cara frontal según el ángulo respecto a la luz
    let (face_color, face_glyph) = if abs_cos > 0.82 {
        ("\x1b[1;38;5;255m", '█')
    } else if abs_cos > 0.55 {
        ("\x1b[38;5;250m", '█')
    } else if abs_cos > 0.30 {
        ("\x1b[38;5;245m", '▓')
    } else {
        ("\x1b[38;5;240m", '▒')
    };

    // Canto lateral 3D visible al girar de perfil
    let edge_color = "\x1b[38;5;238m";
    let edge_glyph = '▒';
    let depth = (sin_a.abs() * 3.2).round() as isize;
    let edge_dir: isize = if sin_a >= 0.0 { 1 } else { -1 };

    let src_w = MAC_SOLID[0].chars().count();
    let center_x = canvas_w as f64 * 0.5;
    let half_w = (src_w as f64 * 0.5) * abs_cos.max(0.06);

    let mut out = Vec::with_capacity(MAC_SOLID.len());
    for line in MAC_SOLID {
        let src: Vec<bool> = line.chars().map(|c| c != ' ').collect();
        // 0 = vacío, 1 = canto 3D, 2 = cara frontal
        let mut buf = vec![0u8; canvas_w];

        let x_start = (center_x - half_w).floor() as isize;
        let x_end = (center_x + half_w).ceil() as isize;
        let span = (x_end - x_start).max(1) as f64;

        // 1) Dibujar el canto extruido detrás de la cara
        for x in x_start..=x_end {
            let mut u = (x - x_start) as f64 / span;
            if cos_a < 0.0 {
                u = 1.0 - u;
            }
            let si = ((u * src_w as f64).floor() as usize).min(src_w - 1);
            if src[si] {
                for d in 1..=depth {
                    let ex = x + edge_dir * d;
                    if ex >= 0 && (ex as usize) < canvas_w {
                        buf[ex as usize] = 1;
                    }
                }
            }
        }

        // 2) Dibujar la cara frontal encima
        for x in x_start..=x_end {
            if x < 0 || (x as usize) >= canvas_w {
                continue;
            }
            let mut u = (x - x_start) as f64 / span;
            if cos_a < 0.0 {
                u = 1.0 - u;
            }
            let si = ((u * src_w as f64).floor() as usize).min(src_w - 1);
            if src[si] {
                buf[x as usize] = 2;
            }
        }

        let mut row = String::with_capacity(canvas_w * 8);
        let mut cur = 0u8;
        for cell in buf {
            if cell != cur {
                match cell {
                    0 => row.push_str("\x1b[0m"),
                    1 => row.push_str(edge_color),
                    _ => row.push_str(face_color),
                }
                cur = cell;
            }
            match cell {
                0 => row.push(' '),
                1 => row.push(edge_glyph),
                _ => row.push(face_glyph),
            }
        }
        if cur != 0 {
            row.push_str("\x1b[0m");
        }
        out.push(row);
    }
    out
}

/// RAII guard: garantiza que el cursor y los colores ANSI se restauren
/// siempre al salir de `mostrar_banner`, incluso ante errores de escritura.
struct CursorGuard;

impl Drop for CursorGuard {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = write!(out, "\x1b[0m\x1b[?25h");
        let _ = out.flush();
    }
}

/// Detecta dimensiones actuales del terminal (columnas, filas).
/// Si no se pueden leer con seguridad, asume un tamaño estándar seguro (80x24).
fn terminal_size() -> (usize, usize) {
    if let Ok(cols) = std::env::var("COLUMNS") {
        if let Ok(c) = cols.trim().parse::<usize>() {
            let rows = std::env::var("LINES")
                .ok()
                .and_then(|r| r.trim().parse::<usize>().ok())
                .unwrap_or(24);
            if c > 0 && rows > 0 {
                return (c, rows);
            }
        }
    }
    if let Ok(out) = Command::new("stty")
        .arg("size")
        .stdin(std::process::Stdio::inherit())
        .output()
    {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            let mut parts = txt.split_whitespace();
            if let (Some(r), Some(c)) = (parts.next(), parts.next()) {
                if let (Ok(rows), Ok(cols)) = (r.parse::<usize>(), c.parse::<usize>()) {
                    if cols > 0 && rows > 0 {
                        return (cols, rows);
                    }
                }
            }
        }
    }
    (80, 24)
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

    let (term_cols, term_rows) = if animado { terminal_size() } else { (80, 24) };
    let cabe_animacion = term_cols >= 38 && term_rows >= 12;

    if !animado || !utf8 || !cabe_animacion {
        let _ = writeln!(out);
        for l in lines {
            if writeln!(out, "{l}").is_err() {
                return;
            }
        }
        let _ = writeln!(out, "{sub}");
        let _ = out.flush();
        ctx.log_line("== MAC · TypeTest ==");
        return;
    }

    // 1) Pre-cargar todos los frames en memoria antes de dibujar el primero
    //    (evita cualquier tirón de CPU y garantiza fluidez constante).
    let canvas_w = 34usize;
    let h = MAC_SOLID.len();
    let total_frames = 48usize;
    let mut preloaded: Vec<Vec<String>> = Vec::with_capacity(total_frames + 1);
    for i in 0..=total_frames {
        let t = i as f64 / total_frames as f64;
        let eased = 1.0 - (1.0 - t).powi(3);
        let angle = eased * std::f64::consts::TAU;
        preloaded.push(render_mac_spin(angle, canvas_w));
    }

    // 2) Ocultar cursor protegido con RAII guard (siempre se restaura al salir)
    let _guard = CursorGuard;
    if writeln!(out, "\x1b[?25l").is_err() {
        return;
    }
    for _ in 0..h {
        if writeln!(out).is_err() {
            return;
        }
    }
    if out.flush().is_err() {
        return;
    }

    // 3) Reproducir la animación 3D ya cargada (~0.9 s)
    for frame in &preloaded {
        if write!(out, "\x1b[{h}A").is_err() {
            return;
        }
        for line in frame {
            if writeln!(out, "\x1b[2K{line}").is_err() {
                return;
            }
        }
        if out.flush().is_err() {
            return;
        }
        thread::sleep(Duration::from_millis(18));
    }

    // 4) Asentamiento final nítido + subtítulo y pausa obligatoria de 2 s
    if write!(out, "\x1b[{h}A").is_err() {
        return;
    }
    for l in lines {
        if writeln!(out, "\x1b[2K\x1b[1;38;5;255m{l}\x1b[0m").is_err() {
            return;
        }
    }
    let _ = writeln!(out, "\x1b[2K\x1b[38;5;244m{sub}\x1b[0m");
    let _ = out.flush();

    ctx.log_line("== MAC · TypeTest ==");
    thread::sleep(Duration::from_secs(2));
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
