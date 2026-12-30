//! Instalador MAC de macdots: reconocimiento, paquetes, configuración y verificación.

mod context;
mod diagnosis;
mod hardware;
mod language;
mod migrate;
mod phases;
mod progress;

use std::fs;
use std::io::{self, Write};
use std::panic::AssertUnwindSafe;
use std::process::Command;
use std::thread;
use std::time::Duration;

use context::{Ctx, Options, which};
use hardware::{compat, detect, machine, platform, power};
use language::{Frase, dice_si, tr};
use phases::{
    backup, boot, conflicts, kde, links, login, packages, reload, security, stability, system,
    verify,
};

const BANNER_ASCII: [&str; 5] = [
    "  M   M   AAA    CCCC",
    "  MM MM  A   A  C    ",
    "  M M M  AAAAA  C    ",
    "  M   M  A   A  C    ",
    "  M   M  A   A   CCCC",
];

/// Evalúa si un punto 2D (x, y) en coordenadas normalizadas pertenece a las letras "MAC".
/// Geometría analítica pura: bordes nítidos a cualquier ángulo y resolución, cero aliasing de bitmap.
/// Rango aproximado: x ∈ [-1.55, 1.55], y ∈ [-0.55, 0.55].
fn in_mac(x: f64, y: f64) -> bool {
    if y.abs() > 0.52 {
        return false;
    }
    // ── M : x ∈ [-1.50, -0.58] ──
    if (-1.50..=-0.58).contains(&x) {
        let lx = x + 1.04; // centrado en [-0.46, 0.46]
        // Astas verticales izquierda y derecha
        if lx.abs() >= 0.28 && lx.abs() <= 0.46 {
            return true;
        }
        // V interior diagonal (de arriba-fuera hacia centro-abajo)
        let vy = -0.52 + (0.42 - lx.abs()).max(0.0) * 1.95;
        if (y - vy).abs() <= 0.13 && lx.abs() <= 0.38 && y <= 0.22 {
            return true;
        }
        return false;
    }

    // ── A : x ∈ [-0.38, 0.38] ──
    if (-0.38..=0.38).contains(&x) {
        let lx = x.abs();
        // Piernas inclinadas desde vértice superior (0, -0.52) hasta base (±0.38, 0.52)
        let t = (y + 0.52) / 1.04; // 0 arriba, 1 abajo
        let outer = 0.09 + t * 0.30;
        let inner = (outer - 0.16).max(0.0);
        if lx <= outer && (lx >= inner || t < 0.16) {
            return true;
        }
        // Travesaño horizontal
        if (0.04..=0.20).contains(&y) && lx <= outer - 0.04 {
            return true;
        }
        return false;
    }

    // ── C : x ∈ [0.58, 1.48] ──
    if (0.58..=1.48).contains(&x) {
        let cx = x - 1.05; // centro del arco
        let r = (cx * cx * 1.15 + y * y).sqrt();
        // Anillo con apertura limpia a la derecha
        if (0.34..=0.52).contains(&r) && !(cx > 0.12 && y.abs() < 0.23) {
            return true;
        }
    }

    false
}

