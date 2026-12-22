//! Our own mascot, a snow leopard sitting three-quarters on a block that carries the MAC name,
//! painted pixel by pixel. It can fade, and it turns to stone when the plan limit runs out.

use std::time::{SystemTime, UNIX_EPOCH};

use super::ui::BASE;

type Rgb = (u8, u8, u8);

const PASO: u128 = 100;
const FONDO: Rgb = (20, 18, 17);

/// The sitting leopard with its eyes open, one character per pixel (see `color`).
const DIBUJO: [&str; 48] = [
    "..............................................",
    "..........kkk................kkkkk............",
    ".........kccck..............kccccck...........",
    "........kccpcck............kccpppcck..........",
    "........kcpppcckkkkkkkkkkkkccpppppck..........",
    "........kcppccccccccccccccccccppppck..........",
    "........kccpcccckcckkcccckccccccpcck..........",
    ".........kcccckcccckkcccccckcccccck...........",
    ".........kkkcccccccccckkcccccckkkkk...........",
    "........kccckkkkkcckkcccckkkkkccccck..........",
    "........kcckkkkkkkcccccckkkkkkkkkcck..........",
    "........kckowkkookcccccckookkwoookck..........",
    "........kckookkookcccccckookkooookck..........",
    "........kcckkkkkkckcckccckkkkkkkkcck..........",
    ".......kcccccccccmwwwwkkmccccccccccck.........",
    ".......kckccccccwwnnnnwwwwcccccccckck.........",
    ".......kccckcccwwwwnnwwwwwwccccckccck.........",
    "........kcccccwgwgwkkwwwgwgwccccccck..........",
    ".........kcccwwwwkkwwkkkkwwwwccccck...........",
    "..........kkcwwwwwwwwwwwwwwwwcmmkk............",
    "...........kkmmgwwwwwwwwwwgmmkkkk.............",
    "...........kckkmggggggggggmkkccck.............",
    ".........kcccccwwwwwwwwccccccckkk.............",
    "........kmmmmccwwwwwwwwmmcccccccck............",
    "........kmmkmcckwwwwwwkccccckccccckk..........",
    "........kmmkmcckwwwwwwkccccckccccccck.........",
    "........kmmkmcckwwwwwwkccccckcccccccck........",
    ".......kkmmkmcckwwwwwwkccccckcccckkkkkk.......",
    ".......kkmkkmcckwwwwwwkccccckkccckkkcck.......",
    ".......kmmmkmcckwwwwwwkccccckccckcccccck......",
    ".......kmmmkmcckwwwwwwkccccckcckcccckkkk......",
    ".......kmmkwwwkkmmmmwwkccccckckkkcckccckk.....",
    ".......kmkwwwwwkmmmmmmkkkkwwwkkccckcccccckk...",
    ".......kmwwkwkwkkkkkmmkwwwwwwwwkkckcccckkcck..",
    ".......kmwkkkkkkkkkkkkkwwwkwkwwkkmkcccckcccck.",
    "........kkkkkkkkkkkkkkkkkkkkkkkkkkkkccckccccck",
    "....LLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLkkkkccccck",
    "...LLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLkcckkkc",
    "..hhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhhDkkccck",
    "..RRRRReeRRReeRRReeeeeRRRReeeeeRRRRRRRRDkccccc",
    "..RRRRRaaaRaaabRaabbbaaRRaabbbaaRRRRRRRDkkkkkc",
    "..RRRRRaaaaaaabRaabRRaabRaabRRRbbRRRRRRDkkkkkc",
    "..RRRRRaababaabRaaaaaaabRaabRRRRRRRRRRRkkkkkkc",
    "..RRRRRaabRbaabRaabbbaabRaabRRRRRRRRRRRkkkkkkk",
    "..RRRRRaabRRaabRaabRRaabRaabRRaaRRRRRRRkkkkkk.",
    "..RRRRRaabRRaabRaabRRaabRRaaaaabbRRRRRRDkkkkk.",
    "..RRRRRRbbRRRbbRRbbRRRbbRRRbbbbbRRRRRRRD.kkk..",
    "..DDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDD.......",
];

