//! Contexto del instalador: rutas, opciones, registro, comandos y huella.

use std::collections::VecDeque;
use std::env;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, IsTerminal, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::diagnosis::{Informe, reconocer};
use crate::frase;
use crate::language::{Frase, tr};
use crate::phases::packages::RamaNvidia;

pub const BINARIOS: [&str; 8] = [
    "fondo",
    "screenshot",
    "rofi-clipboard",
    "fmt-code",
    "claude-sessions",
    "claude-home",
    "claude-statusline",
    "agents",
];

pub const FASES: [&str; 16] = [
    "perfil",
    "plataforma",
    "copia",
    "conflictos",
    "paquetes",
    "enlaces",
    "equipo",
    "shell",
    "servicios",
    "tema",
    "sistema",
    "estabilidad",
    "seguridad",
    "arranque",
    "login",
    "verificar",
];

#[derive(Default)]
pub struct Options {
    pub simular: bool,
    pub si: bool,
    pub sin_paquetes: bool,
    pub sin_sistema: bool,
    pub sin_rendimiento: bool,
    pub visual: bool,
    pub opcionales: bool,
    pub solo: Option<String>,
    pub pantallas: bool,
    pub claude: bool,
    pub mantener_kde: bool,
    pub idioma: Option<&'static str>,
}

impl Options {
    pub fn parse(args: impl Iterator<Item = String>) -> Result<Self, Frase> {
        let mut o = Options::default();
        let mut iter = args.peekable();
        while let Some(a) = iter.next() {
            match a.as_str() {
                // Instalar y actualizar aplican lo mismo: todo es repetible.
                "instalar" | "--instalar" | "actualizar" | "--actualizar" | "-u" => {}
                "--simular" | "-n" => o.simular = true,
                "--si" | "-y" | "--yes" => o.si = true,
                "--sin-paquetes" => o.sin_paquetes = true,
                "--sin-sistema" => o.sin_sistema = true,
                "--sin-rendimiento" => o.sin_rendimiento = true,
                "--pantallas" => o.pantallas = true,
                "--claude" => o.claude = true,
                "--mantener-kde" => o.mantener_kde = true,
                s if s.starts_with("--idioma=") => {
                    let id = s.trim_start_matches("--idioma=");
                    o.idioma = Some(crate::language::conocido(id).ok_or_else(|| {
                        frase!(
                            "idioma desconocido: {id} (usa uno de: {lista})",
                            id,
                            lista = crate::language::IDIOMAS.join(", ")
                        )
                    })?);
                }
                "--solo" => {
                    let fase = iter
                        .next()
                        .ok_or_else(|| frase!("falta el nombre de fase tras --solo"))?;
                    o.solo = Some(fase);
                }
                s if s.starts_with("--solo=") => {
                    let fase = s.trim_start_matches("--solo=").to_string();
                    if fase.is_empty() {
                        return Err(frase!("falta el nombre de fase tras --solo"));
                    }
                    o.solo = Some(fase);
                }
                "-h" | "--help" | "ayuda" => {
                    print_help();
                    std::process::exit(0);
                }
                x => return Err(frase!("orden desconocida: {x} (usa --help)", x)),
            }
        }
        if let Some(fase) = o.solo.as_deref()
            && !FASES.contains(&fase)
        {
            return Err(frase!(
                "fase desconocida: {fase} (usa una de: {lista})",
                fase,
                lista = FASES.join(", ")
            ));
        }
        Ok(o)
    }
}

pub struct Counts {
    pub ok: u32,
    pub avisos: u32,
    pub fallos: u32,
}

/// Botón de actualizar sin forma de pedir la contraseña: solo lo de usuario.
pub fn solo_barra() -> bool {
    con_interfaz() && std::env::var_os("MACDOTS_SISTEMA").is_none()
}

/// Lo lanza el botón de actualizar de la barra, que lee lo que se escribe.
pub fn con_interfaz() -> bool {
    std::env::var_os("MACDOTS_GUI").is_some()
}

/// `sudo`, pidiendo la contraseña con `SUDO_ASKPASS` si lo hay.
pub fn orden_sudo() -> Command {
    let mut c = Command::new("sudo");
    if std::env::var_os("SUDO_ASKPASS").is_some() {
        c.arg("-A");
    }
    c
}

