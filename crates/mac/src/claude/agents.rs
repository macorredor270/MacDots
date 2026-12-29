//! Every agent the chat can run: Claude Code, Freebuff and the ones in the public ACP registry.
//! Accounts belong to each agent: it signs in by itself and nothing is read or kept here.

use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::Value;

use super::text::limpio;
use crate::util;

pub const CLAUDE: &str = "claude";
pub const FREEBUFF: &str = "freebuff";

const REGISTRO: &str = "https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json";

/// (id, short name, `r;g;b` of its logo, programs that may already be installed), in the order shown.
pub const CONOCIDOS: [(&str, &str, &str, &[&str]); 18] = [
    (CLAUDE, "Claude", "217;119;87", &["claude"]),
    ("codex-acp", "Codex", "94;200;168", &["codex-acp"]),
    ("grok-build", "Grok", "237;237;237", &["grok"]),
    ("opencode", "OpenCode", "250;178;131", &["opencode"]),
    ("github-copilot-cli", "Copilot", "178;138;250", &["copilot"]),
    (
        "antigravity-acp",
        "Antigravity",
        "110;168;254",
        &["agy", "antigravity"],
    ),
    (FREEBUFF, "Freebuff", "150;210;90", &["freebuff"]),
    ("kilo", "Kilo", "240;214;90", &["kilo"]),
    ("gemini", "Gemini", "138;180;248", &["gemini"]),
    ("cursor", "Cursor", "237;237;237", &["cursor-agent"]),
    ("kimi-code", "Kimi", "120;150;255", &[]),
    ("qwen-code", "Qwen", "150;120;250", &["qwen"]),
    ("mistral-vibe", "Mistral", "250;140;60", &["vibe-acp"]),
    ("goose", "Goose", "200;200;170", &["goose"]),
    ("auggie", "Auggie", "120;210;150", &["auggie"]),
    ("factory-droid", "Droid", "240;130;90", &["droid"]),
    ("cline", "Cline", "160;150;240", &["cline"]),
    ("qoder", "Qoder", "110;220;190", &["qodercli"]),
];

/// Entries of the registry that repeat another one.
const REPETIDOS: [&str; 3] = ["claude-acp", "opencode-v2", "kimi"];

#[derive(Clone, Debug, PartialEq)]
pub enum Origen {
    /// already on this machine
    Listo,
    /// npx or uvx fetch it the first time it runs
    Paquete(String),
    /// an archive to download: address and published checksum
    Archivo(String, Option<String>),
    /// it cannot run here, and why
    Falta(String),
}

#[derive(Clone, Debug)]
pub struct Agente {
    pub id: String,
    pub nombre: String,
    /// what starts it, without the arguments that make it speak ACP
    pub programa: Vec<String>,
    pub args: Vec<String>,
    pub origen: Origen,
    pub version: String,
}

impl Agente {
    fn propio(id: &str) -> Self {
        let programa = buscar(id);
        Agente {
            id: id.into(),
            nombre: nombre(id).into(),
            origen: match &programa {
                Some(_) => Origen::Listo,
                None => Origen::Falta(format!("no encuentro el programa {id}")),
            },
            programa: programa.into_iter().collect(),
            args: vec![],
            version: String::new(),
        }
    }

    pub fn es_claude(&self) -> bool {
        self.id == CLAUDE
    }

    /// Whether it can start without asking anything first.
    pub fn listo(&self) -> bool {
        match self.origen {
            Origen::Listo => true,
            Origen::Paquete(_) => super::prefs::aprobado(&self.id),
            _ => false,
        }
    }

    pub fn orden(&self) -> Vec<String> {
        self.programa.iter().chain(&self.args).cloned().collect()
    }
}

/// The name shown for an agent, also when the registry is not at hand.
pub fn nombre(id: &str) -> &str {
    CONOCIDOS.iter().find(|c| c.0 == id).map_or(id, |c| c.1)
}

pub fn tinte(id: &str) -> &'static str {
    let c = CONOCIDOS.iter().find(|c| c.0 == id);
    c.map_or("200;200;206", |c| c.2)
}

pub fn destacado(id: &str) -> Option<usize> {
    CONOCIDOS.iter().position(|c| c.0 == id)
}

/// A program in PATH or in the folders the installers of these agents use.
fn buscar(programa: &str) -> Option<String> {
    let casa = util::home().ok()?;
    util::which(programa)
        .or_else(|| {
            [".local/bin", ".opencode/bin", ".kilo/bin", ".bun/bin"]
                .iter()
                .map(|d| casa.join(d).join(programa))
                .find(|p| p.is_file())
        })
        .map(|p| p.to_string_lossy().into_owned())
}

fn copia() -> Option<PathBuf> {
    Some(util::home().ok()?.join(".cache/mac/acp-registry.json"))
}

