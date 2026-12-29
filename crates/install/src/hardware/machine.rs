//! Ajustes de este equipo: pantallas (resolución, Hz y escala), fuentes,
//! fondos y ecualizador. La selección de pantalla es interactiva si hay TTY.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use macdots_proto::message::{Event, Request};
use serde_json::Value;

use crate::context::{Ctx, command_ok, copiar_con_permisos};
use crate::frase;
use crate::language::{dice_si, tr};

struct Modo {
    w: u64,
    h: u64,
    r: f64,
    raw: String,
}

struct Pantalla {
    name: String,
    actual: Option<Modo>,
    scale: f64,
    modos: Vec<Modo>,
}

struct Eleccion {
    name: String,
    modo: String,
    escala: String,
}

fn fecha() -> String {
    Command::new("date")
        .arg("+%F")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "hoy".to_string())
}

fn hostname() -> String {
    fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "este equipo".to_string())
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.is_file() {
            out.push(p);
        }
    }
}

fn num(v: f64) -> String {
    let mut s = format!("{v:.2}");
    while s.contains('.') && s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    s
}

fn parse_modo(s: &str) -> Option<Modo> {
    let (wh, rate) = s.split_once('@')?;
    let (w, h) = wh.split_once('x')?;
    Some(Modo {
        w: w.trim().parse().ok()?,
        h: h.trim().parse().ok()?,
        r: rate.trim().parse().ok()?,
        raw: s.to_string(),
    })
}

