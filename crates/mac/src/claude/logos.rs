//! Each agent's own logo as published in the ACP registry, drawn as a real picture.
//! They are other companies' marks, so they are downloaded and cached, never shipped.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::agents::{self, CLAUDE, FREEBUFF};
use super::preview::{envio, tira};
use super::ui::DIM;
use crate::util;

/// `r;g;b` of the ones that cannot be used yet.
pub const APAGADO: &str = "110;110;114";
const ORIGEN: &str = "https://cdn.agentclientprotocol.com/registry/";
/// Not in the registry; this is the icon of its own site.
const DE_FREEBUFF: &str = "https://freebuff.com/favicon/apple-touch-icon.png";
/// Image numbers this module may use; the preview has the next one.
const NUMEROS: std::ops::RangeInclusive<u8> = 16..=216;

fn carpeta() -> Option<PathBuf> {
    Some(util::home().ok()?.join(".cache/mac/logos"))
}

/// Downloads the logos that are missing. true when there are new ones.
// shortcut: a logo already here is never renewed; compare dates if a brand changes its own
pub fn bajar(iconos: Vec<(String, String)>) -> Result<bool, String> {
    let dir = carpeta().ok_or("no encuentro la carpeta personal")?;
    let faltan: Vec<(String, String)> = iconos
        .into_iter()
        .filter(|(_, url)| url.starts_with(ORIGEN))
        .map(|(id, url)| {
            (
                if id == "claude-acp" {
                    CLAUDE.into()
                } else {
                    id
                },
                url,
            )
        })
        .chain([(FREEBUFF.into(), DE_FREEBUFF.into())])
        .filter(|(id, _)| !dir.join(id).is_file())
        .collect();
    if faltan.is_empty() {
        return Ok(false);
    }
    let tmp = dir.join(format!("tmp-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let mut curl = Command::new("curl");
    curl.args([
        "-fsSLZ",
        "--globoff",
        "--proto",
        "=https",
        "--max-time",
        "20",
    ])
    .args(["--max-filesize", "1000000"]);
    for (id, url) in &faltan {
        curl.arg("-o").arg(tmp.join(id)).arg(url);
    }
    // the ones that did arrive are kept even if another failed
    let r = curl.output().map_err(|e| e.to_string());
    let mut nuevos = false;
    for (id, _) in &faltan {
        nuevos |= std::fs::rename(tmp.join(id), dir.join(id)).is_ok();
    }
    // the folder is ours and only holds this download
    let _ = std::fs::remove_dir_all(&tmp);
    r.map(|_| nuevos)
}

/// The logo in one colour, fitted in a square of `lado` pixels.
fn preparar(dir: &Path, id: &str, color: &str, lado: u32) -> Option<PathBuf> {
    let original = dir.join(id);
    let png = dir.join(format!("{id}-{}-{lado}.png", color.replace(';', "-")));
    if png.is_file() {
        return Some(png);
    }
    let datos = std::fs::read(&original).ok()?;
    let color = format!("rgb({})", color.replace(';', ","));
    let tmp = png.with_extension(format!("{}.tmp", std::process::id()));
    let n = lado.to_string();
    let (mut c, entrada) = if datos.starts_with(b"\x89PNG") {
        // dark drawing on a light square: the darkness becomes the shape
        let mut c = Command::new("magick");
        c.args(["png:-", "-alpha", "off", "-colorspace", "gray", "-negate"])
            .args(["-level", "15%,70%", "-trim", "+repage"])
            .args(["-resize", &format!("{n}x{n}"), "-background", &color])
            .args(["-alpha", "shape"])
            .arg(format!("png:{}", tmp.display()));
        (c, datos)
    } else {
        let svg = String::from_utf8(datos).ok()?;
        let mut c = Command::new("rsvg-convert");
        c.args(["-w", &n, "-h", &n, "--keep-aspect-ratio", "-o"])
            .arg(&tmp);
        (c, svg.replace("currentColor", &color).into_bytes())
    };
    let mut hijo = c
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    hijo.stdin.take()?.write_all(&entrada).ok()?;
    let bien = hijo.wait().is_ok_and(|s| s.success());
    (bien && std::fs::rename(&tmp, &png).is_ok()).then_some(png)
}

pub struct Logos {
    /// None where pictures cannot be shown
    dir: Option<PathBuf>,
    /// pixels of a cell
    celda: (u32, u32),
    /// (agent, colour, rows) to image number; None when it has no logo
    puestos: HashMap<(String, String, usize), Option<u8>>,
    /// what the terminal needs once to hold the new ones
    envio: String,
}

impl Logos {
    /// Also after a resize: the cells may have another size and the terminal may be another one.
    pub fn nuevos() -> Self {
        let celda = crossterm::terminal::window_size()
            .ok()
            .filter(|t| t.width > 0 && t.height > 0 && t.columns > 0 && t.rows > 0)
            .map_or((10, 20), |t| {
                (u32::from(t.width / t.columns), u32::from(t.height / t.rows))
            });
        Logos {
            dir: carpeta().filter(|_| std::env::var_os("KITTY_WINDOW_ID").is_some()),
            celda,
            puestos: HashMap::new(),
            envio: String::new(),
        }
    }

    /// The same number for the same picture in every tab: they share one terminal, and a tab must
    /// not replace what another one shows.
    // shortcut: two agents outside the known ones may meet in two tabs; needs 24-bit image numbers
    fn numero(&self, id: &str, color: &str, filas: usize) -> Option<u8> {
        let variante = match (filas, color) {
            (1, APAGADO) => 0,
            (1, _) => 1,
            _ => 2,
        };
        if let Some(i) = agents::destacado(id) {
            return u8::try_from(usize::from(*NUMEROS.start()) + i * 3 + variante).ok();
        }
        let resto = usize::from(*NUMEROS.start()) + agents::CONOCIDOS.len() * 3;
        let hueco = usize::from(*NUMEROS.end()) + 1 - resto;
        let suma = id.bytes().fold(variante, |n, b| {
            n.wrapping_mul(31).wrapping_add(usize::from(b))
        });
        let puestos: Vec<u8> = self.puestos.values().flatten().copied().collect();
        (0..hueco)
            .filter_map(|k| u8::try_from(resto + (suma + k) % hueco).ok())
            .find(|n| !puestos.contains(n))
    }

    /// The logo as `filas` lines of twice as many cells, ready to be written.
    pub fn lineas(&mut self, id: &str, color: &str, filas: usize) -> Option<Vec<String>> {
        let dir = self.dir.as_ref()?;
        let clave = (id.to_string(), color.to_string(), filas);
        let n = match self.puestos.get(&clave) {
            Some(n) => *n,
            None => {
                let f = filas as u32;
                let lado = (self.celda.0 * 2 * f).min(self.celda.1 * f);
                let n = preparar(dir, id, color, lado).and_then(|png| {
                    let n = self.numero(id, color, filas)?;
                    self.envio.push_str(&envio(n, &png, filas * 2, filas));
                    Some(n)
                });
                self.puestos.insert(clave, n);
                n
            }
        }?;
        Some((0..filas).map(|f| tira(n, f, filas * 2)).collect())
    }

    /// The logo in two cells, or a dot of its colour.
    pub fn marca(&mut self, id: &str, encendido: bool) -> String {
        let color = if encendido {
            agents::tinte(id)
        } else {
            APAGADO
        };
        match self.lineas(id, color, 1) {
            Some(l) => l.concat(),
            None if encendido => format!("\x1b[38;2;{color}m● "),
            None => format!("{DIM}○ "),
        }
    }

    /// Pictures not sent yet; they go before the frame that uses them.
    pub fn enviar(&mut self) -> String {
        std::mem::take(&mut self.envio)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_logo_is_sent_once_and_a_missing_one_never() {
        let dir = std::env::temp_dir().join(format!("mac-logos-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // already rendered, so no external program is needed
        std::fs::write(dir.join("a-1-2-3-20.png"), "").unwrap();
        let mut l = Logos {
            dir: Some(dir.clone()),
            celda: (10, 20),
            puestos: HashMap::new(),
            envio: String::new(),
        };
        let primera = l.lineas("a", "1;2;3", 1).unwrap();
        assert_eq!(primera.len(), 1);
        assert_eq!(primera[0].matches('\u{10EEEE}').count(), 2);
        let n = l.numero("a", "1;2;3", 1);
        assert_ne!(
            l.numero("codex-acp", "1;2;3", 1),
            l.numero(CLAUDE, "1;2;3", 1)
        );
        assert!(l.enviar().contains("i="));
        assert!(n.is_some_and(|n| NUMEROS.contains(&n)));
        assert_eq!(l.lineas("a", "1;2;3", 1).unwrap(), primera);
        assert!(l.lineas("b", "1;2;3", 1).is_none());
        assert_eq!(l.enviar(), "");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
