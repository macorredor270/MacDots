//! Text input shared by the start screen and the chat.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Default)]
pub struct Editor {
    pub t: Vec<char>,
    pub cur: usize,
}

impl Editor {
    pub fn texto(&self) -> String {
        self.t.iter().collect::<String>().trim().to_string()
    }

    pub fn limpiar(&mut self) {
        self.t.clear();
        self.cur = 0;
    }

    pub fn pegar(&mut self, s: &str) {
        let p: Vec<char> = s
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .chars()
            .collect();
        let n = p.len();
        self.t.splice(self.cur..self.cur, p);
        self.cur += n;
    }

    /// Editing keys only; `ancho` is the visible line width, for up and down.
    /// Returns false for keys that belong to the caller (Enter, Tab, Esc...).
    pub fn tecla(&mut self, k: KeyEvent, ancho: usize) -> bool {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let alt = k.modifiers.contains(KeyModifiers::ALT);
        let salto = alt || k.modifiers.contains(KeyModifiers::SHIFT);
        match k.code {
            KeyCode::Enter if salto => self.pegar("\n"),
            KeyCode::Char('j') if ctrl => self.pegar("\n"),
            KeyCode::Char('u') if ctrl => {
                self.t.drain(..self.cur);
                self.cur = 0;
            }
            KeyCode::Char('w') if ctrl => {
                let mut n = self.cur;
                while n > 0 && self.t[n - 1].is_whitespace() {
                    n -= 1;
                }
                while n > 0 && !self.t[n - 1].is_whitespace() {
                    n -= 1;
                }
                self.t.drain(n..self.cur);
                self.cur = n;
            }
            KeyCode::Char('a') if ctrl => self.cur = 0,
            KeyCode::Char('e') if ctrl => self.cur = self.t.len(),
            KeyCode::Char(c) if !ctrl && !alt => {
                self.t.insert(self.cur, c);
                self.cur += 1;
            }
            KeyCode::Backspace => {
                if self.cur > 0 {
                    self.cur -= 1;
                    self.t.remove(self.cur);
                }
            }
            KeyCode::Delete => {
                if self.cur < self.t.len() {
                    self.t.remove(self.cur);
                }
            }
            KeyCode::Left => self.cur = self.cur.saturating_sub(1),
            KeyCode::Right => self.cur = (self.cur + 1).min(self.t.len()),
            KeyCode::Home => self.cur = 0,
            KeyCode::End => self.cur = self.t.len(),
            KeyCode::Up => self.cur = self.cur.saturating_sub(ancho),
            KeyCode::Down => self.cur = (self.cur + ancho).min(self.t.len()),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Editor;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    #[test]
    fn deletes_the_last_word() {
        let mut e = Editor::default();
        e.pegar("uno dos ");
        e.tecla(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL), 10);
        assert_eq!((e.texto().as_str(), e.cur), ("uno", 4));
    }
}