/// Raycast sobre el sólido 3D extruido de "MAC" con perspectiva real y sombreado metálico.
/// Devuelve intensidad [0..=255] (0 = fondo transparente) en una rejilla w × h (h par).
fn sample_mac_3d(angle_y: f64, tilt_x: f64, shimmer: f64, w: usize, h: usize) -> Vec<u8> {
    let mut pixels = vec![0u8; w * h];
    let cos_y = angle_y.cos();
    let sin_y = angle_y.sin();
    let cos_x = tilt_x.cos();
    let sin_x = tilt_x.sin();

    // Dirección de luz principal (arriba-izquierda-frente, estilo Vercel/Apple)
    let (lx, ly, lz) = (-0.32f64, -0.42f64, 0.85f64);
    let half_depth = 0.18f64;
    let cam_z = 5.2f64;

    for py in 0..h {
        let ny = (py as f64 + 0.5) / h as f64 * 2.0 - 1.0;
        for px in 0..w {
            let nx = (px as f64 + 0.5) / w as f64 * 2.0 - 1.0;

            // Rayo en espacio cámara (aspecto 1:1 en sub-píxeles half-block)
            let ro = (0.0f64, 0.0f64, cam_z);
            let rd_x = nx * 1.78;
            let rd_y = ny * 0.72;
            let rd_z = -cam_z;
            let rlen = (rd_x * rd_x + rd_y * rd_y + rd_z * rd_z).sqrt();
            let rd = (rd_x / rlen, rd_y / rlen, rd_z / rlen);

            // Transformar rayo al espacio local del objeto (rotación inversa: -tilt_x luego -angle_y)
            let inv_rot = |vx: f64, vy: f64, vz: f64| -> (f64, f64, f64) {
                // Inversa X (-tilt_x)
                let y1 = vy * cos_x + vz * sin_x;
                let z1 = -vy * sin_x + vz * cos_x;
                // Inversa Y (-angle_y)
                let x2 = vx * cos_y - z1 * sin_y;
                let z2 = vx * sin_y + z1 * cos_y;
                (x2, y1, z2)
            };

            let o = inv_rot(ro.0, ro.1, ro.2);
            let d = inv_rot(rd.0, rd.1, rd.2);

            // Intersección con la caja de profundidad z ∈ [-half_depth, half_depth]
            let (t_min, t_max) = if d.2.abs() > 1e-6 {
                let t1 = (-half_depth - o.2) / d.2;
                let t2 = (half_depth - o.2) / d.2;
                (t1.min(t2), t1.max(t2))
            } else if o.2.abs() <= half_depth {
                (0.0, 10.0)
            } else {
                continue;
            };
            if t_max < 0.0 {
                continue;
            }
            let t_start = t_min.max(0.0);

            // Marcha fina dentro del grosor de la placa (28 pasos = precisión sub-píxel)
            let steps = 28usize;
            let dt = (t_max - t_start) / steps as f64;
            let mut hit: Option<(f64, f64, f64, bool)> = None;
            for s in 0..=steps {
                let t = t_start + dt * s as f64;
                let hx = o.0 + d.0 * t;
                let hy = o.1 + d.1 * t;
                let hz = o.2 + d.2 * t;
                if in_mac(hx, hy) {
                    let is_face = s == 0 && (hz.abs() - half_depth).abs() < 0.03;
                    hit = Some((hx, hy, hz, is_face));
                    break;
                }
            }

            let Some((hx, hy, hz, is_face)) = hit else {
                continue;
            };

            // Normal local (cara frontal/trasera vs canto lateral extruido)
            let (nlx, nly, nlz) = if is_face {
                (0.0, 0.0, if hz >= 0.0 { 1.0 } else { -1.0 })
            } else {
                let eps = 0.025;
                let gx = (in_mac(hx - eps, hy) as i32 - in_mac(hx + eps, hy) as i32) as f64;
                let gy = (in_mac(hx, hy - eps) as i32 - in_mac(hx, hy + eps) as i32) as f64;
                let gl = (gx * gx + gy * gy).sqrt();
                if gl > 1e-4 {
                    (gx / gl, gy / gl, 0.0)
                } else {
                    (0.0, 0.0, 1.0)
                }
            };

            // Rotar normal a espacio cámara (angle_y luego tilt_x)
            let nx1 = nlx * cos_y + nlz * sin_y;
            let nz1 = -nlx * sin_y + nlz * cos_y;
            let ny2 = nly * cos_x - nz1 * sin_x;
            let nz2 = nly * sin_x + nz1 * cos_x;

            let diff = (nx1 * lx + ny2 * ly + nz2 * lz).max(0.0);
            let spec = diff.powf(5.0) * 0.35;
            // Sutil destello diagonal al asentarse de frente
            let sweep = if shimmer > 0.0 {
                let d_band = ((hx + hy * 0.5) - (shimmer * 4.2 - 2.1)).abs();
                (1.0 - (d_band * 2.2).min(1.0)) * 0.25
            } else {
                0.0
            };

            let base = if is_face {
                0.38 + diff * 0.54 + spec + sweep
            } else {
                // Canto extruido metálico oscuro para máximo contraste 3D
                0.16 + diff * 0.38 + spec * 0.5
            };
            let v = (base.clamp(0.14, 1.0) * 242.0).round() as u8;
            pixels[py * w + px] = v.max(24);
        }
    }
    pixels
}