/// Downloads the registry when the copy is missing or a day old.
pub fn refrescar() -> Result<(), String> {
    let copia = copia().ok_or("no encuentro la carpeta personal")?;
    let reciente = copia
        .metadata()
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().unwrap_or_default() < Duration::from_secs(86_400));
    if reciente {
        return Ok(());
    }
    let r = util::output("curl", &["-fsSL", "--max-time", "10", REGISTRO])?;
    if !r.status.success() {
        return Err("no se pudo descargar la lista de agentes".into());
    }
    let v: Value = serde_json::from_slice(&r.stdout).map_err(|e| e.to_string())?;
    if !v["agents"].is_array() {
        return Err("la lista de agentes no tiene el formato esperado".into());
    }
    if let Some(d) = copia.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let tmp = copia.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, &r.stdout)
        .and_then(|_| std::fs::rename(&tmp, &copia))
        .map_err(|e| e.to_string())
}

pub fn hay_registro() -> bool {
    copia().is_some_and(|c| c.is_file())
}

fn registro() -> Value {
    copia()
        .and_then(|c| std::fs::read_to_string(c).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// (id, address of its logo) for every agent of the registry.
pub fn iconos() -> Vec<(String, String)> {
    registro()["agents"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| Some((a["id"].as_str()?.into(), a["icon"].as_str()?.into())))
        .filter(|(id, _): &(String, String)| simple(id))
        .collect()
}

/// Claude and Freebuff plus the last downloaded registry.
pub fn todos() -> Vec<Agente> {
    let registro = registro();
    let mut out = vec![Agente::propio(CLAUDE), Agente::propio(FREEBUFF)];
    out.extend(
        registro["agents"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(leer)
            .filter(|a| !REPETIDOS.contains(&a.id.as_str())),
    );
    out.sort_by_key(|a| {
        let orden = destacado(&a.id).unwrap_or(usize::MAX);
        (orden, a.nombre.to_lowercase())
    });
    out
}

pub fn uno(id: &str) -> Result<Agente, String> {
    let buscar = || todos().into_iter().find(|a| a.id == id);
    if let Some(a) = buscar() {
        return Ok(a);
    }
    // a new machine, or an agent newer than the copy
    refrescar()?;
    buscar().ok_or_else(|| format!("agente desconocido: {id}"))
}

/// Safe as one folder name.
fn simple(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('.')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-_+".contains(c))
}

fn carpeta(id: &str) -> Option<PathBuf> {
    Some(util::home().ok()?.join(".local/share/mac/agents").join(id))
}

fn leer(v: &Value) -> Option<Agente> {
    let (id, version) = (v["id"].as_str()?, v["version"].as_str()?);
    if !simple(id) || !simple(version) {
        return None;
    }
    let textos = |v: &Value| -> Vec<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| a.as_str().map(String::from))
            .collect()
    };
    let d = &v["distribution"];
    let binario = &d["binary"][format!("linux-{}", std::env::consts::ARCH)];
    let interior = binario["cmd"].as_str().map(|c| c.trim_start_matches("./"));
    // an entry that points outside its own folder is not trusted
    let interior = interior.filter(|c| {
        Path::new(c)
            .components()
            .all(|p| matches!(p, Component::Normal(_)))
    });
    let paquete = ["npx", "uvx"]
        .into_iter()
        .find(|k| d[*k]["package"].is_string());
    let args = match paquete {
        _ if binario.is_object() => textos(&binario["args"]),
        Some(k) => textos(&d[k]["args"]),
        None => vec![],
    };
    let mut agente = Agente {
        id: id.into(),
        nombre: match destacado(id) {
            Some(_) => nombre(id).into(),
            None => limpio(v["name"].as_str().unwrap_or(id)),
        },
        programa: vec![],
        args,
        origen: Origen::Listo,
        version: version.into(),
    };

    let conocidos = CONOCIDOS
        .iter()
        .find(|c| c.0 == id)
        .map_or(&[][..], |c| c.3);
    let archivo = interior.and_then(|c| c.rsplit('/').next());
    let instalado = conocidos
        .iter()
        .copied()
        .chain(archivo)
        .find_map(buscar)
        .or_else(|| {
            let ruta = carpeta(id)?.join(version).join(interior?);
            ruta.is_file().then(|| ruta.to_string_lossy().into_owned())
        });
    if let Some(p) = instalado {
        agente.programa = vec![p];
    } else if let Some(k) = paquete {
        let p = d[k]["package"].as_str()?.to_string();
        agente.programa = vec![k.into()];
        if k == "npx" {
            agente.programa.push("-y".into());
        }
        agente.programa.push(p.clone());
        agente.origen = if util::has(k) {
            Origen::Paquete(p)
        } else {
            Origen::Falta(format!("hace falta {k} para ejecutarlo"))
        };
    } else if let (Some(url), Some(c)) = (binario["archive"].as_str(), interior) {
        agente.programa = vec![c.into()];
        let suma = binario["sha256"].as_str().map(String::from);
        agente.origen = Origen::Archivo(url.into(), suma);
    } else {
        agente.origen = Origen::Falta("no hay versión para este equipo".into());
    }
    Some(agente)
}

/// Downloads an agent published as an archive into its own folder, showing curl's progress.
// shortcut: a newer version is asked for again as a new download; add an update screen if that annoys
pub fn instalar(a: &Agente) -> Result<Agente, String> {
    let Origen::Archivo(url, suma) = &a.origen else {
        return Ok(a.clone());
    };
    if !url.starts_with("https://") {
        return Err(format!("{}: la descarga no es https", a.nombre));
    }
    let base = carpeta(&a.id).ok_or("no encuentro la carpeta personal")?;
    let tmp = base.join(format!("tmp-{}", std::process::id()));
    let dentro = tmp.join("dentro");
    std::fs::create_dir_all(&dentro).map_err(|e| e.to_string())?;
    let r = descargar(a, url, suma.as_deref(), &tmp, &dentro).and_then(|_| {
        let destino = base.join(&a.version);
        std::fs::rename(&dentro, &destino).map_err(|e| format!("{}: {e}", destino.display()))
    });
    // the folder is ours and only holds this download
    let _ = std::fs::remove_dir_all(&tmp);
    r?;
    uno(&a.id)
}

fn descargar(
    a: &Agente,
    url: &str,
    suma: Option<&str>,
    tmp: &Path,
    dentro: &Path,
) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let paquete = tmp.join("paquete");
    let bien = |c: &mut Command| c.status().is_ok_and(|s| s.success());
    println!("Descargando {} {}…", a.nombre, a.version);
    if !bien(
        Command::new("curl")
            .args(["-fL", "--proto", "=https", "--progress-bar", "-o"])
            .arg(&paquete)
            .arg(url),
    ) {
        return Err(format!("no se pudo descargar {url}"));
    }
    if let Some(suma) = suma {
        let real = util::output_trim("sha256sum", &[&paquete.to_string_lossy()]);
        let real = real.as_deref().and_then(|r| r.split_whitespace().next());
        if !real.is_some_and(|r| r.eq_ignore_ascii_case(suma)) {
            return Err("la descarga no coincide con la suma publicada; no la instalo".into());
        }
    }
    if !bien(
        Command::new("bsdtar")
            .arg("-xf")
            .arg(&paquete)
            .arg("-C")
            .arg(dentro),
    ) {
        return Err("no se pudo abrir el paquete descargado".into());
    }
    let programa = dentro.join(&a.programa[0]);
    let mut p = programa
        .metadata()
        .map_err(|_| format!("el paquete no trae {}", a.programa[0]))?
        .permissions();
    p.set_mode(p.mode() | 0o755);
    std::fs::set_permissions(&programa, p).map_err(|e| e.to_string())
}

