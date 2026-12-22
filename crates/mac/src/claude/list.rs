//! A filterable pick list shown in place of the input box.

use crossterm::event::{KeyCode, KeyEvent};

use super::ui::{CORAL, DIM, GREY, cortar};

pub struct Lista<A> {
    pub titulo: String,
    /// (label, what choosing it does)
    items: Vec<(String, A)>,
    filtro: String,
    sel: usize,
}

pub enum Paso<A> {
    Sigue,
    Cierra,
    Elige(A),
}

impl<A: Clone> Lista<A> {
    pub fn nueva(titulo: &str, items: Vec<(String, A)>) -> Self {
        Lista {
            titulo: titulo.into(),
            items,
            filtro: String::new(),
            sel: 0,
        }
    }

    fn visibles(&self) -> Vec<&(String, A)> {
        let f = self.filtro.to_lowercase();
        self.items
            .iter()
            .filter(|i| i.0.to_lowercase().contains(&f))
            .collect()
    }

    pub fn tecla(&mut self, k: KeyEvent) -> Paso<A> {
        let n = self.visibles().len();
        match k.code {
            KeyCode::Esc => return Paso::Cierra,
            KeyCode::Up => self.sel = self.sel.saturating_sub(1),
            KeyCode::Down => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            KeyCode::Enter => {
                if let Some(i) = self.visibles().get(self.sel) {
                    return Paso::Elige(i.1.clone());
                }
            }
            KeyCode::Backspace => {
                self.filtro.pop();
                self.sel = 0;
            }
            KeyCode::Char(c) => {
                self.filtro.push(c);
                self.sel = 0;
            }
            _ => {}
        }
        Paso::Sigue
    }

    /// The filter line and at most `alto` rows around the selection.
    pub fn lineas(&self, alto: usize, ancho: usize) -> Vec<String> {
        let v = self.visibles();
        let alto = alto.max(1);
        let desde = (self.sel + 1).saturating_sub(alto);
        let mut out = vec![format!("{DIM}filtrar: {GREY}{}", self.filtro)];
        out.extend(v.iter().enumerate().skip(desde).take(alto).map(|(i, it)| {
            let (color, marca) = if i == self.sel {
                (CORAL, "❯ ")
            } else {
                (GREY, "  ")
            };
            format!("{color}{marca}{}", cortar(&it.0, ancho.saturating_sub(2)))
        }));
        if v.is_empty() {
            out.push(format!("{DIM}  nada coincide"));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    #[test]
    fn filters_and_picks() {
        let mut l = Lista::nueva("t", vec![("uno".into(), 1), ("dos".into(), 2)]);
        let k = |c| KeyEvent::new(c, KeyModifiers::NONE);
        l.tecla(k(KeyCode::Char('D')));
        assert!(matches!(l.tecla(k(KeyCode::Enter)), Paso::Elige(2)));
    }
}