/// Convierte la rejilla w × h (h par) en h/2 líneas usando half-blocks `▀` y TrueColor monocromo.
fn encode_halfblock(pixels: &[u8], w: usize, h: usize, truecolor: bool) -> Vec<String> {
    let rows = h / 2;
    let mut lines = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut s = String::with_capacity(w * 20);
        s.push_str("  ");
        let mut last_fg = 0u8;
        let mut last_bg = 0u8;
        for c in 0..w {
            let top = pixels[(r * 2) * w + c];
            let bot = pixels[(r * 2 + 1) * w + c];

            if top == 0 && bot == 0 {
                if last_fg != 0 || last_bg != 0 {
                    s.push_str("\x1b[0m");
                    last_fg = 0;
                    last_bg = 0;
                }
                s.push(' ');
                continue;
            }

            if top == bot {
                if last_fg != top || last_bg != 0 {
                    if last_bg != 0 {
                        s.push_str("\x1b[0m");
                        last_bg = 0;
                    }
                    push_fg(&mut s, top, truecolor);
                    last_fg = top;
                }
                s.push('█');
            } else if bot == 0 {
                if last_fg != top || last_bg != 0 {
                    if last_bg != 0 {
                        s.push_str("\x1b[0m");
                        last_bg = 0;
                    }
                    push_fg(&mut s, top, truecolor);
                    last_fg = top;
                }
                s.push('▀');
            } else if top == 0 {
                if last_fg != bot || last_bg != 0 {
                    if last_bg != 0 {
                        s.push_str("\x1b[0m");
                        last_bg = 0;
                    }
                    push_fg(&mut s, bot, truecolor);
                    last_fg = bot;
                }
                s.push('▄');
            } else {
                if last_fg != top {
                    push_fg(&mut s, top, truecolor);
                    last_fg = top;
                }
                if last_bg != bot {
                    push_bg(&mut s, bot, truecolor);
                    last_bg = bot;
                }
                s.push('▀');
            }
        }
        if last_fg != 0 || last_bg != 0 {
            s.push_str("\x1b[0m");
        }
        lines.push(s);
    }
    lines
}

fn push_fg(out: &mut String, lum: u8, truecolor: bool) {
    if truecolor {
        use std::fmt::Write as _;
        let _ = write!(out, "\x1b[38;2;{lum};{lum};{lum}m");
    } else {
        use std::fmt::Write as _;
        let idx = 232 + ((lum as u16 * 23) / 255) as u8;
        let _ = write!(out, "\x1b[38;5;{idx}m");
    }
}

fn push_bg(out: &mut String, lum: u8, truecolor: bool) {
    if truecolor {
        use std::fmt::Write as _;
        let _ = write!(out, "\x1b[48;2;{lum};{lum};{lum}m");
    } else {
        use std::fmt::Write as _;
        let idx = 232 + ((lum as u16 * 23) / 255) as u8;
        let _ = write!(out, "\x1b[48;5;{idx}m");
    }
}

fn supports_truecolor() -> bool {
    matches!(
        std::env::var("COLORTERM").as_deref(),
        Ok("truecolor" | "24bit")
    ) || matches!(
        std::env::var("TERM").as_deref(),
        Ok("xterm-kitty" | "xterm-256color" | "alacritty" | "wezterm")
    )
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
    if let Ok(cols) = std::env::var("COLUMNS")
        && let Ok(c) = cols.trim().parse::<usize>()
    {
        let rows = std::env::var("LINES")
            .ok()
            .and_then(|r| r.trim().parse::<usize>().ok())
            .unwrap_or(24);
        if c > 0 && rows > 0 {
            return (c, rows);
        }
    }
    if let Ok(out) = Command::new("stty")
        .arg("size")
        .stdin(std::process::Stdio::inherit())
        .output()
        && out.status.success()
    {
        let txt = String::from_utf8_lossy(&out.stdout);
        let mut parts = txt.split_whitespace();
        if let (Some(r), Some(c)) = (parts.next(), parts.next())
            && let (Ok(rows), Ok(cols)) = (r.parse::<usize>(), c.parse::<usize>())
            && cols > 0
            && rows > 0
        {
            return (cols, rows);
        }
    }
    (80, 24)
}