/// Descargar y compilar dura más que el permiso de `sudo`: sin renovarlo, a mitad volvería a
/// pedir la contraseña y, si no hay nadie delante, fallaría el resto.
pub fn mantener_sudo() {
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(50));
            let renovado = Command::new("sudo")
                .args(["-n", "-v"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success());
            if !renovado {
                return;
            }
        }
    });
}

fn fallo_de_red(salida: &str) -> bool {
    let s = salida.to_lowercase();
    [
        "failed retrieving",
        "failed to retrieve",
        "failed to synchronize",
        "could not resolve",
        "timed out",
        "too slow",
        "connection reset",
        "returned error: ",
    ]
    .iter()
    .any(|pista| s.contains(pista))
}

pub struct Ctx {
    pub opts: Options,
    pub repo: PathBuf,
    pub home: PathBuf,
    pub stamp: String,
    pub backup_dir: PathBuf,
    pub log: PathBuf,
    pub manifest: PathBuf,
    pub applied: PathBuf,
    pub counts: Counts,
    pub do_paquetes: bool,
    pub do_sistema: bool,
    pub do_rendimiento: bool,
    pub gpu_nvidia: bool,
    pub gpu_amd: bool,
    pub gpu_intel: bool,
    pub gpu_hibrida: bool,
    pub rama_nvidia: Option<RamaNvidia>,
    pub cpu_amd: bool,
    pub cpu_intel: bool,
    pub aur: bool,
    pub pendiente_reinicio: bool,
    pub compilacion_fallida: bool,
    pub informe: Informe,
    /// Salida de la última orden que falló, para saber por qué.
    ultima_salida: String,
    pub es_portatil: bool,
    pub consola: Option<&'static str>,
    pub usb: Option<crate::hardware::platform::Usb>,
    /// Sección en curso: con ella se anotan los fallos.
    fase_actual: String,
    estado_fallos: PathBuf,
    pub es_surface: bool,
    pub es_vm: bool,
    pub vm_tipo: Option<String>,
    pub perfil: PathBuf,
    pub perfil_guardado: bool,
    pub tiene_wifi: bool,
    pub tiene_bluetooth: bool,
    pub tiene_ssd: bool,
    pub inicio: Instant,
    /// La copia previa a quitar KDE (tar, sistema, paquetes) terminó bien.
    pub kde_copia_ok: bool,
    /// Paquetes de KDE que guardó la copia (los que quitará la fase «kde»).
    pub kde_paquetes: Vec<String>,
}

impl Ctx {
    pub fn new(opts: Options) -> Result<Self, Frase> {
        let repo = find_repo()?;
        let home = env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .ok_or_else(|| frase!("no encuentro HOME"))?;
        let stamp = Command::new("date")
            .arg("+%Y%m%d-%H%M%S")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_else(|| format!("{}", epoch()));
        let state = home.join(".local/state/dotfiles");
        let perfil = state.join("profile");
        let guardado = fs::read_to_string(&perfil)
            .or_else(|_| fs::read_to_string(state.join("perfil")))
            .ok()
            .and_then(|s| match s.trim() {
                "portatil" => Some(true),
                "escritorio" => Some(false),
                _ => None,
            });
        let es_portatil = guardado.unwrap_or_else(tiene_bateria);
        let es_surface = detectar_surface();
        let vm_tipo = detectar_vm_tipo();
        let es_vm = vm_tipo.is_some();
        let perfil_guardado = guardado.is_some();
        let do_paquetes = !opts.sin_paquetes;
        let do_sistema = !opts.sin_sistema;
        let do_rendimiento = !opts.sin_rendimiento && do_sistema;
        Ok(Self {
            consola: crate::hardware::platform::consola(),
            usb: crate::hardware::platform::usb(),
            fase_actual: String::new(),
            estado_fallos: home.join(".local/state/macdots/install.tsv"),
            opts,
            backup_dir: home.join(format!(".dotfiles-backup-{stamp}")),
            log: home.join(".dotfiles-install.log"),
            manifest: state.join("installed"),
            applied: state.join("applied"),
            repo,
            home,
            stamp,
            counts: Counts {
                ok: 0,
                avisos: 0,
                fallos: 0,
            },
            do_paquetes,
            do_sistema,
            do_rendimiento,
            gpu_nvidia: false,
            gpu_amd: false,
            gpu_intel: false,
            gpu_hibrida: false,
            rama_nvidia: None,
            cpu_amd: false,
            cpu_intel: false,
            aur: true,
            pendiente_reinicio: false,
            compilacion_fallida: false,
            informe: Informe::default(),
            ultima_salida: String::new(),
            es_portatil,
            es_surface,
            es_vm,
            vm_tipo,
            perfil,
            perfil_guardado,
            tiene_wifi: false,
            tiene_bluetooth: false,
            tiene_ssd: true,
            inicio: Instant::now(),
            kde_copia_ok: false,
            kde_paquetes: Vec::new(),
        })
    }

