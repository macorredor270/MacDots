//! Text input shared by the start screen and the chat.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Pastes longer than this are folded into a marker.
const LINEAS_PEGADO: usize = 5;
const LARGO_PEGADO: usize = 800;

#[derive(Default)]
pub struct Editor {
    pub t: Vec<char>,
    pub cur: usize,
    /// full text of every folded paste, by marker number
    pegados: Vec<(String, String)>,
    cortado: Vec<char>,
    deshacer: Vec<(Vec<char>, usize)>,
    guardado: Vec<char>,
    pub vim: bool,
    /// vim's command mode
    pub normal: bool,
    /// first key of `dd`, `cw`, `yy`, `gg`
    orden: Option<char>,
}

/// (row, column) of every cursor position when `t` is wrapped at `ancho`.
pub fn posiciones(t: &[char], ancho: usize) -> Vec<(usize, usize)> {
    let (mut f, mut c) = (0, 0);
    (0..=t.len())
        .map(|i| {
            if c >= ancho && t.get(i) != Some(&'\n') {
                (f, c) = (f + 1, 0);
            }
            let aqui = (f, c);
            if t.get(i) == Some(&'\n') {
                (f, c) = (f + 1, 0);
            } else {
                c += 1;
            }
            aqui
        })
        .collect()
}

/// The visual rows of `t` plus where the cursor falls in them.
pub fn filas(t: &[char], cur: usize, ancho: usize) -> (Vec<String>, usize, usize) {
    let pos = posiciones(t, ancho);
    let mut out = vec![String::new(); pos[t.len()].0 + 1];
    for (&c, &(f, _)) in t.iter().zip(&pos) {
        if c != '\n' {
            out[f].push(c);
        }
    }
    let (f, c) = pos[cur.min(t.len())];
    (out, f, c)
}

impl Editor {
    pub fn con_vim(vim: bool) -> Self {
        Editor {
            vim,
            ..Editor::default()
        }
    }

    pub fn texto(&self) -> String {
        let mut s: String = self.t.iter().collect();
        for (marca, entero) in &self.pegados {
            s = s.replace(marca, entero);
        }
        s.trim().to_string()
    }

    pub fn limpiar(&mut self) {
        self.t.clear();
        self.cur = 0;
        self.deshacer.clear();
        self.normal = false;
    }

    pub fn pegar(&mut self, s: &str) {
        let mut s = s.replace("\r\n", "\n").replace('\r', "\n");
        let lineas = s.lines().count();
        if lineas > LINEAS_PEGADO || s.chars().count() > LARGO_PEGADO {
            let n = self.pegados.len() + 1;
            let marca = format!("[Texto pegado #{n} +{lineas} líneas]");
            self.pegados.push((marca.clone(), s));
            s = marca;
        }
        self.anotar();
        self.insertar(s.chars().collect());
    }

    fn insertar(&mut self, p: Vec<char>) {
        let n = p.len();
        self.t.splice(self.cur..self.cur, p);
        self.cur += n;
    }

    fn anotar(&mut self) {
        if self.deshacer.len() == 100 {
            self.deshacer.remove(0);
        }
        self.deshacer.push((self.t.clone(), self.cur));
    }

    /// Removes a range and keeps it for ctrl+y.
    fn cortar(&mut self, desde: usize, hasta: usize) {
        if desde < hasta {
            self.anotar();
            self.cortado = self.t.drain(desde..hasta).collect();
            self.cur = desde;
        }
    }

    fn inicio_linea(&self) -> usize {
        let antes = &self.t[..self.cur];
        antes.iter().rposition(|&c| c == '\n').map_or(0, |i| i + 1)
    }

    fn fin_linea(&self) -> usize {
        let despues = &self.t[self.cur..];
        self.cur
            + despues
                .iter()
                .position(|&c| c == '\n')
                .unwrap_or(despues.len())
    }

    fn palabra_atras(&self) -> usize {
        let mut n = self.cur;
        while n > 0 && self.t[n - 1].is_whitespace() {
            n -= 1;
        }
        while n > 0 && !self.t[n - 1].is_whitespace() {
            n -= 1;
        }
        n
    }

    fn palabra_delante(&self) -> usize {
        let mut n = self.cur;
        while n < self.t.len() && self.t[n].is_whitespace() {
            n += 1;
        }
        while n < self.t.len() && !self.t[n].is_whitespace() {
            n += 1;
        }
        n
    }

    /// The position one row up (-1) or down (1), or the start or end at the edges.
    fn vertical(&self, ancho: usize, paso: isize) -> usize {
        let pos = posiciones(&self.t, ancho);
        let (f, c) = pos[self.cur];
        let Some(meta) = f.checked_add_signed(paso) else {
            return 0;
        };
        pos.iter()
            .rposition(|p| p.0 == meta && p.1 <= c)
            .unwrap_or(self.t.len())
    }