fn mostrar_banner(ctx: &mut Ctx) {
    if std::env::var_os("MACDOTS_GUI").is_some() {
        ctx.log_line("== MAC · MacDots ==");
        return;
    }
    let mut out = io::stdout();
    let animado = ctx.color();
    let utf8 = ctx.utf8();
    let sub = if utf8 {
        "  MacDots · Arch / CachyOS + Hyprland"
    } else {
        "  MacDots - Arch / CachyOS + Hyprland"
    };

    let (term_cols, term_rows) = if animado { terminal_size() } else { (80, 24) };
    let cabe_animacion = term_cols >= 50 && term_rows >= 14;

    if !animado || !utf8 || !cabe_animacion {
        let _ = writeln!(out);
        for l in BANNER_ASCII {
            if writeln!(out, "{l}").is_err() {
                return;
            }
        }
        let _ = writeln!(out, "{sub}");
        let _ = out.flush();
        ctx.log_line("== MAC · MacDots ==");
        return;
    }

    // 1) Pre-cargar TODOS los frames 3D en memoria antes de dibujar el primero:
    //    46×16 sub-píxeles (46×8 celdas con half-blocks `▀`) + TrueColor monocromo.
    let w = 44usize;
    let h_px = 16usize;
    let h_rows = h_px / 2;
    let tc = supports_truecolor();
    let spin_frames = 26usize;
    let shimmer_frames = 6usize;
    let mut preloaded: Vec<Vec<String>> = Vec::with_capacity(spin_frames + shimmer_frames + 2);

    // Giro 3D completo de 360° con ease-out cuártico + leve inclinación de perspectiva
    for i in 0..=spin_frames {
        let t = i as f64 / spin_frames as f64;
        let eased = 1.0 - (1.0 - t).powi(4);
        let angle = eased * std::f64::consts::TAU;
        let tilt = (t * std::f64::consts::PI).sin() * 0.16;
        let px = sample_mac_3d(angle, tilt, 0.0, w, h_px);
        preloaded.push(encode_halfblock(&px, w, h_px, tc));
    }

    // Destello especular sutil sobre el logo ya de frente (sin saltos de geometría)
    for i in 1..=shimmer_frames {
        let s = i as f64 / shimmer_frames as f64;
        let px = sample_mac_3d(0.0, 0.0, s, w, h_px);
        preloaded.push(encode_halfblock(&px, w, h_px, tc));
    }
    let final_frame = encode_halfblock(&sample_mac_3d(0.0, 0.0, 0.0, w, h_px), w, h_px, tc);

    // 2) Ocultar cursor protegido con RAII guard (siempre se restaura al salir)
    let _guard = CursorGuard;
    if writeln!(out, "\x1b[?25l").is_err() {
        return;
    }
    for _ in 0..h_rows {
        if writeln!(out).is_err() {
            return;
        }
    }
    if out.flush().is_err() {
        return;
    }

    // 3) Reproducir la animación 3D ya precargada a ~60 fps (~0,5 s)
    for frame in &preloaded {
        if write!(out, "\x1b[{h_rows}A").is_err() {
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
        thread::sleep(Duration::from_millis(16));
    }

    // 4) Frame final nítido + subtítulo Geist
    if write!(out, "\x1b[{h_rows}A").is_err() {
        return;
    }
    for line in &final_frame {
        if writeln!(out, "\x1b[2K{line}").is_err() {
            return;
        }
    }
    let _ = writeln!(out, "\x1b[2K\x1b[38;5;244m{sub}\x1b[0m");
    let _ = out.flush();

    ctx.log_line("== MAC · MacDots ==");
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        eprintln!(
            "\n  {}",
            frase!("error interno del instalador: {info}", info)
        )
    }));
    if let Err(e) = run() {
        explicar(&e);
        std::process::exit(1);
    }
}

/// Error que impide seguir: se muestra con su causa y su arreglo.
fn explicar(error: &Frase) {
    let mut informe = diagnosis::Informe::default();
    informe.anotar(error, "", true);
    eprintln!("{}", tr("\n  El instalador se detuvo"));
    for linea in informe.lineas() {
        eprintln!("  {linea}");
    }
}

/// `--idioma` ya cuenta para el primer mensaje, aunque sea el de un error.
fn cargar_idioma(args: &[String]) {
    let pedido = args
        .iter()
        .find_map(|a| language::conocido(a.strip_prefix("--idioma=")?));
    let casa = std::env::var_os("HOME").unwrap_or_default();
    if let Ok(repo) = context::find_repo() {
        let idioma = pedido.unwrap_or_else(|| language::elegido(casa.as_ref()));
        language::cargar(&repo, idioma);
    }
}