fn leer_modos() -> Option<Vec<Pantalla>> {
    let out = Command::new("hyprctl")
        .args(["monitors", "all", "-j"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let v: Value = serde_json::from_slice(&out.stdout).ok()?;
    let arr = v.as_array()?;
    let mut res = Vec::new();
    for m in arr {
        let Some(name) = m.get("name").and_then(Value::as_str) else {
            continue;
        };
        let width = m.get("width").and_then(Value::as_u64);
        let height = m.get("height").and_then(Value::as_u64);
        let rate = m.get("refreshRate").and_then(Value::as_f64);
        let actual = match (width, height, rate) {
            (Some(w), Some(h), Some(r)) => Some(Modo {
                w,
                h,
                r,
                raw: format!("{w}x{h}@{}", num(r)),
            }),
            _ => None,
        };
        let mut modos = Vec::new();
        if let Some(list) = m.get("availableModes").and_then(Value::as_array) {
            for item in list {
                if let Some(s) = item.as_str()
                    && let Some(m) = parse_modo(s)
                {
                    modos.push(m);
                }
            }
        }
        res.push(Pantalla {
            name: name.to_string(),
            actual,
            scale: m.get("scale").and_then(Value::as_f64).unwrap_or(1.0),
            modos,
        });
    }
    Some(res)
}

fn mejor(p: &Pantalla) -> Option<&Modo> {
    p.modos.iter().max_by(|a, b| {
        (a.w * a.h, a.r)
            .partial_cmp(&(b.w * b.h, b.r))
            .unwrap_or(std::cmp::Ordering::Equal)
    })
}

fn preguntar(texto: &str) -> String {
    print!("{texto}");
    let _ = io::stdout().flush();
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().to_string()
}

fn elegir(p: &Pantalla) -> Option<(String, String)> {
    println!();
    println!("{}", frase!("  Pantalla {nombre}", nombre = p.name));
    if let Some(a) = &p.actual {
        println!(
            "{} {}x{} @ {} Hz · {}×",
            tr("  Actual:"),
            a.w,
            a.h,
            num(a.r),
            num(p.scale)
        );
    }
    if p.modos.is_empty() {
        println!(
            "{}",
            tr("  No hay lista de modos: se usará el modo preferido.")
        );
        return Some(("preferred".to_string(), num(p.scale)));
    }

    let comunes = [
        (1920, 1080),
        (2560, 1440),
        (3440, 1440),
        (3840, 2160),
        (1280, 720),
        (1366, 768),
        (1600, 900),
        (1920, 1200),
    ];
    let mut resoluciones: Vec<(u64, u64)> = Vec::new();
    for (w, h) in comunes {
        if p.modos.iter().any(|m| m.w == w && m.h == h) {
            resoluciones.push((w, h));
        }
    }
    let mut otras: Vec<(u64, u64)> = Vec::new();
    for m in &p.modos {
        if !otras.contains(&(m.w, m.h)) && !resoluciones.contains(&(m.w, m.h)) {
            otras.push((m.w, m.h));
        }
    }
    otras.sort_by_key(|a| std::cmp::Reverse(a.0 * a.1));
    resoluciones.extend(otras);

    println!();
    println!("{}", tr("  Elige resolución (las comunes primero):"));
    for (i, (w, h)) in resoluciones.iter().enumerate() {
        let marca = if p
            .actual
            .as_ref()
            .map(|a| a.w == *w && a.h == *h)
            .unwrap_or(false)
        {
            "  ←"
        } else {
            ""
        };
        println!("   {}) {w}x{h}{marca}", i + 1);
    }
    let custom = resoluciones.len() + 1;
    println!("   {custom}) {} (1680x1050)", tr("escribir otra"));

    let defecto = p
        .actual
        .as_ref()
        .and_then(|a| {
            resoluciones
                .iter()
                .position(|(w, h)| *w == a.w && *h == a.h)
                .map(|i| i + 1)
        })
        .unwrap_or(1);
    let resp = preguntar(&frase!("\n  Número [Enter = {defecto}]: ", defecto).vista);
    let idx = if resp.is_empty() {
        defecto
    } else {
        resp.parse::<usize>().unwrap_or(defecto)
    };

    let (w, h) = if idx >= 1 && idx <= resoluciones.len() {
        resoluciones[idx - 1]
    } else if idx == custom {
        let r = preguntar("  1680x1050: ");
        let Some((w, h)) = r.split_once('x') else {
            println!("{}", tr("  Resolución no válida: uso la mejor."));
            let b = mejor(p)?;
            return Some((b.raw.clone(), num(p.scale)));
        };
        match (w.trim().parse::<u64>(), h.trim().parse::<u64>()) {
            (Ok(w), Ok(h)) if w > 0 && h > 0 => (w, h),
            _ => {
                println!("{}", tr("  Resolución no válida: uso la mejor."));
                let b = mejor(p)?;
                return Some((b.raw.clone(), num(p.scale)));
            }
        }
    } else {
        let b = mejor(p)?;
        return Some((b.raw.clone(), num(p.scale)));
    };

    let mut ratas: Vec<&Modo> = p.modos.iter().filter(|m| m.w == w && m.h == h).collect();
    ratas.sort_by(|a, b| b.r.partial_cmp(&a.r).unwrap_or(std::cmp::Ordering::Equal));
    let def_r = p
        .actual
        .as_ref()
        .filter(|a| a.w == w && a.h == h)
        .map(|a| a.r)
        .or_else(|| ratas.first().map(|m| m.r))
        .unwrap_or(60.0);

    println!();
    println!("  {w}x{h} · {}", tr("elige frecuencia:"));
    for (i, m) in ratas.iter().enumerate() {
        let marca = if (m.r - def_r).abs() < 0.01 {
            "  ←"
        } else {
            ""
        };
        println!("   {}) {} Hz{marca}", i + 1, num(m.r));
    }
    let custom_r = ratas.len() + 1;
    println!("   {custom_r}) {} (120)", tr("escribir otra"));
    let resp = preguntar(&frase!("\n  Número [Enter = {defecto}]: ", defecto = num(def_r)).vista);
    let idx = if resp.is_empty() {
        0
    } else {
        resp.parse::<usize>().unwrap_or(1)
    };

    let mut modo = if idx >= 1 && idx <= ratas.len() {
        format!("{w}x{h}@{}", num(ratas[idx - 1].r))
    } else if idx == custom_r {
        let r = preguntar("  Hz: ");
        match r.parse::<f64>() {
            Ok(r) if r > 0.0 => {
                if !ratas.iter().any(|m| (m.r - r).abs() < 0.01) {
                    println!(
                        "{}",
                        frase!(
                            "  {r} Hz no está en la lista de la pantalla; puede fallar.",
                            r
                        )
                    );
                }
                format!("{w}x{h}@{}", num(r))
            }
            _ => format!("{w}x{h}@{}", num(def_r)),
        }
    } else {
        format!("{w}x{h}@{}", num(def_r))
    };
    if !p.modos.iter().any(|m| m.raw == modo) {
        // Hyprland acepta modos con decimales; se conserva el texto del usuario.
        if !modo.contains('@') {
            modo = format!("{w}x{h}@{}", num(def_r));
        }
    }

    println!();
    let escala = preguntar(
        &frase!(
            "  Escala [1 · 1.25 · 1.5 · 2] (Enter = {escala}): ",
            escala = num(p.scale)
        )
        .vista,
    );
    let escala = match escala.parse::<f64>() {
        Ok(e) if (0.5..=4.0).contains(&e) => num(e),
        _ => num(p.scale),
    };

    Some((modo, escala))
}

fn escribir_equipo(ctx: &mut Ctx, elecciones: &[Eleccion]) {
    let dir = ctx.home.join(".config/hypr");
    let lua = dir.join("machine.lua");
    let conf = dir.join("machine.conf");
    let cab = format!(
        "generado por instalador el {} en {}; no está en el repo, edítalo a tu gusto",
        fecha(),
        hostname()
    );
    let mut lua_txt = format!("-- {cab}\n");
    let mut conf_txt = format!("# {cab}\n");
    for e in elecciones {
        lua_txt.push_str(&format!(
            "hl.monitor({{ output = \"{}\", mode = \"{}\", position = \"auto\", scale = {} }})\n",
            e.name, e.modo, e.escala
        ));
        conf_txt.push_str(&format!(
            "monitor = {}, {}, auto, {}\n",
            e.name, e.modo, e.escala
        ));
    }
    if ctx.gpu_nvidia && !ctx.gpu_hibrida {
        conf_txt.push_str(
            "env = LIBVA_DRIVER_NAME,nvidia\n\
             env = GBM_BACKEND,nvidia-drm\n\
             env = __GLX_VENDOR_LIBRARY_NAME,nvidia\n\
             env = WLR_NO_HARDWARE_CURSORS,1\n",
        );
    } else if ctx.gpu_hibrida {
        conf_txt.push_str(
            "# GPU híbrida (Optimus/AMD+NVIDIA): Hyprland usa la iGPU por defecto;\n\
             # lanza apps con `prime-run` para usar la dGPU NVIDIA sin romper la pantalla interna.\n",
        );
    }
    if ctx.es_vm {
        conf_txt.push_str(
            "env = WLR_NO_HARDWARE_CURSORS,1\n\
             env = WLR_RENDERER_ALLOW_SOFTWARE,1\n",
        );
    }
    if ctx.opts.simular {
        println!("  [sim] {} {}", lua.display(), conf.display());
        return;
    }
    let mut escrito = true;
    for (destino, texto) in [(&lua, &lua_txt), (&conf, &conf_txt)] {
        escrito &= crate::phases::links::sustituir(ctx, destino, |tmp| fs::write(tmp, texto));
    }
    if escrito {
        ctx.apuntar(&lua);
        ctx.apuntar(&conf);
        ctx.ok("pantallas guardadas en ~/.config/hypr/machine.lua y machine.conf");
    }
}

pub fn fase_perfil(ctx: &mut Ctx) {
    let toca = ctx
        .opts
        .solo
        .as_deref()
        .is_none_or(|s| s == "enlaces" || s == "equipo" || s == "perfil");
    if !toca {
        return;
    }
    if ctx.perfil_guardado && !ctx.opts.pantallas {
        ctx.nota(frase!(
            "equipo: {tipo} (se guarda en {perfil})",
            tipo = tr(if ctx.es_portatil {
                "portátil"
            } else {
                "sobremesa"
            }),
            perfil = ctx.perfil.display()
        ));
        return;
    }

    let auto = crate::context::tiene_bateria();
    if io::stdin().is_terminal() && !ctx.opts.simular && !ctx.opts.si {
        ctx.fase("Tipo de equipo");
        println!("{}", tr("  Esto ajusta el ahorro de energía."));
        let resp = preguntar(
            &frase!(
                "  ¿Es un portátil? (Enter = {recomendado}): ",
                recomendado = tr(if auto { "sí" } else { "no" })
            )
            .vista,
        );
        ctx.es_portatil = dice_si(&resp).unwrap_or(auto);
    } else {
        ctx.es_portatil = auto;
        if ctx.opts.simular {
            println!(
                "  [sim] {}",
                tr(if auto { "portátil" } else { "sobremesa" })
            );
        }
    }

    if ctx.opts.simular {
        return;
    }
    if let Some(dir) = ctx.perfil.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let texto = if ctx.es_portatil {
        "portatil\n"
    } else {
        "escritorio\n"
    };
    if fs::write(&ctx.perfil, texto).is_ok() {
        ctx.perfil_guardado = true;
        ctx.ok(frase!(
            "equipo guardado como {tipo}",
            tipo = tr(if ctx.es_portatil {
                "portátil"
            } else {
                "sobremesa"
            })
        ));
    } else {
        ctx.aviso("no pude guardar el tipo de equipo");
    }
}

/// El logo de cristal azul, solo si todavía no se ha elegido ningún fondo.
fn fondo_inicial(ctx: &mut Ctx) {
    let estado = ctx.home.join(".local/state/fondos/actual");
    let elegido = fs::read_to_string(&estado)
        .ok()
        .and_then(|t| t.lines().next().map(str::to_string))
        // Un avatar puesto de fondo por una versión anterior no es una elección.
        .is_some_and(|l| {
            let p = Path::new(&l);
            p.is_file() && !p.file_stem().is_some_and(|n| n == "avatar")
        });
    let imagen = ctx.home.join("Pictures/wallpapers/samples/sample-06.jpg");
    if elegido || !imagen.is_file() {
        return;
    }
    let ruta = imagen.to_string_lossy().into_owned();
    let cache = ctx.home.join(".cache");
    let escrito = fs::create_dir_all(ctx.home.join(".local/state/fondos"))
        .and_then(|()| fs::create_dir_all(&cache))
        .and_then(|()| fs::write(&estado, format!("{ruta}\n")))
        .and_then(|()| fs::write(cache.join("fondo_current"), &ruta));
    match escrito {
        Ok(()) => ctx.ok("fondo de pantalla inicial: el logo de cristal"),
        Err(e) => ctx.aviso(frase!("no pude poner el fondo inicial: {e}", e)),
    }
}

pub fn fase_equipo(ctx: &mut Ctx) {
    if !ctx.quiere("equipo") {
        return;
    }
    ctx.fase("Ajustes de este equipo");
    if !ctx.gpu_nvidia && !ctx.gpu_amd && !ctx.gpu_intel {
        crate::phases::packages::detectar_hardware(ctx);
    }

    let lua = ctx.home.join(".config/hypr/machine.lua");
    let conf = ctx.home.join(".config/hypr/machine.conf");
    let preguntar =
        io::stdin().is_terminal() && !ctx.opts.simular && !ctx.opts.si && ctx.do_pantallas();
    if ctx.usb.is_some() && !ctx.opts.pantallas {
        ctx.nota("USB: no fijo resoluciones; cada equipo usa la de su pantalla");
    } else if lua.is_file() && conf.is_file() && !ctx.opts.pantallas {
        ctx.ok(
            "pantallas: machine.lua y machine.conf ya existen (borra machine.lua para cambiarlas)",
        );
    } else {
        let pantallas = leer_modos();
        match pantallas {
            Some(lista) if !lista.is_empty() => {
                let mut elecciones = Vec::new();
                for p in &lista {
                    let (modo, escala) = if preguntar {
                        match elegir(p) {
                            Some(v) => v,
                            None => {
                                let b = mejor(p)
                                    .map(|m| m.raw.clone())
                                    .unwrap_or_else(|| "preferred".to_string());
                                (b, num(p.scale))
                            }
                        }
                    } else {
                        let b = mejor(p)
                            .map(|m| m.raw.clone())
                            .unwrap_or_else(|| "preferred".to_string());
                        let esc = if p.name.starts_with("eDP") && (p.scale - 1.0).abs() < 0.01 {
                            let w = mejor(p).map(|m| m.w).unwrap_or(0);
                            if w >= 3200 {
                                "2".to_string()
                            } else if w >= 2560 {
                                "1.5".to_string()
                            } else {
                                num(p.scale)
                            }
                        } else {
                            num(p.scale)
                        };
                        (b, esc)
                    };
                    println!("  {} → {} · {}×", p.name, modo, escala);
                    elecciones.push(Eleccion {
                        name: p.name.clone(),
                        modo,
                        escala,
                    });
                }
                escribir_equipo(ctx, &elecciones);
            }
            _ => {
                ctx.aviso("no estoy dentro de Hyprland: pantallas en modo automático");
                if !lua.exists() {
                    let cab = format!("generado por instalador el {} en {}", fecha(), hostname());
                    if !ctx.opts.simular {
                        let _ = fs::create_dir_all(lua.parent().unwrap_or(&ctx.home));
                        let _ = fs::write(
                            &lua,
                            format!(
                                "-- {cab}\n-- Sin sesión de Hyprland: modo preferido.\n\
                                 -- Vuelve a ejecutar el instalador con Hyprland abierto.\n"
                            ),
                        );
                        let _ = fs::write(
                            &conf,
                            format!(
                                "# {cab}\n# Sin sesión de Hyprland: modo preferido.\n\
                                 # Vuelve a ejecutar el instalador con Hyprland abierto.\n"
                            ),
                        );
                        ctx.apuntar(&lua);
                        ctx.apuntar(&conf);
                    }
                }
            }
        }
    }

    // Fuentes propias (DM Serif Display para hyprlock).
    let fuentes = ctx.repo.join("fonts");
    if fuentes.is_dir() {
        let mut files = Vec::new();
        walk(&fuentes, &mut files);
        let dst_dir = ctx.home.join(".local/share/fonts");
        let mut nuevas = 0;
        for f in files {
            let Ok(rel) = f.strip_prefix(&fuentes) else {
                continue;
            };
            let dst = dst_dir.join(rel);
            if dst.is_file() && fs::read(&f).ok() == fs::read(&dst).ok() {
                continue;
            }
            let existia = dst.exists();
            if !existia {
                ctx.apuntar(&dst);
            }
            if !ctx.opts.simular && copiar_con_permisos(&f, &dst).is_ok() {
                nuevas += 1;
            }
        }
        if nuevas > 0 {
            let dir_s = dst_dir.to_string_lossy().to_string();
            ctx.run("fc-cache", &["-f", &dir_s], false);
            ctx.ok("fuentes instaladas");
        } else {
            ctx.ok("fuentes instaladas");
        }
    }

    // Fondo inicial, y el del escritorio si hay sesión.
    if !ctx.opts.simular {
        fondo_inicial(ctx);
        let fondo = ctx.home.join(".local/bin/fondo");
        if fondo.exists() && std::env::var_os("WAYLAND_DISPLAY").is_some() {
            let fondo_s = fondo.to_string_lossy().to_string();
            if ctx.run(&fondo_s, &["restaurar"], false) {
                ctx.ok("fondo de pantalla restaurado");
            }
        }
    }
    // Regla soft-mixer para DACs USB Jieli (solo matchea ese VID/nombre, inocua en otros equipos)
    crate::phases::links::enlazar(
        ctx,
        &ctx.repo
            .join("config/wireplumber/wireplumber.conf.d/51-jieli-soft-mixer.conf"),
        &ctx.home
            .join(".config/wireplumber/wireplumber.conf.d/51-jieli-soft-mixer.conf"),
    );

    activar_eq(ctx);
}

/// La primera vez, o si ya está encendido, para que su archivo sea el de esta versión.
/// Apagado en Ajustes se queda apagado. macd conserva el perfil de 1.x.
fn activar_eq(ctx: &mut Ctx) {
    if ctx.home.join(".config/macdots/equalizer.json").exists()
        && !command_ok(
            "systemctl",
            &["--user", "is-enabled", "--quiet", "filter-chain.service"],
        )
    {
        return;
    }
    if ctx.opts.simular {
        println!("  [sim] MAC EQ");
        return;
    }
    match pedir_eq(&ctx.home.join(".local/bin/macd")) {
        Ok(()) => ctx.ok("ecualizador MAC EQ activo"),
        Err(e) => ctx.aviso(frase!("no pude activar el ecualizador: {e}", e)),
    }
}

fn pedir_eq(macd: &Path) -> Result<(), String> {
    let mut proceso = Command::new(macd)
        .arg("--quiet")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("macd: {e}"))?;
    let peticion = Request::SetEqualizer { on: true };
    let texto = serde_json::to_string(&peticion).map_err(|e| e.to_string())?;
    // Al soltar la entrada, macd contesta y termina.
    if let Some(mut entrada) = proceso.stdin.take() {
        writeln!(entrada, "{texto}").map_err(|e| format!("macd: {e}"))?;
    }
    let salida = proceso
        .wait_with_output()
        .map_err(|e| format!("macd: {e}"))?;
    let respuesta = String::from_utf8_lossy(&salida.stdout);
    match serde_json::from_str(respuesta.lines().next().unwrap_or_default()) {
        Ok(Event::Equalizer { on: true, .. }) => Ok(()),
        Ok(Event::Error { message }) => Err(message),
        _ => Err(tr("macd no contestó")),
    }
}
