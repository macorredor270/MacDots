//! Seguridad: cortafuegos, SSH endurecido, protección del núcleo, llavero y
//! mitigaciones de CPU. Cada capa se puede quitar o poner desde Ajustes →
//! Seguridad (`macdots-install seguridad activar|desactivar CAPA`); el instalador
//! respeta lo que se eligió allí. Por defecto: todo puesto salvo las
//! mitigaciones de CPU, que cuestan rendimiento.

use std::fs;
use std::path::{Path, PathBuf};

use crate::context::{Ctx, Options, command_ok, falta_reiniciar, which};
use crate::frase;
use crate::phases::packages::{escribir_root, instalar_pacman, regenerar_initramfs};

pub const CAPAS: [&str; 5] = ["cortafuegos", "ssh", "nucleo", "llavero", "mitigaciones"];

const SYSCTL: &str = "etc/sysctl.d/99-macdots-security.conf";
const SSHD_DROPIN: &str = "/etc/ssh/sshd_config.d/50-macdots.conf";
const GRUB_DEFAULT: &str = "/etc/default/grub";
const KERNEL_CMDLINE: &str = "/etc/kernel/cmdline";
const LIMINE_DEFAULT: &str = "/etc/default/limine";
const SDBOOT_MANAGE: &str = "/etc/sdboot-manage.conf";
const SDBOOT_ENTRIES: &str = "/boot/loader/entries";

fn por_defecto(capa: &str) -> bool {
    capa != "mitigaciones"
}

/// Lo elegido en Ajustes: `capa=si|no` por línea.
fn eleccion_path(home: &Path) -> PathBuf {
    home.join(".config/macdots/security")
}

pub fn elegido(home: &Path, capa: &str) -> bool {
    fs::read_to_string(eleccion_path(home))
        .ok()
        .and_then(|t| {
            t.lines().find_map(|l| {
                l.strip_prefix(&format!("{capa}="))
                    .map(|v| v.trim() == "si")
            })
        })
        .unwrap_or_else(|| por_defecto(capa))
}

fn guardar_eleccion(home: &Path, capa: &str, on: bool) {
    let path = eleccion_path(home);
    let actual = fs::read_to_string(&path).unwrap_or_default();
    let mut lineas: Vec<String> = actual
        .lines()
        .filter(|l| !l.starts_with(&format!("{capa}=")))
        .map(String::from)
        .collect();
    lineas.push(format!("{capa}={}", if on { "si" } else { "no" }));
    if let Some(d) = path.parent() {
        let _ = fs::create_dir_all(d);
    }
    let _ = fs::write(&path, lineas.join("\n") + "\n");
}

// ── Línea de arranque (mitigaciones) ──────────────────────────────────────

/// Quita cualquier `mitigations=…` y, si se pide, añade `mitigations=off`.
pub fn con_mitigaciones(parametros: &str, desactivadas: bool) -> String {
    let mut v: Vec<&str> = parametros
        .split_whitespace()
        .filter(|p| !p.starts_with("mitigations="))
        .collect();
    if desactivadas {
        v.push("mitigations=off");
    }
    v.join(" ")
}

/// Cambia los parámetros entre comillas de la primera línea que empieza por `clave`.
/// `None` si no hay línea así (no se toca nada).
pub fn editar_entrecomillado(texto: &str, clave: &str, desactivadas: bool) -> Option<String> {
    let mut hecho = false;
    let lineas: Vec<String> = texto
        .lines()
        .map(|l| {
            if hecho || !l.trim_start().starts_with(clave) {
                return l.to_string();
            }
            let (Some(a), Some(b)) = (l.find('"'), l.rfind('"')) else {
                return l.to_string();
            };
            if a >= b {
                return l.to_string();
            }
            hecho = true;
            format!(
                "{}\"{}\"{}",
                &l[..a],
                con_mitigaciones(&l[a + 1..b], desactivadas),
                &l[b + 1..]
            )
        })
        .collect();
    hecho.then(|| lineas.join("\n") + "\n")
}