fn run() -> Result<(), Frase> {
    // Ajustes → Seguridad usa el instalador para poner o quitar cada capa.
    let args: Vec<String> = std::env::args().collect();
    cargar_idioma(&args);
    if args.get(1).map(String::as_str) == Some("sddm") {
        std::process::exit(login::cli());
    }
    if args.get(1).map(String::as_str) == Some("compat") {
        std::process::exit(compat::cli(&args[2..]));
    }
    if args.get(1).map(String::as_str) == Some("energia") {
        std::process::exit(power::cli(&args[2..]));
    }
    if args.get(1).map(String::as_str) == Some("seguridad") {
        std::process::exit(security::cli(&args[2..]));
    }
    let opts = Options::parse(std::env::args().skip(1))?;
    let mut ctx = Ctx::new(opts)?;
    if let Some(id) = ctx.opts.idioma.filter(|_| !ctx.opts.simular) {
        language::guardar(&ctx.home, id)
            .map_err(|e| frase!("no pude guardar el idioma: {e}", e))?;
    }
    instalar(&mut ctx)
}

fn boot_sin_montar(fstab: &str, mounts: &str) -> bool {
    let en = |tabla: &str| {
        tabla
            .lines()
            .map(str::trim_start)
            .filter(|l| !l.starts_with('#'))
            .any(|l| l.split_whitespace().nth(1) == Some("/boot"))
    };
    en(fstab) && !en(mounts)
}