/// Freebuff has no mode for other screens, so it takes over the terminal.
pub fn freebuff(a: &Agente, sesion: Option<&str>, login: bool) -> Result<(), String> {
    use std::os::unix::process::CommandExt;
    let programa = a.programa.first().ok_or("freebuff no está instalado")?;
    if login {
        entrar(&[programa.clone(), "login".into()], &[])?;
    }
    let mut cmd = Command::new(programa);
    if let Some(id) = sesion {
        cmd.args(["--continue", id]);
    }
    Err(format!("{programa}: {}", cmd.exec()))
}

/// Runs an agent's own sign-in in this terminal.
pub fn entrar(orden: &[String], entorno: &[(String, String)]) -> Result<(), String> {
    let (programa, args) = orden.split_first().ok_or("sin orden de inicio de sesión")?;
    let s = Command::new(programa)
        .args(args)
        .envs(entorno.iter().cloned())
        .stdin(Stdio::inherit())
        .status()
        .map_err(|e| format!("{programa}: {e}"))?;
    if s.success() {
        Ok(())
    } else {
        Err("no se completó el inicio de sesión".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn packages_run_through_npx() {
        let a = leer(&json!({"id": "x-acp", "name": "X", "version": "1.0",
            "distribution": {"npx": {"package": "@x/y@1.0", "args": ["acp"]}}}))
        .unwrap();
        if util::has("npx") {
            assert_eq!(a.orden(), ["npx", "-y", "@x/y@1.0", "acp"]);
            assert_eq!(a.origen, Origen::Paquete("@x/y@1.0".into()));
        }
    }

    #[test]
    fn registry_paths_stay_in_their_folder() {
        let plataforma = format!("linux-{}", std::env::consts::ARCH);
        let con = |id: &str, cmd: &str| {
            leer(
                &json!({"id": id, "name": "X", "version": "1.0", "distribution":
                {"binary": {plataforma.clone(): {"archive": "https://x/y.tar.gz", "cmd": cmd}}}}),
            )
        };
        assert!(con("../x", "./no-such-agent").is_none());
        let fuera = con("x", "../../no-such-agent").unwrap();
        assert!(matches!(fuera.origen, Origen::Falta(_)));
        let bien = con("x", "./bin/no-such-agent").unwrap();
        assert!(matches!(bien.origen, Origen::Archivo(..)));
    }
}