/// Its keyboard as (first column, width) of every key, row by row.
const TECLAS: [&[(usize, usize)]; 3] = [
    &[
        (3, 2),
        (6, 2),
        (9, 2),
        (12, 2),
        (15, 2),
        (18, 2),
        (21, 2),
        (24, 2),
        (27, 2),
    ],
    &[(4, 4), (9, 2), (12, 2), (15, 2), (18, 2), (21, 2), (24, 4)],
    &[(3, 2), (6, 2), (9, 14), (24, 2), (27, 2)],
];
/// Pixel rows of the keyboard.
const FONDO_TECLADO: usize = 10;
/// The head inside the big drawing: first column, width and pixel rows from the top.
const CABEZA: (usize, usize, usize) = (7, 32, 22);

const ANCHO: usize = DIBUJO[0].len();
const ALTO: usize = DIBUJO.len();

fn color(c: u8) -> Option<Rgb> {
    Some(match c {
        b'k' => (46, 38, 36),    // outline and markings
        b'c' => (204, 197, 189), // fur
        b'm' => (166, 157, 150), // fur in shade
        b'w' => (240, 235, 227), // chest and paws
        b'g' => (192, 184, 176),
        b'o' => (240, 174, 70),  // iris
        b'n' => (190, 116, 110), // nose
        b'p' => (128, 94, 90),   // inner ear
        b'a' => (228, 122, 74),  // the name
        b'e' => (248, 164, 112), // its lit edge
        b'b' => (132, 62, 40),   // its depth
        b'h' => (136, 120, 109), // edge of the block
        b'L' => (104, 91, 83),   // top of the block
        b'R' => (72, 63, 58),
        b'D' => (48, 41, 38),
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Estado {
    /// Writing or running something: it taps the box.
    Teclea,
    /// Waiting for output or for permission.
    Espera,
    Reposo,
}

/// Animation clock; redraw when it changes.
pub fn cuadro() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() / PASO)
}

type Lienzo = Vec<Vec<u8>>;

fn lienzo() -> Lienzo {
    DIBUJO.iter().map(|f| f.as_bytes().to_vec()).collect()
}

/// Copies the non-empty pixels of `dibujo` onto the canvas.
fn sello(l: &mut Lienzo, x: usize, y: usize, dibujo: &[&str]) {
    for (fila, d) in l.iter_mut().skip(y).zip(dibujo) {
        for (p, c) in fila.iter_mut().skip(x).zip(d.bytes()) {
            if c != b'.' {
                *p = c;
            }
        }
    }
}

/// The big one at frame `f`: blinking and twitching an ear now and then.
fn leopardo(f: u128) -> Lienzo {
    let mut l = lienzo();
    mirar(&mut l, f);
    if f % 45 < 2 {
        cerrar_ojos(&mut l);
    }
    if f / 8 % 2 == 1 {
        for fila in &mut l[40..47] {
            fila.copy_within(40..46, 39);
            fila[45] = b'.';
        }
    }
    oreja(&mut l, f);
    l
}

fn oreja(l: &mut Lienzo, f: u128) {
    if f % 70 < 3 {
        for fila in &mut l[1..4] {
            fila.copy_within(29..37, 30);
        }
    }
}

/// A glance to the side every few seconds.
fn mirar(l: &mut Lienzo, f: u128) {
    if (50..68).contains(&(f % 90)) {
        for fila in &mut l[11..13] {
            fila[12..15].rotate_left(1);
            fila[26..29].rotate_left(1);
        }
    }
}

fn cerrar_ojos(l: &mut Lienzo) {
    for (x, ancho) in [(10, 8), (24, 10)] {
        for fila in &mut l[10..14] {
            fila[x..x + ancho].fill(b'c');
        }
        l[12][x + 1..x + ancho - 1].fill(b'k');
    }
}

/// The small one: the very same head as on the start screen, with its paws on the keyboard.
fn asomado(f: u128, e: Estado) -> Lienzo {
    let mut l = lienzo();
    mirar(&mut l, f);
    oreja(&mut l, f);
    if e == Estado::Reposo || f % 45 < 2 {
        cerrar_ojos(&mut l);
    }
    let (x, ancho, alto) = CABEZA;
    let mut l: Lienzo = l[..alto].iter().map(|f| f[x..x + ancho].to_vec()).collect();
    // three dots between the ears
    if e == Estado::Espera {
        for i in 0..3 {
            let activo = (f / 4) % 3 == i as u128;
            let x = 11 + i * 3;
            l[1][x..x + 2].fill(if activo { b'a' } else { b'L' });
        }
    }
    // breathing while asleep
    if e == Estado::Reposo && f / 12 % 2 == 1 {
        l.remove(alto - 3);
        l.insert(0, vec![b'.'; ancho]);
    }
    // one paw lifting at a time while it works
    let pata = [".kkkkkk.", "kwwwwwwk", "kwwkkwwk"];
    for (i, x) in [1, 23].into_iter().enumerate() {
        let alza = usize::from(e == Estado::Teclea && (f % 4 < 2) == (i == 0));
        sello(&mut l, x, alto - pata.len() - alza, &pata);
    }
    l
}

/// The keyboard; while typing, two keys picked at random sink and light up.
fn teclado(f: u128, e: Estado) -> Lienzo {
    let ancho = CABEZA.1;
    let mut l = vec![vec![b'.'; ancho]; FONDO_TECLADO];
    for (y, fila) in l.iter_mut().enumerate() {
        // narrower at the back than at the front, to match the three-quarter view
        let m = usize::from(y < FONDO_TECLADO / 2);
        let borde = y == 0 || y == FONDO_TECLADO - 1;
        fila[m..ancho - m].fill(if borde { b'h' } else { b'R' });
        fila[m] = b'h';
        fila[ancho - 1 - m] = b'h';
    }
    let azar = (f as u64 / 2 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let total: usize = TECLAS.iter().map(|f| f.len()).sum();
    let golpes = [(azar >> 40) as usize % total, (azar >> 20) as usize % total];
    let teclas = TECLAS
        .iter()
        .enumerate()
        .flat_map(|(r, fila)| fila.iter().map(move |t| (1 + r * 3, t)));
    for (i, (y, &(x, w))) in teclas.enumerate() {
        let pulsada = e == Estado::Teclea && golpes.contains(&i);
        let (arriba, abajo) = if pulsada { (b'R', b'a') } else { (b'c', b'm') };
        l[y][x..x + w].fill(arriba);
        l[y + 1][x..x + w].fill(abajo);
    }
    l
}

fn colores(l: &Lienzo) -> Vec<Vec<Option<Rgb>>> {
    l.iter()
        .map(|f| f.iter().map(|&c| color(c)).collect())
        .collect()
}

/// Turns the drawing to cracked stone from the ground up; `p` goes from 0 to 1.
fn fosilizar(px: &mut [Vec<Option<Rgb>>], p: f32) {
    let desde = px.len() - (px.len() as f32 * p.clamp(0.0, 1.0)) as usize;
    for (y, fila) in px.iter_mut().enumerate().skip(desde) {
        for (x, c) in fila.iter_mut().enumerate() {
            if let Some((r, g, b)) = *c {
                let gris = ((u16::from(r) + u16::from(g) + u16::from(b)) / 3) as u8;
                let grieta = (x * 7 + y * 3) % 29 == 0 || (x * 2 + y * 11) % 31 == 0;
                let v = if grieta { 40 } else { gris / 2 + 36 };
                *c = Some((v + 8, v + 3, v));
            }
        }
    }
}

fn tinta(c: Rgb, alfa: f32) -> String {
    let m = |v: u8, b: u8| (f32::from(b) + (f32::from(v) - f32::from(b)) * alfa) as u8;
    format!(
        "{};{};{}",
        m(c.0, FONDO.0),
        m(c.1, FONDO.1),
        m(c.2, FONDO.2)
    )
}

/// Half blocks for pairs of pixel rows.
fn pintar<F: AsRef<[Option<Rgb>]>>(px: &[F], alfa: f32) -> Vec<(usize, String)> {
    px.chunks(2)
        .map(|par| {
            let (a, b) = (par[0].as_ref(), par[1].as_ref());
            let linea = a
                .iter()
                .zip(b)
                .map(|par| match par {
                    (None, None) => format!("{BASE} "),
                    (Some(a), None) => format!("{BASE}\x1b[38;2;{}m▀", tinta(*a, alfa)),
                    (None, Some(b)) => format!("{BASE}\x1b[38;2;{}m▄", tinta(*b, alfa)),
                    (Some(a), Some(b)) => {
                        format!("\x1b[38;2;{};48;2;{}m▀", tinta(*a, alfa), tinta(*b, alfa))
                    }
                })
                .collect();
            (a.len(), linea)
        })
        .collect()
}

/// Welcome art as (width, line) pairs that fit in `alto` rows: the leopard on its rock, just
/// the name, or nothing. `piedra` is how far it has turned to stone.
pub fn arte(alto: usize, cols: usize, alfa: f32, piedra: f32) -> Vec<(usize, String)> {
    if alto >= ALTO / 2 && cols >= ANCHO {
        let mut px = colores(&leopardo(if piedra > 0.0 { 20 } else { cuadro() }));
        fosilizar(&mut px, piedra);
        pintar(&px, alfa)
    } else if alto >= CABEZA.2 / 2 && cols >= CABEZA.1 {
        // not tall enough for all of it: just the head, peeking
        let mut px = colores(&asomado(cuadro(), Estado::Teclea));
        fosilizar(&mut px, piedra);
        pintar(&px, alfa)
    } else if alto >= 4 && cols >= 26 {
        // just the name, cut from the block
        let l: Lienzo = lienzo()[39..47]
            .iter()
            .map(|f| {
                f[7..33]
                    .iter()
                    .map(|&c| if b"aeb".contains(&c) { c } else { b'.' })
                    .collect()
            })
            .collect();
        pintar(&colores(&l), alfa)
    } else {
        vec![]
    }
}

pub const MASCOTA: (usize, usize) = (CABEZA.1, (CABEZA.2 + FONDO_TECLADO) / 2);

/// The small leopard typing beside the conversation.
pub fn mascota(e: Estado, alfa: f32, piedra: f32) -> Vec<(usize, String)> {
    escena(cuadro(), e, alfa, piedra)
}

fn escena(f: u128, e: Estado, alfa: f32, piedra: f32) -> Vec<(usize, String)> {
    let e = if piedra > 0.0 { Estado::Reposo } else { e };
    let mut l = asomado(f, e);
    l.extend(teclado(f, e));
    let mut px = colores(&l);
    fosilizar(&mut px, piedra);
    pintar(&px, alfa)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_never_exceeds_the_room_it_gets() {
        for alto in [0, 3, 4, 10, 11, 23, 24, 60] {
            for cols in [10, 25, 26, 31, 32, 45, 46, 200] {
                let a = arte(alto, cols, 1.0, 0.5);
                assert!(a.len() <= alto, "{alto}x{cols}");
                assert!(a.iter().all(|l| l.0 <= cols), "{alto}x{cols}");
            }
        }
        // every frame of the animation stays inside the canvas
        for f in 0..400 {
            leopardo(f);
            for e in [Estado::Teclea, Estado::Espera, Estado::Reposo] {
                let m = escena(f, e, 0.5, 0.0);
                assert_eq!(m.len(), MASCOTA.1);
                assert!(m.iter().all(|l| l.0 == MASCOTA.0));
            }
        }
    }

    #[test]
    fn typing_moves_and_the_drawing_is_square() {
        assert_ne!(asomado(0, Estado::Teclea), asomado(2, Estado::Teclea));
        assert_ne!(teclado(0, Estado::Teclea), teclado(0, Estado::Reposo));
        assert_ne!(teclado(0, Estado::Teclea), teclado(2, Estado::Teclea));
        assert!(DIBUJO.iter().all(|f| f.len() == ANCHO));
    }

    #[test]
    fn stone_spreads_from_the_ground_up() {
        let vivo = colores(&leopardo(20));
        let mut medio = vivo.clone();
        fosilizar(&mut medio, 0.5);
        assert_eq!(medio[..ALTO / 2], vivo[..ALTO / 2]);
        assert_ne!(medio[ALTO / 2..], vivo[ALTO / 2..]);
    }
}