fn preflight(ctx: &mut Ctx) -> Result<(), Frase> {
    if context::solo_barra() {
        ctx.do_paquetes = false;
        ctx.do_sistema = false;
        ctx.do_rendimiento = false;
        ctx.nota("paquetes y sistema: escribe «actualizar» en una terminal (piden contraseña)");
    }
    ctx.fase("Comprobaciones previas");
    let uid = Command::new("id")
        .arg("-u")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    if uid == "0" {
        return Err(frase!(
            "no lo ejecutes como root: usa tu usuario y deja que pida sudo"
        ));
    }
    if std::env::var_os("SUDO_USER").is_some() {
        ctx.aviso("lo has lanzado con sudo: mejor ejecútalo sin sudo");
    }

    let faltan: Vec<&str> = ["tar", "install", "mktemp", "df"]
        .into_iter()
        .filter(|p| which(p).is_none())
        .collect();
    // Rust, git y base-devel no: los pone la fase de paquetes, y lo publicado ya viene compilado.
    if !faltan.is_empty() {
        ctx.fallo(frase!(
            "faltan herramientas básicas: {faltan} (instala base-devel, tar y rust)",
            faltan = faltan.join(", ")
        ));
    }

    if ctx.es_arch() {
        ctx.ok(frase!("distro: {pretty_os}", pretty_os = ctx.pretty_os()));
    } else {
        ctx.aviso(frase!(
            "distro no basada en Arch ({pretty_os}): solo se enlazan las configuraciones",
            pretty_os = ctx.pretty_os()
        ));
        ctx.do_paquetes = false;
        ctx.do_sistema = false;
        ctx.do_rendimiento = false;
    }
    compat::mostrar(ctx);

    let libre = Command::new("df")
        .args(["-BG", "--output=avail", "/"])
        .output()
        .ok()
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .last()?
                .trim()
                .trim_end_matches('G')
                .parse::<u64>()
                .ok()
        });
    match libre {
        Some(gb) if gb >= 10 => ctx.ok(frase!("espacio libre en /: {gb} GB", gb)),
        Some(gb) if gb < 2 && ctx.do_paquetes && !ctx.opts.simular && ctx.quiere("paquetes") => {
            ctx.fallo(frase!("solo {gb} GB libres en /: no instalo paquetes", gb));
            ctx.do_paquetes = false;
        }
        Some(gb) => ctx.aviso(frase!("poco espacio libre en /: {gb} GB", gb)),
        None => ctx.aviso("no pude medir el espacio libre en /"),
    }

    // Un portátil que se apaga a mitad de actualizar puede no volver a arrancar.
    if ctx.es_portatil && !ctx.opts.simular && !con_cargador() {
        ctx.aviso("estás con batería: conecta el cargador antes de seguir (una actualización cortada puede dejar el equipo sin arrancar)");
    }
    // Con la hora mal, las descargas fallan por certificados «aún no válidos».
    if !ctx.opts.simular
        && context::command_ok("timedatectl", &["show", "-p", "NTPSynchronized", "--value"])
        && std::process::Command::new("timedatectl")
            .args(["show", "-p", "NTPSynchronized", "--value"])
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "no")
    {
        if ctx.do_sistema && ctx.run("timedatectl", &["set-ntp", "true"], true) {
            ctx.ok("hora sincronizada por red activada");
        } else {
            ctx.aviso("la hora no está sincronizada: si fallan las descargas, ejecuta «sudo timedatectl set-ntp true»");
        }
    }

    // Actualizar el kernel con /boot sin montar lo escribe en el disco raíz y el
    // equipo deja de arrancar: mejor no empezar.
    if ctx.do_paquetes {
        let leer = |r: &str| std::fs::read_to_string(r).unwrap_or_default();
        if boot_sin_montar(&leer("/etc/fstab"), &leer("/proc/mounts")) {
            ctx.fallo(
                "/boot está en /etc/fstab pero no está montado: no toco paquetes; ejecuta «sudo mount /boot» y repite",
            );
            ctx.do_paquetes = false;
        }
    }

    if !ctx.repo.join("config").is_dir() {
        return Err(frase!(
            "no encuentro {ruta}",
            ruta = ctx.repo.join("config").display()
        ));
    }
    ctx.ok(frase!("repositorio: {repo}", repo = ctx.repo.display()));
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
        if context::orden_sudo()
            .arg("-v")
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            ctx.ok("sudo listo");
            context::mantener_sudo();
        } else {
            ctx.fallo("sin sudo: se saltan los pasos de sistema");
            if std::env::var_os("MACDOTS_SISTEMA").is_some() {
                let _ = fs::write(ctx.home.join(".local/state/macdots/no-password"), "");
            }
            ctx.do_paquetes = false;
            ctx.do_sistema = false;
            ctx.do_rendimiento = false;
        }
    } else if ctx.opts.simular {
        ctx.nota("simulación: no se cambia nada");
    }

    if ctx.do_paquetes
        && ctx.quiere("paquetes")
        && !ctx.opts.simular
        && !packages::desbloquear_pacman(ctx)
    {
        ctx.fallo("pacman está bloqueado (/var/lib/pacman/db.lck): no instalo paquetes");
        ctx.do_paquetes = false;
    }

    if !ctx.opts.simular {
        for d in [
            ".config",
            ".local/state",
            ".local/bin",
            ".local/share/applications",
        ] {
            let dir = ctx.home.join(d);
            fs::create_dir_all(&dir).map_err(|e| {
                frase!(
                    "no puedo escribir en tu HOME ({ruta}): {e}",
                    ruta = dir.display(),
                    e
                )
            })?;
        }
    }
    Ok(())
}