    pub fn do_pantallas(&self) -> bool {
        self.opts.pantallas || !self.home.join(".config/hypr/machine.lua").exists()
    }

    pub fn quiere(&self, fase: &str) -> bool {
        self.opts.solo.as_deref().is_none_or(|s| s == fase)
    }

    pub fn es_arch(&self) -> bool {
        let txt = fs::read_to_string("/etc/os-release").unwrap_or_default();
        let mut id = String::new();
        let mut like = String::new();
        for line in txt.lines() {
            if let Some(v) = line.strip_prefix("ID=") {
                id = v.trim_matches('"').to_string();
            }
            if let Some(v) = line.strip_prefix("ID_LIKE=") {
                like = v.trim_matches('"').to_string();
            }
        }
        id == "arch" || id == "cachyos" || like.contains("arch")
    }

    pub fn pretty_os(&self) -> String {
        let txt = fs::read_to_string("/etc/os-release").unwrap_or_default();
        txt.lines()
            .find_map(|l| l.strip_prefix("PRETTY_NAME="))
            .map(|v| v.trim_matches('"').to_string())
            .unwrap_or_else(|| "distro desconocida".to_string())
    }

    pub fn firma(&self) -> String {
        let p = if self.do_paquetes { 1 } else { 0 };
        let s = if self.do_sistema { 1 } else { 0 };
        format!(
            "P{p} S{s} R{} E1 A{} V{} O{}",
            if self.do_rendimiento { 1 } else { 0 },
            if self.aur { 1 } else { 0 },
            if self.opts.visual { 1 } else { 0 },
            if self.opts.opcionales { 1 } else { 0 }
        )
    }

    // ── mensajes (estética monocroma Vercel/Geist) ────────────────────────
    pub fn color(&self) -> bool {
        std::io::stdout().is_terminal()
            && env::var_os("NO_COLOR").is_none()
            && env::var("TERM").map(|t| t != "dumb").unwrap_or(false)
    }

    pub fn utf8(&self) -> bool {
        if matches!(env::var("TERM").as_deref(), Ok("linux" | "dumb")) {
            return false;
        }
        let lc = env::var("LC_ALL")
            .or_else(|_| env::var("LC_CTYPE"))
            .or_else(|_| env::var("LANG"))
            .unwrap_or_default()
            .to_lowercase();
        lc.contains("utf-8") || lc.contains("utf8")
    }

    pub fn systemd_activo(&self) -> bool {
        Path::new("/run/systemd/system").is_dir()
    }

    /// La marca de cada línea. El actualizador de la barra lee las españolas.
    fn marca(&self, es: &str) -> String {
        let propia = if con_interfaz() { es.into() } else { tr(es) };
        let hueco = 7usize
            .saturating_sub(crate::language::ancho(&propia))
            .max(1);
        propia + &" ".repeat(hueco)
    }

    pub fn say(&mut self, msg: impl Into<Frase>) {
        let msg = msg.into().vista;
        let out = if self.utf8() {
            msg
        } else {
            msg.replace(['▌', '◆'], ">")
                .replace('·', "-")
                .replace('→', "->")
        };
        if self.color() && self.utf8() {
            if out.trim().is_empty() {
                println!();
            } else {
                println!(
                    "  \x1b[38;5;239m│\x1b[0m  \x1b[38;5;250m{}\x1b[0m",
                    out.trim_start()
                );
            }
        } else {
            println!("{out}");
        }
        self.log_line(&out);
    }