/// Entradas de systemd-boot: todas las líneas `options`.
pub fn editar_entrada(texto: &str, desactivadas: bool) -> String {
    texto
        .lines()
        .map(|l| match l.trim_start().strip_prefix("options") {
            Some(resto) if resto.starts_with(char::is_whitespace) => {
                format!("options {}", con_mitigaciones(resto, desactivadas))
            }
            _ => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn tiene_off(texto: &str) -> bool {
    texto
        .split(|c: char| c.is_whitespace() || c == '"' || c == '\'')
        .any(|p| p == "mitigations=off")
}

/// ¿El próximo arranque llevará `mitigations=off`?
fn arranque_sin_mitigaciones() -> bool {
    let leer = |p: &str| fs::read_to_string(p).unwrap_or_default();
    let grub = leer(GRUB_DEFAULT)
        .lines()
        .filter(|l| l.trim_start().starts_with("GRUB_CMDLINE_LINUX"))
        .any(tiene_off);
    let entradas = fs::read_dir(SDBOOT_ENTRIES)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| tiene_off(&fs::read_to_string(e.path()).unwrap_or_default()));
    grub || tiene_off(&leer(KERNEL_CMDLINE))
        || tiene_off(&leer(LIMINE_DEFAULT))
        || tiene_off(&leer(SDBOOT_MANAGE))
        || entradas
}

fn aplicar_mitigaciones(ctx: &mut Ctx, activar: bool) -> bool {
    let desactivadas = !activar;
    let mut tocado = false;
    let mut ok = true;
    if let Ok(t) = fs::read_to_string(GRUB_DEFAULT)
        && let Some(nuevo) = editar_entrecomillado(&t, "GRUB_CMDLINE_LINUX_DEFAULT=", desactivadas)
        && nuevo.trim_end() != t.trim_end()
    {
        tocado = true;
        // Solo la línea del kernel; el tema de GRUB no se toca.
        ok &= crate::phases::grub::regenerar(ctx, Some(&nuevo));
    }
    if let Ok(t) = fs::read_to_string(KERNEL_CMDLINE) {
        let nuevo = con_mitigaciones(t.trim(), desactivadas) + "\n";
        if nuevo != t {
            tocado = true;
            escribir_root(ctx, KERNEL_CMDLINE, &nuevo);
            ok &= regenerar_initramfs(ctx);
        }
    }
    if let Ok(t) = fs::read_to_string(LIMINE_DEFAULT)
        && let Some(nuevo) = editar_entrecomillado(&t, "KERNEL_CMDLINE", desactivadas)
        && nuevo != t
    {
        tocado = true;
        escribir_root(ctx, LIMINE_DEFAULT, &nuevo);
        if which("limine-update").is_some() {
            ok &= ctx.run("limine-update", &[], true);
        }
    }
    if let Ok(t) = fs::read_to_string(SDBOOT_MANAGE)
        && let Some(nuevo) = editar_entrecomillado(&t, "LINUX_OPTIONS=", desactivadas)
        && nuevo != t
    {
        tocado = true;
        escribir_root(ctx, SDBOOT_MANAGE, &nuevo);
    }
    for e in fs::read_dir(SDBOOT_ENTRIES).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "conf") {
            continue;
        }
        let Ok(t) = fs::read_to_string(&p) else {
            continue;
        };
        let nuevo = editar_entrada(&t, desactivadas);
        if nuevo != t {
            tocado = true;
            escribir_root(ctx, &p.to_string_lossy(), &nuevo);
        }
    }
    if tocado {
        ctx.pendiente_reinicio = true;
        if activar {
            ctx.ok("mitigaciones de CPU activadas (al reiniciar)");
        } else {
            ctx.ok("mitigaciones de CPU desactivadas: más rendimiento (al reiniciar)");
        }
    }
    ok
}

// ── Cortafuegos ───────────────────────────────────────────────────────────

fn puerto_ssh() -> String {
    fs::read_to_string("/etc/ssh/sshd_config")
        .unwrap_or_default()
        .lines()
        .find_map(|l| l.trim().strip_prefix("Port ").map(|p| p.trim().to_string()))
        .filter(|p| p.chars().all(|c| c.is_ascii_digit()))
        .unwrap_or_else(|| "22".into())
}

fn instalado(paquete: &str) -> bool {
    command_ok("pacman", &["-Q", paquete])
}