fn instalar(ctx: &mut Ctx) -> Result<(), Frase> {
    mostrar_banner(ctx);
    preflight(ctx)?;
    migrate::fase_migrar(ctx);
    ctx.log_line(&format!(
        "== {} · {}",
        ctx.stamp,
        std::env::args().collect::<Vec<_>>().join(" ")
    ));
    // Lo que distingue esta ejecución: si algo cambia, no se da nada por hecho.
    let avance = (!ctx.opts.simular && ctx.opts.solo.is_none()).then(|| {
        let archivo = progress::ruta(&ctx.home);
        let clave = format!(
            "{} {} G{}",
            ctx.huella(),
            ctx.firma(),
            u8::from(context::solo_barra())
        );
        progress::empezar(&archivo, &clave);
        let hechas = progress::hechas(&archivo, &clave);
        (archivo, hechas)
    });
    paso(
        ctx,
        avance.as_ref(),
        "reconocimiento",
        detect::fase_reconocimiento,
    );
    paso(ctx, avance.as_ref(), "perfil", machine::fase_perfil);
    let mut a_salvo = true;
    paso(ctx, avance.as_ref(), "copia", |ctx| {
        a_salvo = backup::fase_copia(ctx).is_ok();
    });
    if !a_salvo {
        return Err(frase!(
            "sin copia de seguridad no cambio nada: libera espacio y vuelve a ejecutar ./install.sh"
        ));
    }
    paso(
        ctx,
        avance.as_ref(),
        "conflictos",
        conflicts::fase_conflictos,
    );
    paso(ctx, avance.as_ref(), "kde", kde::fase_kde);
    paso(ctx, avance.as_ref(), "paquetes", packages::fase_paquetes);
    paso(
        ctx,
        avance.as_ref(),
        "plataforma",
        platform::fase_plataforma,
    );
    paso(ctx, avance.as_ref(), "enlaces", links::fase_enlaces);
    paso(ctx, avance.as_ref(), "equipo", machine::fase_equipo);
    paso(ctx, avance.as_ref(), "shell", system::fase_shell);
    paso(ctx, avance.as_ref(), "servicios", system::fase_servicios);
    paso(ctx, avance.as_ref(), "tema", system::fase_tema);
    paso(ctx, avance.as_ref(), "sistema", system::fase_sistema);
    paso(
        ctx,
        avance.as_ref(),
        "estabilidad",
        stability::fase_estabilidad,
    );
    paso(ctx, avance.as_ref(), "seguridad", security::fase_seguridad);
    paso(ctx, avance.as_ref(), "arranque", boot::fase_arranque);
    paso(ctx, avance.as_ref(), "login", login::fase_login);
    paso(ctx, avance.as_ref(), "verificar", verify::fase_verificar);
    paso(ctx, avance.as_ref(), "recarga", reload::fase_recarga);
    resumen(ctx);
    compat::enviar(ctx);

    if ctx.counts.fallos == 0
        && !ctx.pendiente_reinicio
        && !ctx.opts.simular
        && ctx.opts.solo.is_none()
    {
        ctx.marcar_aplicado();
    }
    // Con fallos o interrumpida, se recuerda lo hecho para seguir por ahí.
    if let Some((archivo, _)) = &avance
        && ctx.counts.fallos == 0
    {
        progress::olvidar(archivo);
    }
    if ctx.counts.fallos > 0 {
        std::process::exit(1);
    }
    Ok(())
}

/// Un error interno en una sección no deja sin hacer las demás.
fn paso(
    ctx: &mut Ctx,
    avance: Option<&(std::path::PathBuf, Vec<String>)>,
    nombre: &str,
    f: impl FnOnce(&mut Ctx),
) {
    let avance = avance.filter(|_| progress::REANUDABLES.contains(&nombre));
    if avance.is_some_and(|(_, hechas)| hechas.iter().any(|h| h == nombre)) {
        ctx.nota(frase!(
            "«{nombre}» ya quedó hecho antes de cortarse: sigo",
            nombre
        ));
        return;
    }
    let antes = ctx.counts.fallos;
    if std::panic::catch_unwind(AssertUnwindSafe(|| f(ctx))).is_err() {
        ctx.fallo(frase!(
            "error interno en «{nombre}»: sigo con lo demás",
            nombre
        ));
    }
    // Lo que pide reiniciar se repite: así el aviso no se pierde.
    if let Some((archivo, _)) = avance
        && ctx.counts.fallos == antes
        && !ctx.pendiente_reinicio
    {
        progress::apuntar(archivo, nombre);
    }
}

