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

    if !animado {
        println!();
        for l in lines {
            println!("{l}");
        }
        println!("{sub}");
        ctx.log_line("== MAC · TypeTest ==");
        return;
    }

    let _ = writeln!(out, "\x1b[?25l");
    // 1) Revelado progresivo en gris tenue
    for l in lines {
        let _ = writeln!(out, "\x1b[90m{l}\x1b[0m");
        let _ = out.flush();
        thread::sleep(Duration::from_millis(26));
    }

    // 2) Barrido diagonal de luz monocroma (gris -> blanco puro Geist)
    let height = lines.len();
    let max_cols = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let steps = max_cols + height + 6;
    for step in (0..steps).step_by(2) {
        let _ = write!(out, "\x1b[{height}A");
        for (r, l) in lines.iter().enumerate() {
            let mut buf = String::with_capacity(l.len() * 2);
            for (c, ch) in l.chars().enumerate() {
                if ch == ' ' {
                    buf.push(' ');
                    continue;
                }
                let diag = c + r * 2;
                if diag + 4 >= step && diag <= step + 2 {
                    buf.push_str("\x1b[1;97m");
                    buf.push(ch);
                } else if diag < step {
                    buf.push_str("\x1b[37m");
                    buf.push(ch);
                } else {
                    buf.push_str("\x1b[90m");
                    buf.push(ch);
                }
            }
            buf.push_str("\x1b[0m");
            let _ = writeln!(out, "{buf}");
        }
        let _ = out.flush();
        thread::sleep(Duration::from_millis(16));
    }

    // 3) Asentamiento final en blanco nítido + subtítulo tenue
    let _ = write!(out, "\x1b[{height}A");
    for l in lines {
        let _ = writeln!(out, "\x1b[1;97m{l}\x1b[0m");
    }
    let _ = writeln!(out, "\x1b[90m{sub}\x1b[0m");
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
    let log = ctx.log.display().to_string();

    if ctx.color() && ctx.utf8() {
        println!("\n\x1b[90m╭──────────────────────────────────────────────────╮\x1b[0m");
        println!("\x1b[90m│\x1b[0m  \x1b[1;97mMAC · {titulo}\x1b[0m");
        println!(
            "\x1b[90m│\x1b[0m  \x1b[32m{ok} ok\x1b[0m \x1b[90m·\x1b[0m \x1b[33m{avisos} avisos\x1b[0m \x1b[90m·\x1b[0m \x1b[31m{fallos} fallos\x1b[0m"
        );
        println!("\x1b[90m│\x1b[0m  \x1b[90mRegistro: {log}\x1b[0m");
        println!("\x1b[90m╰──────────────────────────────────────────────────╯\x1b[0m");
    } else {
        ctx.say("");
        ctx.say(&format!("> MAC - {titulo}"));
        ctx.say(&format!("  {ok} ok - {avisos} avisos - {fallos} fallos"));
        ctx.say(&format!("  Registro: {log}"));
    }
    ctx.log_line(&format!(
        "Resumen: {ok} ok, {avisos} avisos, {fallos} fallos ({titulo})"
    ));
    if fallos == 0 {
        ctx.nota("Cierra sesión y vuelve a entrar para aplicar tema, shell y servicios.");
    }
}