fn cortafuegos(ctx: &mut Ctx, activar: bool) -> bool {
    if !activar {
        if which("ufw").is_none() {
            return true;
        }
        let ok = ctx.run("ufw", &["disable"], true);
        let _ = ctx.run("systemctl", &["disable", "--now", "ufw"], true);
        ctx.ok("cortafuegos desactivado");
        return ok;
    }
    if command_ok("systemctl", &["is-active", "--quiet", "firewalld"]) {
        ctx.nota("usas firewalld: lo dejo como está y no activo ufw");
        return true;
    }
    instalar_pacman(ctx, &["ufw".to_string()]);
    if which("ufw").is_none() && !ctx.opts.simular {
        ctx.aviso("no se pudo instalar ufw: sin cortafuegos");
        return false;
    }
    // Si ya lo tenías activo, tus reglas y tu política se quedan: solo se añade lo necesario.
    let ya = cortafuegos_activo();
    let mut ok = ya
        || (ctx.run("ufw", &["default", "deny", "incoming"], true)
            && ctx.run("ufw", &["default", "allow", "outgoing"], true));
    // Lo que ya usas sigue funcionando.
    if instalado("kdeconnect") || instalado("gsconnect") {
        ok &= ctx.run("ufw", &["allow", "1714:1764/udp"], true)
            && ctx.run("ufw", &["allow", "1714:1764/tcp"], true);
    }
    if which("localsend").is_some() || which("localsend_app").is_some() {
        ok &= ctx.run("ufw", &["allow", "53317"], true);
    }
    if which("syncthing").is_some() {
        ok &= ctx.run("ufw", &["allow", "22000"], true)
            && ctx.run("ufw", &["allow", "21027/udp"], true);
    }
    if command_ok("systemctl", &["is-enabled", "--quiet", "sshd"]) {
        // Abierto pero con límite de intentos: así no te quedas fuera.
        let regla = format!("{}/tcp", puerto_ssh());
        ok &= ctx.run("ufw", &["limit", &regla], true);
    }
    if !ya && falta_reiniciar() {
        // «ufw enable» se desactiva solo si no puede cargar las reglas ahora mismo.
        ok &= ctx.run(
            "sed",
            &["-i", "s/^ENABLED=.*/ENABLED=yes/", "/etc/ufw/ufw.conf"],
            true,
        ) && ctx.run("systemctl", &["enable", "ufw"], true);
        if ok {
            ctx.nota("el kernel se ha actualizado: esto se aplica al reiniciar");
        }
        return ok;
    }
    if !ya {
        ok &= ctx.run("ufw", &["--force", "enable"], true);
        let _ = ctx.run("systemctl", &["enable", "--now", "ufw"], true);
    }
    if ok {
        ctx.ok("cortafuegos activo: se bloquea lo que entra sin pedirlo");
    }
    ok
}

fn cortafuegos_activo() -> bool {
    fs::read_to_string("/etc/ufw/ufw.conf")
        .is_ok_and(|t| t.lines().any(|l| l.trim() == "ENABLED=yes"))
        && command_ok("systemctl", &["is-enabled", "--quiet", "ufw"])
}

// ── SSH ───────────────────────────────────────────────────────────────────

fn hay_sshd() -> bool {
    Path::new("/usr/bin/sshd").exists()
}

pub fn sshd_conf(con_claves: bool) -> String {
    let mut s = String::from(
        "# MacDots: SSH endurecido. Se quita en Ajustes → Seguridad.\n\
         PermitRootLogin no\n\
         MaxAuthTries 3\n\
         LoginGraceTime 30\n\
         PermitEmptyPasswords no\n\
         X11Forwarding no\n\
         ClientAliveInterval 300\n\
         ClientAliveCountMax 2\n",
    );
    if con_claves {
        s.push_str("# Ya entras con clave: la contraseña deja de servir por SSH.\nPasswordAuthentication no\nKbdInteractiveAuthentication no\n");
    }
    s
}

