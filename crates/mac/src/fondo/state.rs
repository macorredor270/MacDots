//! Estado persistente del selector: carpetas, modo, subcarpetas y último fondo.
//!
//! Todo vive en `${XDG_STATE_HOME:-~/.local/state}/fondos/`. Las escrituras son
//! atómicas (archivo temporal + rename) y las que cambian el fondo se serializan
//! con un bloqueo de directorio para que dos pulsaciones rápidas no se pisen.

use std::env;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

/// Modo de ajuste de la imagen. Los nombres son los que usa el CLI y la interfaz.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Fill,
    Fit,
    Center,
}

impl Mode {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "rellenar" => Some(Self::Fill),
            "ajustar" => Some(Self::Fit),
            "centrar" => Some(Self::Center),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fill => "rellenar",
            Self::Fit => "ajustar",
            Self::Center => "centrar",
        }
    }

    /// Valor de `--resize` de awww.
    pub fn awww(self) -> &'static str {
        match self {
            Self::Fill => "crop",
            Self::Fit => "fit",
            Self::Center => "no",
        }
    }

    /// Valor de `-m` de swaybg.
    pub fn swaybg(self) -> &'static str {
        match self {
            Self::Fill => "fill",
            Self::Fit => "fit",
            Self::Center => "center",
        }
    }
}

pub struct State {
    pub home: PathBuf,
    pub dir: PathBuf,
    pub ui: PathBuf,
}

impl State {
    pub fn new() -> Result<Self, String> {
        let home = env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .ok_or_else(|| "no encuentro la variable HOME".to_string())?;
        let state_home = env::var_os("XDG_STATE_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/state"));
        let config_home = env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        Ok(Self {
            home,
            dir: state_home.join("fondos"),
            ui: config_home.join("quickshell/fondos"),
        })
    }

    /// Crea la carpeta de estado y los valores iniciales que falten.
    pub fn ensure(&self) -> Result<(), String> {
        fs::create_dir_all(&self.dir)
            .map_err(|e| format!("no pude crear {}: {e}", self.dir.display()))?;
        let _ = fs::create_dir_all(self.home.join("Pictures/wallpapers"));
        let _ = fs::create_dir_all(self.home.join("Pictures/wallpapers/samples"));

        let mut carpetas = self.folders();
        for carpeta in [
            self.home.join("Pictures/wallpapers"),
            self.home.join("Pictures/wallpapers/samples"),
        ] {
            let s = carpeta.to_string_lossy().to_string();
            if carpeta.is_dir() && !carpetas.iter().any(|c| c == &s) {
                carpetas.push(s);
            }
        }
        if carpetas != self.folders() {
            self.set_folders(&carpetas)?;
        } else if !self.dir.join("carpetas").is_file() {
            self.ensure_default(
                "carpetas",
                &format!("{}\n", self.home.join("Pictures/wallpapers").display()),
            )?;
        }

        self.ensure_default("modo", "rellenar\n")?;
        self.ensure_default("subcarpetas", "no\n")?;
        self.ensure_default("pantalla", "\n")?;
        Ok(())
    }

    /// Escribe un valor solo si el archivo no existe (nunca pisa lo del usuario).
    fn ensure_default(&self, name: &str, value: &str) -> Result<(), String> {
        let path = self.dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut f) => f
                .write_all(value.as_bytes())
                .and_then(|_| f.sync_all())
                .map_err(|e| format!("no pude escribir {}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
            Err(e) => Err(format!("no pude crear {}: {e}", path.display())),
        }
    }

    /// Primera línea de un archivo de estado, sin el salto final.
    pub fn get(&self, name: &str) -> Option<String> {
        let txt = fs::read_to_string(self.dir.join(name)).ok()?;
        let line = txt.lines().next()?.trim_end_matches('\r').to_string();
        if line.is_empty() {
            None
        } else {
            Some(line)
        }
    }

    pub fn set(&self, name: &str, value: &str) -> Result<(), String> {
        if name.is_empty() || name.contains('/') || name.starts_with('.') || value.contains('\n') {
            return Err(format!("valor no válido para {name}"));
        }
        self.atomic_write(name, value.as_bytes())
    }

    /// Lista de carpetas, una por línea. Se ignoran líneas vacías.
    pub fn folders(&self) -> Vec<String> {
        fs::read_to_string(self.dir.join("carpetas"))
            .map(|txt| {
                txt.lines()
                    .map(|l| l.trim_end_matches('\r').trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn set_folders(&self, folders: &[String]) -> Result<(), String> {
        let mut txt = String::new();
        for f in folders {
            if f.is_empty() || f.contains('\n') || f.contains('\r') {
                continue;
            }
            txt.push_str(f);
            txt.push('\n');
        }
        self.atomic_write("carpetas", txt.as_bytes())
    }

    pub fn mode(&self) -> Mode {
        self.get("modo")
            .and_then(|m| Mode::parse(&m))
            .unwrap_or(Mode::Fill)
    }

    pub fn subfolders(&self) -> bool {
        self.get("subcarpetas").as_deref() == Some("si")
    }

    pub fn actual(&self) -> Option<PathBuf> {
        self.get("actual").map(PathBuf::from)
    }

    /// Bloqueo exclusivo para las operaciones que cambian el estado o el fondo.
    /// Si otra instancia murió sin soltarlo, se recupera tras 30 segundos.
    pub fn lock(&self) -> Result<StateLock, String> {
        let dir = self.dir.join(".lock");
        let start = Instant::now();
        loop {
            match DirBuilder::new().create(&dir) {
                Ok(()) => return Ok(StateLock { dir }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if is_stale(&dir) {
                        let _ = fs::remove_dir_all(&dir);
                        continue;
                    }
                    if start.elapsed() >= Duration::from_secs(5) {
                        return Err("otra instancia está cambiando el fondo; inténtalo otra vez"
                            .to_string());
                    }
                    thread::sleep(Duration::from_millis(50));
                }
                Err(e) => return Err(format!("no pude bloquear {}: {e}", dir.display())),
            }
        }
    }

    fn atomic_write(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let path = self.dir.join(name);
        let tmp = self.dir.join(format!(".{name}.tmp.{}", std::process::id()));
        let result = (|| -> std::io::Result<()> {
            let mut f = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
            drop(f);
            fs::rename(&tmp, &path)
        })();
        if let Err(e) = result {
            let _ = fs::remove_file(&tmp);
            return Err(format!("no pude guardar {}: {e}", path.display()));
        }
        Ok(())
    }
}

fn is_stale(dir: &std::path::Path) -> bool {
    fs::metadata(dir)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .map(|d| d > Duration::from_secs(30))
        .unwrap_or(false)
}

pub struct StateLock {
    dir: PathBuf,
}

impl Drop for StateLock {
    fn drop(&mut self) {
        let _ = fs::remove_dir(&self.dir);
    }
}