    fn vim_normal(&mut self, c: char, ancho: usize) {
        let (ini, fin) = (self.inicio_linea(), self.fin_linea());
        if let Some(orden) = self.orden.take() {
            match (orden, c) {
                ('g', 'g') => self.cur = 0,
                ('d', 'd') => {
                    // the whole line goes, with one of its breaks
                    let hasta = (fin + 1).min(self.t.len());
                    let desde = if hasta == fin {
                        ini.saturating_sub(1)
                    } else {
                        ini
                    };
                    self.cortar(desde, hasta);
                }
                ('y', 'y') => self.cortado = self.t[ini..fin].to_vec(),
                ('d', 'w') => self.cortar(self.cur, self.palabra_siguiente()),
                ('c', 'w') => {
                    self.cortar(self.cur, self.palabra_delante());
                    self.normal = false;
                }
                ('c', 'c') => {
                    self.cortar(ini, fin);
                    self.normal = false;
                }
                _ => {}
            }
            return;
        }
        match c {
            'i' => self.normal = false,
            'a' => (self.cur, self.normal) = ((self.cur + 1).min(fin), false),
            'I' => (self.cur, self.normal) = (ini, false),
            'A' => (self.cur, self.normal) = (fin, false),
            'o' | 'O' => {
                self.cur = if c == 'o' { fin } else { ini };
                self.pegar("\n");
                if c == 'O' {
                    self.cur -= 1;
                }
                self.normal = false;
            }
            'h' => self.cur = self.cur.saturating_sub(1).max(ini),
            'l' => self.cur = (self.cur + 1).min(fin),
            'j' => self.cur = self.vertical(ancho, 1),
            'k' => self.cur = self.vertical(ancho, -1),
            'w' => self.cur = self.palabra_siguiente(),
            'b' => self.cur = self.palabra_atras(),
            'e' => {
                self.cur = (self.cur + 1).min(self.t.len());
                self.cur = self.palabra_delante().saturating_sub(1);
            }
            '0' => self.cur = ini,
            '^' => {
                let hueco = self.t[ini..fin].iter().take_while(|c| **c == ' ').count();
                self.cur = ini + hueco;
            }
            '$' => self.cur = fin.saturating_sub(1).max(ini),
            'G' => self.cur = self.t.len(),
            'x' => self.cortar(self.cur, (self.cur + 1).min(fin)),
            'D' => self.cortar(self.cur, fin),
            'C' => {
                self.cortar(self.cur, fin);
                self.normal = false;
            }
            'p' => {
                self.anotar();
                self.cur = (self.cur + 1).min(fin);
                self.insertar(self.cortado.clone());
            }
            'u' => {
                if let Some((t, cur)) = self.deshacer.pop() {
                    (self.t, self.cur) = (t, cur);
                }
            }
            'g' | 'd' | 'c' | 'y' => self.orden = Some(c),
            _ => {}
        }
    }

    /// Start of the next word, as vim's `w`.
    fn palabra_siguiente(&self) -> usize {
        let mut n = self.cur;
        while n < self.t.len() && !self.t[n].is_whitespace() {
            n += 1;
        }
        while n < self.t.len() && self.t[n].is_whitespace() {
            n += 1;
        }
        n
    }

