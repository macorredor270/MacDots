//! Contexto del instalador: rutas, opciones, registro, comandos y huella.

use std::env;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, IsTerminal, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

pub const BINARIOS: [&str; 6] = [
    "fondo",
    "screenshot",
    "rofi-clipboard",
    "fmt-code",
    "claude-sessions",
    "bateria",
];

#[derive(Default)]
pub struct Options {
    pub simular: bool,
    pub visual: bool,
    pub opcionales: bool,
    pub solo: Option<String>,
    pub pantallas: bool,
}

impl Options {
    pub fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut o = Options::default();
        for a in args {
            match a.as_str() {
                "instalar" | "--instalar" => {}
                "--simular" | "-n" => o.simular = true,
                "-h" | "--help" | "ayuda" => {
                    print_help();
                    std::process::exit(0);
                }
                x => return Err(format!("orden desconocida: {x}")),
            }
        }
        Ok(o)
    }
}

pub struct Counts {
    pub ok: u32,
    pub avisos: u32,
    pub fallos: u32,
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
    pub gpu_vieja: bool,
    pub cpu_amd: bool,
    pub cpu_intel: bool,
    pub aur: bool,
    pub pendiente_reinicio: bool,
    pub hwmon: Option<String>,
    pub es_portatil: bool,
    pub perfil: PathBuf,
    pub perfil_guardado: bool,
    pub tiene_wifi: bool,
    pub tiene_bluetooth: bool,
    pub tiene_ssd: bool,
}

impl Ctx {
    pub fn new(opts: Options) -> Result<Self, String> {
        let repo = find_repo()?;
        let home = env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .ok_or_else(|| "no encuentro HOME".to_string())?;
        let stamp = Command::new("date")
            .arg("+%Y%m%d-%H%M%S")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_else(|| format!("{}", epoch()));
        let state = home.join(".local/state/dotfiles");
        let perfil = state.join("perfil");
        let guardado = fs::read_to_string(&perfil)
            .ok()
            .and_then(|s| match s.trim() {
                "portatil" => Some(true),
                "escritorio" => Some(false),
                _ => None,
            });
        let es_portatil = guardado.unwrap_or_else(tiene_bateria);
        let perfil_guardado = guardado.is_some();
        let hwmon = detect_hwmon();
        Ok(Self {
            opts,
            backup_dir: home.join(format!(".dotfiles-backup-{stamp}")),
            log: home.join(".dotfiles-install.log"),
            manifest: state.join("instalado"),
            applied: state.join("aplicado"),
            repo,
            home,
            stamp,
            counts: Counts {
                ok: 0,
                avisos: 0,
                fallos: 0,
            },
            do_paquetes: true,
            do_sistema: true,
            do_rendimiento: true,
            gpu_nvidia: false,
            gpu_amd: false,
            gpu_intel: false,
            gpu_vieja: false,
            cpu_amd: false,
            cpu_intel: false,
            aur: true,
            pendiente_reinicio: false,
            hwmon,
            es_portatil,
            perfil,
            perfil_guardado,
            tiene_wifi: false,
            tiene_bluetooth: false,
            tiene_ssd: true,
        })
    }

