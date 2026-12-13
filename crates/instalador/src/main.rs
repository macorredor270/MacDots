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
use std::process::Command;

use ctx::{which, Ctx, Options};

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
    preflight(ctx)?;
    ctx.say("");
    ctx.say("▌ TypeTest · instalando");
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
        "Terminó con fallos: revisa los FALLO de arriba"
    } else if ctx.counts.avisos > 0 {
        "Listo, con algunos avisos"
    } else {
        "Todo listo"
    };
    ctx.say("");
    ctx.say(&format!("▌ TypeTest · {titulo}"));
    ctx.say(&format!(
        "  {} correctos · {} avisos · {} fallos",
        ctx.counts.ok, ctx.counts.avisos, ctx.counts.fallos
    ));
    ctx.say(&format!("  Registro: {}", ctx.log.display()));
    if ctx.counts.fallos == 0 {
        ctx.say("");
        ctx.say("  Cierra sesión y vuelve a entrar para aplicar tema, shell y servicios.");
    }
}