    pub fn nota(&mut self, msg: impl Into<Frase>) {
        let msg = msg.into();
        self.log_line(&format!("  · {msg}"));
        if self.color() && self.utf8() {
            println!("  \x1b[38;5;239m│\x1b[0m  \x1b[38;5;243m· {msg}\x1b[0m");
        } else if self.color() {
            println!("  \x1b[90m- {msg}\x1b[0m");
        } else {
            println!("  - {msg}");
        }
    }

    /// Quita de la lista de fallos los de una sección que se va a repetir.
    fn olvidar_fallos(&self, fase: &str) {
        // El actualizador de la barra salta los pasos de sistema: no los da por buenos.
        if self.opts.simular || solo_barra() {
            return;
        }
        let Ok(actual) = fs::read_to_string(&self.estado_fallos) else {
            return;
        };
        let resto: String = actual
            .lines()
            .filter(|l| l.split_once('\t').is_none_or(|(f, _)| f != fase))
            .map(|l| format!("{l}\n"))
            .collect();
        let _ = fs::write(&self.estado_fallos, resto);
    }

    fn guardar_fallo(&self, msg: &Frase) {
        if self.opts.simular {
            return;
        }
        if let Some(dir) = self.estado_fallos.parent() {
            let _ = fs::create_dir_all(dir);
        }
        // La fase va también en español: con ella se busca y se cuentan los fallos.
        let linea = format!(
            "{}\t{}: {}",
            self.fase_actual,
            tr(&self.fase_actual),
            msg.vista.replace(['\n', '\t'], " ")
        );
        let actual = fs::read_to_string(&self.estado_fallos).unwrap_or_default();
        if !actual.lines().any(|l| l == linea) {
            let _ = fs::write(&self.estado_fallos, format!("{actual}{linea}\n"));
        }
    }

    /// Algo que se queda sin instalar sin ser un error: aviso y queda anotado.
    pub fn pendiente(&mut self, msg: impl Into<Frase>) {
        let msg = msg.into();
        self.pintar_aviso(&msg);
        self.guardar_fallo(&msg);
    }

    pub fn fase(&mut self, nombre: &str) {
        self.fase_actual = nombre.to_string();
        self.olvidar_fallos(nombre);
        let nombre = tr(nombre);
        self.log_line(&format!("\n== {nombre} =="));
        if self.color() && self.utf8() {
            let line_len = 46usize.saturating_sub(crate::language::ancho(&nombre));
            let rule = "─".repeat(line_len.max(4));
            println!(
                "\n  \x1b[38;5;239m╭─\x1b[0m \x1b[1;38;5;255m{nombre}\x1b[0m \x1b[38;5;239m{rule}\x1b[0m"
            );
        } else if self.color() {
            println!("\n\x1b[90m----------------------------------------------------\x1b[0m");
            println!("\x1b[1;97m> {nombre}\x1b[0m");
        } else if self.utf8() {
            println!("\n◆ {nombre}");
        } else {
            println!("\n> {nombre}");
        }
    }

    pub fn ok(&mut self, msg: impl Into<Frase>) {
        let msg = msg.into();
        let marca = self.marca("OK");
        self.counts.ok += 1;
        if self.color() && self.utf8() {
            println!(
                "  \x1b[38;5;239m│\x1b[0m  \x1b[38;5;114m✓\x1b[0m  \x1b[38;5;252m{msg}\x1b[0m"
            );
        } else if self.color() {
            println!("  \x1b[32m{marca}\x1b[0m{msg}");
        } else {
            println!("  {marca}{msg}");
        }
        self.log_line(&format!("  {marca}{msg}"));
    }

    pub fn aviso(&mut self, msg: impl Into<Frase>) {
        self.pintar_aviso(&msg.into());
    }

    fn pintar_aviso(&mut self, msg: &Frase) {
        let marca = self.marca("AVISO");
        self.counts.avisos += 1;
        if self.color() && self.utf8() {
            println!(
                "  \x1b[38;5;239m│\x1b[0m  \x1b[38;5;221m!\x1b[0m  \x1b[38;5;221m{msg}\x1b[0m"
            );
        } else if self.color() {
            println!("  \x1b[33m{marca}\x1b[0m{msg}");
        } else {
            println!("  {marca}{msg}");
        }
        self.log_line(&format!("  {marca}{msg}"));
    }

