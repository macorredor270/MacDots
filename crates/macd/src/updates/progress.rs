//! Turns what the installer writes into steps.

use macdots_proto::message::{Note, Step, StepState, Totals};

#[derive(Default)]
pub struct Progress {
    pub steps: Vec<Step>,
    pub activity: String,
    pub totals: Option<Totals>,
    /// The title of a phase always comes after an empty line.
    blank: bool,
}

impl Progress {
    /// The first step, the download, has no title: the installer has not started yet.
    pub fn new() -> Self {
        Self {
            steps: vec![step("")],
            ..Self::default()
        }
    }

    pub fn feed(&mut self, line: &str) {
        let line = line.trim();
        let after_blank = std::mem::replace(&mut self.blank, line.is_empty());
        if line.is_empty() {
            return;
        }
        if let Some(totals) = totals(line) {
            self.totals = Some(totals);
            return;
        }
        let plain = line.strip_prefix("> ").unwrap_or(line);
        if ["MAC - ", "Resumen:", "Registro:"]
            .iter()
            .any(|start| plain.starts_with(start))
        {
            self.activity.clear();
            return;
        }
        if after_blank && let Some(title) = line.strip_prefix("> ").or(line.strip_prefix("◆ ")) {
            self.close();
            self.steps.push(step(title.trim()));
            self.activity.clear();
            return;
        }
        let mark = line
            .split_once(' ')
            .filter(|(mark, _)| ["OK", "AVISO", "FALLO", "✓", "⚠", "✗"].contains(mark));
        let text = mark.map_or(line, |(_, text)| text.trim_start());
        let text = [">", "◆", "-", "·", "│", "$", "[sim]"]
            .iter()
            .find_map(|start| text.strip_prefix(start))
            .unwrap_or(text)
            .trim_start();
        if let (Some((mark, _)), Some(step)) = (mark, self.steps.last_mut()) {
            match mark {
                "OK" | "✓" => step.done += 1,
                _ => {
                    let bad = matches!(mark, "FALLO" | "✗");
                    if bad || step.state != StepState::Failed {
                        step.state = if bad {
                            StepState::Failed
                        } else {
                            StepState::Warning
                        };
                    }
                    step.notes.push(Note {
                        text: text.into(),
                        bad,
                    });
                }
            }
        }
        self.activity = text.into();
    }

    pub fn finish(&mut self, failed: bool) {
        self.close();
        self.activity.clear();
        if failed && let Some(step) = self.steps.last_mut() {
            step.state = StepState::Failed;
        }
    }

    fn close(&mut self) {
        if let Some(step) = self.steps.last_mut()
            && step.state == StepState::Running
        {
            step.state = StepState::Done;
        }
    }
}

fn step(title: &str) -> Step {
    Step {
        title: title.into(),
        state: StepState::Running,
        done: 0,
        notes: Vec::new(),
    }
}

/// `12 ok - 1 avisos - 0 fallos`
fn totals(line: &str) -> Option<Totals> {
    let mut parts = line.splitn(3, " - ");
    let mut number = |word: &str| {
        let (number, rest) = parts.next()?.split_once(' ')?;
        rest.starts_with(word).then(|| number.parse().ok())?
    };
    Some(Totals {
        ok: number("ok")?,
        warnings: number("avisos")?,
        failures: number("fallos")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_becomes_steps() {
        let mut progress = Progress::new();
        let text = "> Actualizado a abc1234 · uno\n\n> Paquetes\n  OK     hechos\n  AVISO  falta uno\n\
             \n> Enlaces\n> no es un título\n  FALLO  no pude\n  AVISO  otro\n\n> Resumen:\n  9 ok - 2 avisos - 1 fallos\n";
        for line in text.lines() {
            progress.feed(line);
        }
        progress.finish(false);
        let seen: Vec<_> = progress
            .steps
            .iter()
            .map(|step| (step.title.as_str(), step.state, step.done, step.notes.len()))
            .collect();
        assert_eq!(
            seen,
            [
                ("", StepState::Done, 0, 0),
                ("Paquetes", StepState::Warning, 1, 1),
                ("Enlaces", StepState::Failed, 0, 2),
            ]
        );
        let totals = progress.totals.unwrap();
        assert_eq!((totals.ok, totals.warnings, totals.failures), (9, 2, 1));
    }

    #[test]
    fn a_failed_run_marks_where_it_stopped() {
        let mut progress = Progress::new();
        progress.feed("> bajando");
        assert_eq!(progress.activity, "bajando");
        progress.finish(true);
        assert_eq!(progress.steps[0].state, StepState::Failed);
    }
}