    /// Editing keys only; `ancho` is the visible line width, for up and down.
    /// Returns false for keys that belong to the caller (Enter, Tab, Esc...).
    pub fn tecla(&mut self, k: KeyEvent, ancho: usize) -> bool {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let alt = k.modifiers.contains(KeyModifiers::ALT);
        let salto = alt || k.modifiers.contains(KeyModifiers::SHIFT);
        if self.vim {
            if k.code == KeyCode::Esc && !self.normal {
                self.normal = true;
                self.cur = self.cur.saturating_sub(1).max(self.inicio_linea());
                return true;
            }
            if self.normal
                && !ctrl
                && !alt
                && let KeyCode::Char(c) = k.code
            {
                self.vim_normal(c, ancho);
                return true;
            }
        }
        match k.code {
            KeyCode::Enter if salto => self.pegar("\n"),
            KeyCode::Char('j') if ctrl => self.pegar("\n"),
            KeyCode::Char('u') if ctrl => self.cortar(self.inicio_linea(), self.cur),
            KeyCode::Char('k') if ctrl => self.cortar(self.cur, self.fin_linea()),
            KeyCode::Char('w') if ctrl => self.cortar(self.palabra_atras(), self.cur),
            KeyCode::Char('d') if alt => self.cortar(self.cur, self.palabra_delante()),
            KeyCode::Char('y') if ctrl => {
                self.anotar();
                self.insertar(self.cortado.clone());
            }
            // terminals send ctrl+_ as ctrl+7
            KeyCode::Char('_' | '7') if ctrl => {
                if let Some((t, cur)) = self.deshacer.pop() {
                    (self.t, self.cur) = (t, cur);
                }
            }
            KeyCode::Char('s') if ctrl => {
                if self.t.is_empty() {
                    let g = std::mem::take(&mut self.guardado);
                    self.insertar(g);
                } else {
                    self.guardado = std::mem::take(&mut self.t);
                    self.cur = 0;
                }
            }
            KeyCode::Char('a') if ctrl => self.cur = self.inicio_linea(),
            KeyCode::Char('e') if ctrl => self.cur = self.fin_linea(),
            KeyCode::Char('b') if alt => self.cur = self.palabra_atras(),
            KeyCode::Char('f') if alt => self.cur = self.palabra_delante(),
            KeyCode::Char(c) if !ctrl && !alt => {
                // one undo step per word
                if self.cur == 0 || self.t[self.cur - 1].is_whitespace() {
                    self.anotar();
                }
                self.insertar(vec![c]);
            }
            KeyCode::Backspace => {
                if self.cur > 0 {
                    self.anotar();
                    self.cur -= 1;
                    self.t.remove(self.cur);
                }
            }
            KeyCode::Delete => {
                if self.cur < self.t.len() {
                    self.anotar();
                    self.t.remove(self.cur);
                }
            }
            KeyCode::Left => self.cur = self.cur.saturating_sub(1),
            KeyCode::Right => self.cur = (self.cur + 1).min(self.t.len()),
            KeyCode::Home => self.cur = self.inicio_linea(),
            KeyCode::End => self.cur = self.fin_linea(),
            KeyCode::Up => self.cur = self.vertical(ancho, -1),
            KeyCode::Down => self.cur = self.vertical(ancho, 1),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Editor, filas};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    #[test]
    fn deletes_the_last_word() {
        let mut e = Editor::default();
        e.pegar("uno dos ");
        e.tecla(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL), 10);
        assert_eq!((e.texto().as_str(), e.cur), ("uno", 4));
    }

    fn pulsar(e: &mut Editor, c: char, m: KeyModifiers) {
        e.tecla(KeyEvent::new(KeyCode::Char(c), m), 10);
    }

    #[test]
    fn long_pastes_fold_and_expand() {
        let mut e = Editor::default();
        e.pegar("a\nb\nc\nd\ne\nf");
        assert_eq!(
            e.t.iter().collect::<String>(),
            "[Texto pegado #1 +6 líneas]"
        );
        assert_eq!(e.texto(), "a\nb\nc\nd\ne\nf");
    }

    #[test]
    fn wraps_into_rows_and_moves_between_them() {
        let t: Vec<char> = "abcdef\ngh".chars().collect();
        assert_eq!(
            filas(&t, 9, 4),
            (vec!["abcd".into(), "ef".into(), "gh".into()], 2, 2)
        );
        assert_eq!(
            filas(&['a', '\n'], 2, 4),
            (vec!["a".into(), String::new()], 1, 0)
        );
        let mut e = Editor::default();
        e.pegar("uno\ndos");
        e.tecla(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE), 10);
        assert_eq!(e.cur, 3);
    }

    #[test]
    fn vim_keys_edit_only_in_normal_mode() {
        let mut e = Editor {
            vim: true,
            ..Editor::default()
        };
        e.pegar("uno dos\ntres");
        e.tecla(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), 20);
        for c in "ggdw".chars() {
            pulsar(&mut e, c, KeyModifiers::NONE);
        }
        assert_eq!(e.texto(), "dos\ntres");
        for c in "ddiya".chars() {
            pulsar(&mut e, c, KeyModifiers::NONE);
        }
        assert_eq!(e.texto(), "yatres");
    }

    #[test]
    fn cuts_yanks_undoes_and_stashes() {
        let mut e = Editor::default();
        e.pegar("uno dos");
        pulsar(&mut e, 'w', KeyModifiers::CONTROL);
        pulsar(&mut e, 'y', KeyModifiers::CONTROL);
        assert_eq!(e.texto(), "uno dos");
        pulsar(&mut e, '7', KeyModifiers::CONTROL);
        assert_eq!(e.texto(), "uno");
        pulsar(&mut e, 's', KeyModifiers::CONTROL);
        assert_eq!(e.texto(), "");
        pulsar(&mut e, 's', KeyModifiers::CONTROL);
        assert_eq!(e.texto(), "uno");
    }
}