fn resumen(ctx: &mut Ctx) {
    let titulo = tr(if ctx.counts.fallos > 0 {
        "Terminó con fallos — abajo tienes cómo arreglarlos"
    } else if ctx.counts.avisos > 0 {
        "Instalación lista con avisos"
    } else {
        "Todo listo"
    });
    let ok = ctx.counts.ok;
    let avisos = ctx.counts.avisos;
    let fallos = ctx.counts.fallos;
    let secs = format!("{:.1}", ctx.inicio.elapsed().as_secs_f32());
    let log = frase!("Registro: {ruta}", ruta = ctx.log.display()).vista;

    if ctx.color() && ctx.utf8() {
        let head = format!("MAC · {titulo} ({secs}s)");
        let cuentas = [
            (114, format!("{ok} ok")),
            (221, frase!("{avisos} avisos", avisos).vista),
            (203, frase!("{fallos} fallos", fallos).vista),
        ];
        let stats: Vec<&str> = cuentas.iter().map(|(_, t)| t.as_str()).collect();
        let stats = stats.join(" · ");
        let ancho = language::ancho;
        let inner = ancho(&head).max(ancho(&stats)).max(ancho(&log)).max(46);
        let hueco = |texto: &str| " ".repeat(inner - ancho(texto));
        let bar = "─".repeat(inner + 4);
        let borde = "\x1b[38;5;239m│\x1b[0m";
        let pintadas: Vec<String> = cuentas
            .iter()
            .map(|(color, texto)| format!("\x1b[38;5;{color}m{texto}\x1b[0m"))
            .collect();

        println!("\n  \x1b[38;5;239m╭{bar}╮\x1b[0m");
        println!(
            "  {borde}  \x1b[1;38;5;255mMAC\x1b[0m \x1b[38;5;244m·\x1b[0m \x1b[1;38;5;252m{titulo}\x1b[0m \x1b[38;5;242m({secs}s)\x1b[0m{}  {borde}",
            hueco(&head)
        );
        println!(
            "  {borde}  {}{}  {borde}",
            pintadas.join(" \x1b[38;5;240m·\x1b[0m "),
            hueco(&stats)
        );
        println!(
            "  {borde}  \x1b[38;5;243m{log}\x1b[0m{}  {borde}",
            hueco(&log)
        );
        println!("  \x1b[38;5;239m╰{bar}╯\x1b[0m");
    } else {
        println!("\n> MAC - {titulo} ({secs}s)");
        if context::con_interfaz() {
            // La ventana de actualizar cuenta con estas palabras.
            println!("  {ok} ok - {avisos} avisos - {fallos} fallos");
            println!("  Registro: {}", ctx.log.display());
        } else {
            println!(
                "  {ok} ok - {} - {}",
                frase!("{avisos} avisos", avisos),
                frase!("{fallos} fallos", fallos)
            );
            println!("  {log}");
        }
    }
    ctx.log_line(&format!(
        "{titulo}: {ok} ok, {avisos} avisos, {fallos} fallos ({secs}s)"
    ));
    ctx.mostrar_informe();
    if fallos == 0 {
        ctx.nota("Reinicia el equipo para que todo quede aplicado (barra, sesión, servicios y arranque).");
        ofrecer_reinicio(ctx);
    }
}

/// ¿Hay algún cargador enchufado? Sin datos se supone que sí.
fn con_cargador() -> bool {
    let mut hay_red = false;
    for e in std::fs::read_dir("/sys/class/power_supply")
        .into_iter()
        .flatten()
        .flatten()
    {
        let p = e.path();
        let tipo = std::fs::read_to_string(p.join("type")).unwrap_or_default();
        if matches!(tipo.trim(), "Mains" | "USB") {
            hay_red = true;
            if std::fs::read_to_string(p.join("online")).is_ok_and(|v| v.trim() == "1") {
                return true;
            }
        }
    }
    !hay_red
}

/// En una terminal de verdad se ofrece reiniciar al terminar; nunca por sí solo.
fn ofrecer_reinicio(ctx: &mut Ctx) {
    use std::io::{IsTerminal, Write};
    if ctx.opts.simular
        || ctx.opts.si
        || ctx.opts.solo.is_some()
        || std::env::var_os("MACDOTS_GUI").is_some()
        || std::env::var_os("MACDOTS_NONINTERACTIVE").is_some()
        || !std::io::stdin().is_terminal()
    {
        return;
    }
    print!("{}", tr("\n  ¿Reiniciar ahora? [s/N] "));
    let _ = std::io::stdout().flush();
    let mut r = String::new();
    if std::io::stdin().read_line(&mut r).is_ok() && dice_si(&r) == Some(true) {
        ctx.log_line("systemctl reboot");
        let _ = std::process::Command::new("systemctl")
            .arg("reboot")
            .status();
    } else {
        ctx.nota("cuando quieras: systemctl reboot");
    }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn detecta_boot_sin_montar() {
        let f = "# /boot viejo\nUUID=1 /boot vfat rw 0 2\n";
        assert!(super::boot_sin_montar(f, "a / btrfs rw 0 0\n"));
        assert!(!super::boot_sin_montar(f, "b /boot vfat rw 0 0\n"));
        assert!(!super::boot_sin_montar("UUID=2 / btrfs\n", ""));
    }
}
