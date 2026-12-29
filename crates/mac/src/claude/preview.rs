//! Preview of an image path under the pointer, drawn with kitty's Unicode placeholders:
//! the picture sits in ordinary text cells, so it also works inside tmux.

use std::{env, fs, io::Read, path::Path, process::Command};

use super::ui::{BASE, DIM, at, caja, cortar};

/// Row diacritics from kitty's table, in order.
const MARCAS: [char; 16] = [
    '\u{305}', '\u{30d}', '\u{30e}', '\u{310}', '\u{312}', '\u{33d}', '\u{33e}', '\u{33f}',
    '\u{346}', '\u{34a}', '\u{34b}', '\u{34c}', '\u{350}', '\u{351}', '\u{352}', '\u{357}',
];
const ID: u8 = 217;
const COLUMNAS: usize = 36;

fn b64(d: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in d.chunks(3) {
        let n = c
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        for i in 0..4 {
            s.push(if i <= c.len() {
                T[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    s
}

/// Width and height from a PNG header.
fn medidas(ruta: &Path) -> Option<(u32, u32)> {
    let mut c = [0u8; 24];
    fs::File::open(ruta).ok()?.read_exact(&mut c).ok()?;
    if &c[..4] != b"\x89PNG" {
        return None;
    }
    let n = |i: usize| u32::from_be_bytes([c[i], c[i + 1], c[i + 2], c[i + 3]]);
    Some((n(16), n(20)))
}

/// Cells for an image of `w`×`h` pixels, a cell being about twice as tall as wide.
fn celdas(w: u32, h: u32) -> (usize, usize) {
    let (w, h) = (f64::from(w.max(1)), f64::from(h.max(1)));
    let filas = (COLUMNAS as f64 * h / w / 2.0).round() as usize;
    if filas <= MARCAS.len() {
        (COLUMNAS, filas.max(1))
    } else {
        let cols = (MARCAS.len() as f64 * 2.0 * w / h).round() as usize;
        (cols.clamp(1, COLUMNAS), MARCAS.len())
    }
}

/// Hands a PNG to the terminal as image number `id`, to fill `cols`×`filas` cells.
pub fn envio(id: u8, png: &Path, cols: usize, filas: usize) -> String {
    let nombre = b64(png.to_string_lossy().as_bytes());
    let envio = format!("\x1b_Ga=T,U=1,i={id},f=100,t=f,c={cols},r={filas},q=2;{nombre}\x1b\\");
    // not $TMUX: a terminal opened from inside tmux inherits it
    if !env::var("TERM").is_ok_and(|t| t.starts_with("tmux") || t.starts_with("screen")) {
        return envio;
    }
    format!("\x1bPtmux;{}\x1b\\", envio.replace('\x1b', "\x1b\x1b"))
}

/// The cells that show row `f` of that image.
pub fn tira(id: u8, f: usize, cols: usize) -> String {
    let resto = "\u{10EEEE}".repeat(cols - 1);
    format!("\x1b[38;5;{id}m\u{10EEEE}{}\u{305}{resto}{BASE}", MARCAS[f])
}

pub struct Vista {
    pub ruta: std::path::PathBuf,
    /// what the terminal needs once to hold the picture
    envio: String,
    cols: usize,
    filas: usize,
}

impl Vista {
    /// None when the file is not a picture that can be shown.
    pub fn cargar(ruta: &Path) -> Option<Vista> {
        let mut png = ruta.to_path_buf();
        if medidas(&png).is_none() {
            let dir = env::var_os("XDG_RUNTIME_DIR").map_or_else(env::temp_dir, Into::into);
            png = dir.join(format!("mac-vista-{}.png", std::process::id()));
            let ok = Command::new("magick")
                .arg(format!("{}[0]", ruta.display()))
                .args(["-resize", "800x800>"])
                .arg(&png)
                .output()
                .is_ok_and(|o| o.status.success());
            if !ok {
                return None;
            }
        }
        let (w, h) = medidas(&png)?;
        let (cols, filas) = celdas(w, h);
        Some(Vista {
            ruta: ruta.to_path_buf(),
            envio: envio(ID, &png, cols, filas),
            cols,
            filas,
        })
    }

    /// A box at the top right of a screen `ancho` columns wide.
    pub fn pintar(&mut self, out: &mut String, ancho: usize) {
        let w = self.cols.max(20) + 4;
        let x = ancho.saturating_sub(w) + 1;
        let nombre = self.ruta.file_name().unwrap_or_default().to_string_lossy();
        // the picture travels once; later frames only redraw its cells
        out.push_str(&std::mem::take(&mut self.envio));
        for f in 0..self.filas + 2 {
            at(out, 1 + f, x, &" ".repeat(w.min(ancho)));
        }
        caja(
            out,
            1,
            x,
            w,
            self.filas + 2,
            "",
            &cortar(&nombre, w - 6),
            DIM,
        );
        for f in 0..self.filas {
            at(out, 2 + f, x + 2, &tira(ID, f, self.cols));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_fits_the_box() {
        assert_eq!(b64(b"abc"), "YWJj");
        assert_eq!(b64(b"ab"), "YWI=");
        assert_eq!(b64(b"a"), "YQ==");
        assert_eq!(celdas(1920, 1080), (36, 10));
        assert_eq!(celdas(500, 5000), (3, 16));
    }
}