    pub fn fallo(&mut self, msg: impl Into<Frase>) {
        let msg = msg.into();
        let marca = self.marca("FALLO");
        self.counts.fallos += 1;
        if self.color() && self.utf8() {
            println!(
                "  \x1b[38;5;239m│\x1b[0m  \x1b[38;5;203m×\x1b[0m  \x1b[38;5;203m{msg}\x1b[0m"
            );
        } else if self.color() {
            println!("  \x1b[31m{marca}\x1b[0m{msg}");
        } else {
            println!("  {marca}{msg}");
        }
        self.log_line(&format!("  {marca}{msg}"));
        self.guardar_fallo(&msg);
        let salida = std::mem::take(&mut self.ultima_salida);
        if let Some(causa) = self.informe.anotar(&msg, &salida, true) {
            self.nota(frase!("por qué: {causa}", causa = tr(causa)));
        }
    }

    pub fn log_line(&self, msg: &str) {
        if let Some(dir) = self.log.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.log) {
            let _ = writeln!(f, "{msg}");
        }
    }

    // ── comandos ──────────────────────────────────────────────────────────
    pub fn run(&mut self, program: &str, args: &[&str], sudo: bool) -> bool {
        let mut completo: Vec<OsString> = Vec::new();
        if sudo {
            completo.push("sudo".into());
        }
        completo.push(program.into());
        completo.extend(args.iter().map(OsString::from));
        let texto = completo
            .iter()
            .map(|a| a.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");

        if self.opts.simular {
            if self.color() && self.utf8() {
                println!("  \x1b[38;5;239m│\x1b[0m  \x1b[38;5;242m[sim] {texto}\x1b[0m");
            } else {
                println!("  [sim] {texto}");
            }
            return true;
        }
        self.log_line(&format!("  $ {texto}"));
        if self.color() && self.utf8() {
            println!("  \x1b[38;5;239m│\x1b[0m  \x1b[38;5;242m$ {texto}\x1b[0m");
        } else if self.color() {
            println!("  \x1b[2m$ {texto}\x1b[0m");
        } else {
            println!("  $ {texto}");
        }
        let mut cmd = if sudo {
            let mut c = orden_sudo();
            c.arg(program);
            c.args(args);
            c
        } else {
            let mut c = Command::new(program);
            c.args(args);
            c
        };
        // Mensajes en inglés: así el diagnóstico los reconoce en cualquier idioma.
        cmd.env("LC_ALL", "C.UTF-8").env("LANGUAGE", "C");
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        self.ultima_salida.clear();
        let mut cola: VecDeque<String> = VecDeque::new();
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                self.ultima_salida = e.to_string();
                self.fallo_de_orden(frase!("no pude ejecutar {texto}: {e}", texto, e));
                return false;
            }
        };
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let mut hilos = Vec::new();
        if let Some(out) = child.stdout.take() {
            hilos.push(leer_pipe(out, tx.clone()));
        }
        if let Some(err) = child.stderr.take() {
            hilos.push(leer_pipe(err, tx.clone()));
        }
        drop(tx);
        for linea in rx {
            println!("{linea}");
            self.log_line(&linea);
            if cola.len() == 60 {
                cola.pop_front();
            }
            cola.push_back(linea);
        }
        for h in hilos {
            let _ = h.join();
        }
        match child.wait() {
            Ok(estado) if estado.success() => true,
            Ok(_) => {
                self.ultima_salida = Vec::from(cola).join("\n");
                self.fallo_de_orden(frase!("falló: {texto}", texto));
                false
            }
            Err(e) => {
                self.aviso(frase!("no pude esperar a {texto}: {e}", texto, e));
                false
            }
        }
    }

    /// `pacman` como root. Un espejo que falla un momento no obliga a repetir la instalación.
    pub fn pacman(&mut self, args: &[&str]) -> bool {
        for intento in 1..=3 {
            if self.run("pacman", args, true) {
                return true;
            }
            if intento == 3 || !fallo_de_red(&self.ultima_salida) {
                break;
            }
            let caducado = self.ultima_salida.contains("404");
            self.nota(frase!(
                "falló la descarga: lo intento otra vez ({n} de 3)",
                n = intento + 1
            ));
            std::thread::sleep(std::time::Duration::from_secs(4 * intento));
            // La lista de paquetes es más vieja que el espejo.
            if caducado && !args.contains(&"-Syy") {
                let _ = self.run("pacman", &["-Syy", "--noconfirm"], true);
            }
        }
        false
    }

    /// Una orden que falla es un aviso; quien la pidió decide si es un fallo.
    fn fallo_de_orden(&mut self, msg: impl Into<Frase>) {
        let msg = msg.into();
        self.pintar_aviso(&msg);
        let salida = self.ultima_salida.clone();
        if let Some(causa) = self.informe.anotar(&msg, &salida, false) {
            self.nota(frase!("por qué: {causa}", causa = tr(causa)));
        }
    }

    /// El último error afecta a todo lo que venga detrás (red, disco, sudo...).
    pub fn fallo_sistemico(&self) -> bool {
        reconocer(&self.ultima_salida).is_some_and(|d| d.sistemico)
    }

    /// Lista final de problemas con su causa y su arreglo.
    pub fn mostrar_informe(&mut self) {
        let lineas = self.informe.lineas();
        if lineas.is_empty() {
            return;
        }
        let titulo = tr("Qué pasó y cómo arreglarlo");
        println!("\n  {titulo}");
        self.log_line(&format!("\n== {titulo} =="));
        for l in lineas {
            println!("  {l}");
            self.log_line(&l);
        }
        println!(
            "{}",
            tr("\n  Cuando lo arregles, vuelve a ejecutar ./install.sh (es seguro repetirlo).")
        );
    }

    // ── enlaces y estado ──────────────────────────────────────────────────
    pub fn apuntar(&mut self, path: &Path) {
        if self.opts.simular {
            return;
        }
        let line = path.to_string_lossy().to_string();
        let actual = fs::read_to_string(&self.manifest).unwrap_or_default();
        if actual.lines().any(|l| l == line) {
            return;
        }
        if let Some(dir) = self.manifest.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(mut f) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.manifest)
        {
            let _ = writeln!(f, "{line}");
        }
    }

    pub fn marcar_aplicado(&mut self) {
        if self.opts.simular {
            return;
        }
        let fecha = Command::new("date")
            .arg("+%F %T")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let txt = format!(
            "{}\n{}\n{}\n{}\n",
            self.repo.to_string_lossy(),
            self.huella(),
            fecha,
            self.firma()
        );
        if let Some(dir) = self.applied.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(&self.applied, txt);
    }

    /// Huella estable del repo: rutas, tamaño y fecha. Excluye .git y target.
    pub fn huella(&self) -> String {
        let mut items = Vec::new();
        walk_huella(&self.repo, &self.repo, &mut items);
        items.sort();
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for line in items {
            for b in line.as_bytes() {
                hash ^= *b as u64;
                hash = hash.wrapping_mul(0x100_0000_01b3);
            }
        }
        format!("{hash:016x}")
    }
}