fn ssh(ctx: &mut Ctx, activar: bool) -> bool {
    if !hay_sshd() {
        return true;
    }
    let activo = command_ok("systemctl", &["is-active", "--quiet", "sshd"]);
    if !activar {
        if Path::new(SSHD_DROPIN).exists() {
            let _ = ctx.run("rm", &["-f", SSHD_DROPIN], true);
            if activo {
                let _ = ctx.run("systemctl", &["reload", "sshd"], true);
            }
        }
        // Solo si está instalado: si no, systemctl falla y saldría como aviso sin motivo.
        if which("sshguard").is_some() {
            let _ = ctx.run("systemctl", &["disable", "--now", "sshguard"], true);
        }
        ctx.ok("SSH vuelve a su configuración normal");
        return true;
    }
    let incluye = fs::read_to_string("/etc/ssh/sshd_config").is_ok_and(|t| {
        t.lines()
            .any(|l| l.trim_start().starts_with("Include") && l.contains("sshd_config.d"))
    });
    if !incluye {
        ctx.aviso("tu sshd_config no lee /etc/ssh/sshd_config.d: no lo endurezco");
        return false;
    }
    let claves = fs::metadata(ctx.home.join(".ssh/authorized_keys")).is_ok_and(|m| m.len() > 0);
    escribir_root(ctx, SSHD_DROPIN, &sshd_conf(claves));
    // Si la configuración resultante no vale, se quita: nunca se deja SSH roto.
    // Sin claves de host (sshd nunca arrancó) `sshd -t` falla siempre: se crean
    // como haría el propio servicio la primera vez.
    let sin_claves = fs::read_dir("/etc/ssh").map_or(true, |rd| {
        !rd.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.starts_with("ssh_host_") && n.ends_with("_key")
        })
    });
    if sin_claves && !ctx.opts.simular {
        let _ = ctx.run("ssh-keygen", &["-A"], true);
    }
    if !ctx.opts.simular && !ctx.run("sshd", &["-t"], true) {
        let _ = ctx.run("rm", &["-f", SSHD_DROPIN], true);
        ctx.aviso("la configuración de SSH no pasó la prueba: la dejo como estaba");
        return false;
    }
    if activo {
        let _ = ctx.run("systemctl", &["reload", "sshd"], true);
    }
    if command_ok("systemctl", &["is-enabled", "--quiet", "sshd"]) {
        instalar_pacman(ctx, &["sshguard".to_string()]);
        if which("sshguard").is_some() {
            let _ = ctx.run("systemctl", &["enable", "--now", "sshguard"], true);
        }
    }
    if claves {
        ctx.ok("SSH endurecido: sin root, 3 intentos y solo con clave");
    } else {
        ctx.ok("SSH endurecido: sin root y 3 intentos (añade una clave para quitar la contraseña)");
    }
    true
}

// ── Núcleo y red ──────────────────────────────────────────────────────────