    pub fn do_pantallas(&self) -> bool {
        self.opts.pantallas || !self.home.join(".config/hypr/equipo.lua").exists()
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

    // ── mensajes ──────────────────────────────────────────────────────────
    fn color(&self) -> bool {
        std::io::stdout().is_terminal()
            && env::var_os("NO_COLOR").is_none()
            && env::var("TERM").map(|t| t != "dumb").unwrap_or(false)
    }

    pub fn say(&mut self, msg: &str) {
        println!("{msg}");
        self.log_line(msg);
    }

    pub fn nota(&mut self, msg: &str) {
        if self.color() {
            println!("  \x1b[2m{msg}\x1b[0m");
        } else {
            println!("  {msg}");
        }
    }

    pub fn fase(&mut self, nombre: &str) {
        self.log_line(&format!("\n== {nombre} =="));
        if self.color() {
            println!("\n\x1b[1;36m▌ {nombre}\x1b[0m");
        } else {
            println!("\n▌ {nombre}");
        }
    }

    pub fn ok(&mut self, msg: &str) {
        self.counts.ok += 1;
        if self.color() {
            println!("  \x1b[32mOK\x1b[0m     {msg}");
        } else {
            println!("  OK     {msg}");
        }
        self.log_line(&format!("  OK     {msg}"));
    }

    pub fn aviso(&mut self, msg: &str) {
        self.counts.avisos += 1;
        if self.color() {
            println!("  \x1b[33mAVISO\x1b[0m  {msg}");
        } else {
            println!("  AVISO  {msg}");
        }
        self.log_line(&format!("  AVISO  {msg}"));
    }

    pub fn fallo(&mut self, msg: &str) {
        self.counts.fallos += 1;
        if self.color() {
            println!("  \x1b[31mFALLO\x1b[0m  {msg}");
        } else {
            println!("  FALLO  {msg}");
        }
        self.log_line(&format!("  FALLO  {msg}"));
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
            println!("  [sim] {texto}");
            return true;
        }
        self.log_line(&format!("  $ {texto}"));
        if self.color() {
            println!("  \x1b[2m$ {texto}\x1b[0m");
        } else {
            println!("  $ {texto}");
        }
        let mut cmd = if sudo {
            let mut c = Command::new("sudo");
            c.arg(program);
            c.args(args);
            c
        } else {
            let mut c = Command::new(program);
            c.args(args);
            c
        };
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                self.aviso(&format!("no pude ejecutar {texto}: {e}"));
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
        }
        for h in hilos {
            let _ = h.join();
        }
        match child.wait() {
            Ok(estado) if estado.success() => true,
            Ok(_) => {
                self.aviso(&format!("falló: {texto}"));
                false
            }
            Err(e) => {
                self.aviso(&format!("no pude esperar a {texto}: {e}"));
                false
            }
        }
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
        if name == ".git" || name == "target" || name == ".ruff_cache" {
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

fn find_repo() -> Result<PathBuf, String> {
    if let Some(p) = env::var_os("MIKE_REPO") {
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
    Err("no encuentro el repositorio (config/hypr y packages/pacman.txt)".to_string())
}

pub fn tiene_bateria() -> bool {
    fs::read_dir("/sys/class/power_supply")
        .map(|rd| {
            rd.flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("BAT"))
        })
        .unwrap_or(false)
}

fn detect_hwmon() -> Option<String> {
    let base = "/sys/class/hwmon";
    let mut dirs: Vec<PathBuf> = fs::read_dir(base)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    dirs.sort();
    let cpu = ["k10temp", "coretemp", "zenpower", "cpu_thermal"];
    for d in dirs {
        let name = fs::read_to_string(d.join("name"))
            .unwrap_or_default()
            .trim()
            .to_string();
        if !cpu.contains(&name.as_str()) {
            continue;
        }
        let dev = fs::canonicalize(d.join("device")).ok()?;
        if dev.join("hwmon").is_dir() {
            return Some(dev.join("hwmon").to_string_lossy().to_string());
        }
    }
    None
}

pub fn which(program: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        let cand = dir.join(program);
        if let Ok(md) = fs::metadata(&cand) {
            if md.is_file() && md.permissions().mode() & 0o111 != 0 {
                return Some(cand);
            }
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
        fs::create_dir_all(dir).map_err(|e| format!("no pude crear {}: {e}", dir.display()))?;
    }
    fs::copy(from, to).map_err(|e| format!("no pude copiar {}: {e}", from.display()))?;
    if let Ok(md) = fs::metadata(from) {
        let _ = fs::set_permissions(to, fs::Permissions::from_mode(md.permissions().mode()));
    }
    Ok(())
}

pub fn print_help() {
    println!(
        "MAC · instalador para Arch / CachyOS + Hyprland\n\
\n\
  instalador          reconoce el equipo, actualiza e instala todo\n\
  --simular, -n       enseña lo que haría sin tocar nada\n\
\n\
Registro: ~/.dotfiles-install.log"
    );
}