fn walk_huella(base: &Path, dir: &Path, out: &mut Vec<String>) {
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name == ".git"
            || name == "target"
            || name == "node_modules"
            || name == "@girs"
            || name == ".ruff_cache"
        {
            continue;
        }
        if p.is_dir() {
            walk_huella(base, &p, out);
        } else if p.is_file() {
            let md = match fs::metadata(&p) {
                Ok(m) => m,
                Err(_) => continue,
            };
            let mtime = md
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy();
            out.push(format!("{rel}\t{}\t{mtime}", md.len()));
        }
    }
}

pub fn find_repo() -> Result<PathBuf, Frase> {
    if let Some(p) = env::var_os("MACDOTS_REPO") {
        return Ok(PathBuf::from(p));
    }
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = env::current_exe() {
        cands.extend(exe.ancestors().skip(1).map(Path::to_path_buf));
    }
    if let Ok(cwd) = env::current_dir() {
        cands.extend(cwd.ancestors().map(Path::to_path_buf));
    }
    for p in cands {
        if p.join("config/hypr").is_dir() && p.join("packages/pacman.txt").is_file() {
            return Ok(p);
        }
    }
    Err(frase!(
        "no encuentro el repositorio (config/hypr y packages/pacman.txt)"
    ))
}

pub fn tiene_bateria() -> bool {
    fs::read_dir("/sys/class/power_supply")
        .map(|rd| {
            rd.flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("BAT"))
        })
        .unwrap_or(false)
}