/// Claves `clave = valor` de un archivo sysctl (sin comentarios).
fn claves_sysctl(texto: &str) -> Vec<(String, String)> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with(';'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

fn nucleo(ctx: &mut Ctx, activar: bool) -> bool {
    crate::migrate::sistema(ctx);
    let destino = Path::new("/").join(SYSCTL);
    // Valores que había antes de activar: al desactivar se devuelven al momento.
    let previos = ctx.home.join(".local/state/macdots/sysctl-before-security");
    if !activar {
        if destino.exists() {
            let _ = ctx.run("rm", &["-f", &destino.to_string_lossy()], true);
        }
        let guardados = fs::read_to_string(&previos).unwrap_or_default();
        for (k, v) in claves_sysctl(&guardados) {
            let _ = ctx.run("sysctl", &["-q", "-w", &format!("{k}={v}")], true);
        }
        // Lo que pongan otros archivos de /etc/sysctl.d vuelve a mandar.
        let _ = ctx.run("sysctl", &["-q", "--system"], true);
        let _ = fs::remove_file(&previos);
        ctx.ok("protección del núcleo quitada");
        return true;
    }
    let origen = ctx.repo.join("system").join(SYSCTL);
    if !previos.exists() && !ctx.opts.simular {
        let antes: String = claves_sysctl(&fs::read_to_string(&origen).unwrap_or_default())
            .iter()
            .filter_map(|(k, _)| {
                std::process::Command::new("sysctl")
                    .args(["-n", k])
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .map(|o| format!("{k} = {}\n", String::from_utf8_lossy(&o.stdout).trim()))
            })
            .collect();
        if let Some(dir) = previos.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(&previos, antes);
    }
    if fs::read(&origen).ok() != fs::read(&destino).ok()
        && !ctx.run(
            "install",
            &[
                "-Dm",
                "644",
                &origen.to_string_lossy(),
                &destino.to_string_lossy(),
            ],
            true,
        )
    {
        return false;
    }
    let ok = ctx.run("sysctl", &["-q", "-p", &destino.to_string_lossy()], true);
    if ok {
        ctx.ok("protección del núcleo y de la red aplicada");
    }
    ok
}

// ── Llavero ───────────────────────────────────────────────────────────────

fn llavero(ctx: &mut Ctx, activar: bool) -> bool {
    let unidad = "gnome-keyring-daemon.socket";
    if !activar {
        // El paquete lo deja activado para todos (/etc/systemd/user): un `disable`
        // de usuario no basta, se enmascara solo para esta persona.
        let _ = ctx.run("systemctl", &["--user", "disable", unidad], false);
        let ok = ctx.run("systemctl", &["--user", "mask", unidad], false);
        ctx.ok("llavero: ya no se abre solo al entrar");
        return ok;
    }
    let _ = ctx.run("systemctl", &["--user", "unmask", unidad], false);
    instalar_pacman(ctx, &["gnome-keyring".to_string(), "libsecret".to_string()]);
    let pam = fs::read_to_string("/etc/pam.d/sddm").unwrap_or_default();
    if Path::new("/etc/pam.d/sddm").exists() && !pam.contains("pam_gnome_keyring") {
        ctx.aviso(
            "el inicio de sesión no abre el llavero (falta pam_gnome_keyring en /etc/pam.d/sddm)",
        );
    }
    let ok = ctx.run("systemctl", &["--user", "enable", unidad], false);
    if ok {
        ctx.ok("llavero cifrado: se abre con tu contraseña al iniciar sesión");
        if crate::phases::login::gestor_habilitado().is_none()
            || crate::phases::login::entra_sin_login()
        {
            ctx.nota(
                "entras sin contraseña: el llavero la pedirá la primera vez que una app lo use",
            );
        }
    }
    ok
}

fn llavero_activo() -> bool {
    command_ok(
        "systemctl",
        &[
            "--user",
            "is-enabled",
            "--quiet",
            "gnome-keyring-daemon.socket",
        ],
    )
}

// ── Aplicar ───────────────────────────────────────────────────────────────

fn aplicar(ctx: &mut Ctx, capa: &str, on: bool) -> bool {
    match capa {
        "cortafuegos" => cortafuegos(ctx, on),
        "ssh" => ssh(ctx, on),
        "nucleo" => nucleo(ctx, on),
        "llavero" => llavero(ctx, on),
        "mitigaciones" => aplicar_mitigaciones(ctx, on),
        _ => false,
    }
}

/// ¿Está puesta ahora? (`None`: no aplica en este equipo.)
pub fn estado(home: &Path, capa: &str) -> Option<bool> {
    let _ = home;
    match capa {
        "cortafuegos" => Some(cortafuegos_activo()),
        "ssh" => hay_sshd().then(|| Path::new(SSHD_DROPIN).exists()),
        "nucleo" => Some(
            Path::new("/").join(SYSCTL).exists()
                || macdots_proto::system::previous(SYSCTL)
                    .is_some_and(|viejo| Path::new("/").join(viejo).exists()),
        ),
        "llavero" => Some(llavero_activo()),
        "mitigaciones" => Some(!arranque_sin_mitigaciones()),
        _ => None,
    }
}

const FAILLOCK: &str = "/etc/security/faillock.conf";

/// De fábrica, tres despistes cierran la cuenta diez minutos, también con la contraseña
/// buena. Quien ya puso sus valores se queda con ellos.
fn con_margen(conf: &str) -> Option<String> {
    let puesto = conf
        .lines()
        .filter_map(|l| l.split(['=', '#']).next())
        .any(|clave| matches!(clave.trim(), "deny" | "unlock_time"));
    (!puesto).then(|| {
        format!(
            "{}\n\n# MacDots: cinco intentos y dos minutos de espera.\ndeny = 5\nunlock_time = 120\n",
            conf.trim_end()
        )
    })
}

fn margen_de_contrasena(ctx: &mut Ctx) {
    let Ok(conf) = fs::read_to_string(FAILLOCK) else {
        return;
    };
    if let Some(nuevo) = con_margen(&conf) {
        escribir_root(ctx, FAILLOCK, &nuevo);
        ctx.ok("contraseña equivocada: 5 intentos y 2 minutos de espera");
    }
}

pub fn fase_seguridad(ctx: &mut Ctx) {
    if !ctx.quiere("seguridad") {
        return;
    }
    ctx.fase("Seguridad");
    if !ctx.do_sistema {
        ctx.nota("sin sudo: la seguridad se configura en Ajustes → Seguridad");
        return;
    }
    margen_de_contrasena(ctx);
    for capa in CAPAS {
        let on = elegido(&ctx.home, capa);
        if !aplicar(ctx, capa, on) {
            ctx.aviso(frase!(
                "{capa}: no se pudo dejar como elegiste; se puede repetir en Ajustes → Seguridad",
                capa
            ));
        }
    }
}

/// `macdots-install seguridad estado | activar CAPA | desactivar CAPA`
pub fn cli(args: &[String]) -> i32 {
    let mut ctx = match Ctx::new(Options {
        si: true,
        ..Options::default()
    }) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    match args.first().map(String::as_str) {
        Some("estado") | None => {
            let campos: Vec<String> = CAPAS
                .iter()
                .map(|c| {
                    let v = match estado(&ctx.home, c) {
                        Some(true) => "true",
                        Some(false) => "false",
                        None => "null",
                    };
                    format!("\"{c}\":{v}")
                })
                .collect();
            let activas_ahora = !fs::read_to_string("/proc/cmdline").is_ok_and(|c| tiene_off(&c));
            println!(
                "{{{},\"mitigaciones_ahora\":{activas_ahora}}}",
                campos.join(",")
            );
            0
        }
        Some(accion @ ("activar" | "desactivar")) => {
            let Some(capa) = args.get(1).filter(|c| CAPAS.contains(&c.as_str())) else {
                eprintln!("capas: {}", CAPAS.join(", "));
                return 2;
            };
            let on = accion == "activar";
            ctx.log_line(&format!("== seguridad {accion} {capa}"));
            let ok = aplicar(&mut ctx, capa, on);
            if ok {
                guardar_eleccion(&ctx.home, capa, on);
            }
            i32::from(!ok)
        }
        Some(otra) => {
            eprintln!(
                "macdots-install seguridad: {otra} (estado | activar CAPA | desactivar CAPA)"
            );
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_margen_respeta_lo_que_haya_puesto_el_dueno() {
        let nuevo = con_margen("# deny = 3\n# unlock_time = 600\n").unwrap();
        assert!(nuevo.starts_with("# deny = 3\n"));
        assert!(nuevo.contains("\ndeny = 5\nunlock_time = 120\n"));
        assert_eq!(con_margen(&nuevo), None);
        assert_eq!(con_margen("deny = 0\n"), None);
    }

    #[test]
    fn lee_claves_sysctl() {
        let t = "# nota\nkernel.kptr_restrict = 2\n\n; otra\nnet.ipv4.tcp_syncookies=1\n";
        assert_eq!(
            claves_sysctl(t),
            vec![
                ("kernel.kptr_restrict".into(), "2".into()),
                ("net.ipv4.tcp_syncookies".into(), "1".into())
            ]
        );
    }

    #[test]
    fn mitigaciones_en_la_linea() {
        assert_eq!(
            con_mitigaciones("quiet mitigations=off splash", false),
            "quiet splash"
        );
        assert_eq!(
            con_mitigaciones("quiet splash", true),
            "quiet splash mitigations=off"
        );
        assert_eq!(
            con_mitigaciones("quiet mitigations=auto", true),
            "quiet mitigations=off"
        );
    }

    #[test]
    fn grub_solo_cambia_la_linea_del_kernel() {
        let g = "GRUB_TIMEOUT=5\nGRUB_CMDLINE_LINUX_DEFAULT=\"quiet mitigations=off splash\"\nGRUB_THEME=\"/x\"\n";
        let n = editar_entrecomillado(g, "GRUB_CMDLINE_LINUX_DEFAULT=", false).unwrap();
        assert_eq!(
            n,
            "GRUB_TIMEOUT=5\nGRUB_CMDLINE_LINUX_DEFAULT=\"quiet splash\"\nGRUB_THEME=\"/x\"\n"
        );
        assert!(editar_entrecomillado("A=1\n", "GRUB_CMDLINE_LINUX_DEFAULT=", true).is_none());
        let l = "KERNEL_CMDLINE[default]+=\"quiet splash\"\n";
        assert_eq!(
            editar_entrecomillado(l, "KERNEL_CMDLINE", true).unwrap(),
            "KERNEL_CMDLINE[default]+=\"quiet splash mitigations=off\"\n"
        );
    }

    #[test]
    fn entradas_de_systemd_boot() {
        let e = "title Arch\nlinux /vmlinuz\noptions root=UUID=1 rw quiet\n";
        assert_eq!(
            editar_entrada(e, true),
            "title Arch\nlinux /vmlinuz\noptions root=UUID=1 rw quiet mitigations=off\n"
        );
        assert!(tiene_off("options rw mitigations=off"));
    }

    #[test]
    fn ssh_sin_claves_no_quita_la_contrasena() {
        assert!(!sshd_conf(false).contains("PasswordAuthentication no"));
        assert!(sshd_conf(true).contains("PasswordAuthentication no"));
        assert!(sshd_conf(false).contains("PermitRootLogin no"));
    }
}