pub fn detectar_surface() -> bool {
    let vendor = fs::read_to_string("/sys/class/dmi/id/sys_vendor")
        .unwrap_or_default()
        .to_lowercase();
    let product = fs::read_to_string("/sys/class/dmi/id/product_name")
        .unwrap_or_default()
        .to_lowercase();
    vendor.contains("microsoft") && product.contains("surface")
}

pub fn detectar_vm_tipo() -> Option<String> {
    if let Ok(out) = Command::new("systemd-detect-virt").arg("--vm").output()
        && out.status.success()
    {
        let v = String::from_utf8_lossy(&out.stdout).trim().to_lowercase();
        if !v.is_empty() && v != "none" {
            return Some(v);
        }
    }
    let dmi = fs::read_to_string("/sys/class/dmi/id/product_name")
        .unwrap_or_default()
        .to_lowercase();
    for (needle, name) in [
        ("qemu", "qemu"),
        ("kvm", "kvm"),
        ("virtualbox", "oracle"),
        ("vmware", "vmware"),
        ("bochs", "qemu"),
        ("hyper-v", "microsoft"),
    ] {
        if dmi.contains(needle) {
            return Some(name.to_string());
        }
    }
    None
}

pub fn multilib_activo() -> bool {
    fs::read_to_string("/etc/pacman.conf")
        .map(|txt| {
            txt.lines()
                .map(str::trim)
                .any(|l| l == "[multilib]" && !l.starts_with('#'))
        })
        .unwrap_or(false)
}

pub fn which(program: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let cand = dir.join(program);
        if let Ok(md) = fs::metadata(&cand)
            && md.is_file()
            && md.permissions().mode() & 0o111 != 0
        {
            return Some(cand);
        }
    }
    None
}

pub fn command_ok(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// The kernel was updated and the running one has no modules left until the reboot.
pub fn falta_reiniciar() -> bool {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .is_ok_and(|v| !Path::new("/usr/lib/modules").join(v.trim()).is_dir())
}

fn leer_pipe<R: std::io::Read + Send + 'static>(
    pipe: R,
    tx: std::sync::mpsc::Sender<String>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        for linea in std::io::BufReader::new(pipe).lines().map_while(Result::ok) {
            if tx.send(linea).is_err() {
                break;
            }
        }
    })
}

pub fn epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn copiar_con_permisos(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)
            .map_err(|e| frase!("no pude crear {ruta}: {e}", ruta = dir.display(), e).vista)?;
    }
    fs::copy(from, to)
        .map_err(|e| frase!("no pude copiar {ruta}: {e}", ruta = from.display(), e).vista)?;
    if let Ok(md) = fs::metadata(from) {
        let _ = fs::set_permissions(to, fs::Permissions::from_mode(md.permissions().mode()));
    }
    Ok(())
}

pub fn print_help() {
    let opciones = [
        (
            "./install.sh",
            tr("instala todo (repetirlo repara lo que falte)"),
        ),
        ("./update.sh", tr("baja la última versión y la aplica")),
        (
            "--mantener-kde",
            tr(
                "con KDE Plasma instalado, no quita sus paquetes (por defecto se sustituye por Hyprland, con copia antes)",
            ),
        ),
        ("--idioma=XX", crate::language::IDIOMAS.join(" ")),
    ];
    println!("MacDots\n");
    for (orden, que) in opciones {
        println!("  {orden:<16} {que}");
    }
    println!(
        "{}",
        tr("\nDespués de instalar puedes escribir «instalar» o «actualizar» en cualquier carpeta.")
    );
}

#[cfg(test)]
mod tests {
    use super::Options;

    #[test]
    fn parsea_flags_completos() {
        let args = [
            "--simular",
            "-y",
            "--sin-paquetes",
            "--sin-rendimiento",
            "--solo=enlaces",
            "--pantallas",
        ]
        .into_iter()
        .map(String::from);
        let o = Options::parse(args).expect("parse válido");
        assert!(o.simular);
        assert!(o.si);
        assert!(o.sin_paquetes);
        assert!(o.sin_rendimiento);
        assert!(!o.sin_sistema);
        assert!(o.pantallas);
        assert_eq!(o.solo.as_deref(), Some("enlaces"));
    }

    #[test]
    fn rechaza_solo_vacio() {
        let args = ["--solo="].into_iter().map(String::from);
        assert!(Options::parse(args).is_err());
    }
}
