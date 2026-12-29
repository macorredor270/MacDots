use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use crate::{Result, root};

type Catalog = BTreeMap<String, String>;

const LANGUAGES: usize = 12;

/// What comes right before a phrase of the installer, in Rust and in the shell scripts.
const RUST_MARKS: [&str; 11] = [
    "frase!(",
    "tr(",
    ".ok(",
    ".aviso(",
    ".fallo(",
    ".nota(",
    ".say(",
    ".pendiente(",
    ".fase(",
    "causa: ",
    "self.marca(",
];
const SHELL_MARKS: [&str; 2] = ["$(t ", "$(marca "];
const SCRIPTS: [&str; 5] = [
    "install.sh",
    "update.sh",
    "scripts/fetch-binaries.sh",
    "scripts/finish-install.sh",
    "scripts/language.sh",
];

/// Every language must have the same keys and the same `{gaps}` as Spanish.
pub fn run() -> Result {
    let dir = root().join("i18n");
    let mut catalogs = BTreeMap::new();
    for entry in fs::read_dir(&dir).map_err(|error| error.to_string())? {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            let text = fs::read_to_string(&path).map_err(|error| error.to_string())?;
            let catalog: Catalog =
                serde_json::from_str(&text).map_err(|error| format!("{path:?}: {error}"))?;
            catalogs.insert(path.file_stem().unwrap().display().to_string(), catalog);
        }
    }
    if catalogs.len() != LANGUAGES {
        return Err(format!(
            "i18n: {} languages, not {LANGUAGES}",
            catalogs.len()
        ));
    }
    let base = catalogs.get("es").ok_or("i18n: es.json is missing")?;
    let problems: Vec<String> = catalogs
        .iter()
        .flat_map(|(language, catalog)| compare(language, base, catalog))
        .collect();
    let phrases = installer()?;
    if problems.is_empty() {
        println!(
            "i18n: {LANGUAGES} languages, {} keys, {phrases} phrases of the installer",
            base.len()
        );
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// Every phrase of the installer is in the table, in every language, and none is left over.
fn installer() -> Result<usize> {
    let read = |path: &Path| {
        fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
    };
    let table = read(&root().join("i18n/install.jsonl"))?;
    let mut problems = Vec::new();
    let mut known = BTreeSet::new();
    for (index, line) in table.lines().enumerate() {
        let row: Vec<String> = serde_json::from_str(line)
            .map_err(|error| format!("install.jsonl:{}: {error}", index + 1))?;
        if row.len() != LANGUAGES || row.iter().any(|text| text.trim().is_empty()) {
            problems.push(format!(
                "install.jsonl:{}: not {LANGUAGES} texts",
                index + 1
            ));
            continue;
        }
        if row.iter().any(|text| gaps(text) != gaps(&row[0])) {
            problems.push(format!("install.jsonl:{}: different gaps", index + 1));
        }
        known.insert(row[0].clone());
    }

    let mut used = BTreeSet::new();
    let mut pending = vec![root().join("crates/install/src")];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).map_err(|error| error.to_string())? {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let text = read(&path)?;
                let code = text.split("#[cfg(test)]").next().unwrap_or_default();
                used.extend(phrases(code, &RUST_MARKS));
                let empty = empty_gaps(code);
                problems.extend(empty.map(|gap| format!("{}: {gap}", path.display())));
                used.extend(notes(code));
            }
        }
    }
    for script in SCRIPTS {
        used.extend(phrases(&read(&root().join(script))?, &SHELL_MARKS));
    }

    let missing = used.difference(&known);
    problems.extend(missing.map(|text| format!("install.jsonl: missing {text:?}")));
    let unused = known.difference(&used);
    problems.extend(unused.map(|text| format!("install.jsonl: not used {text:?}")));
    if problems.is_empty() {
        Ok(known.len())
    } else {
        Err(problems.join("\n"))
    }
}

/// The literals that follow one of the marks, also in both arms of an `if`.
fn phrases(code: &str, marks: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for mark in marks {
        for (at, _) in code.match_indices(mark) {
            // `str(` is not `tr(`.
            let before = code[..at].chars().next_back();
            if !mark.starts_with(['.', '$']) && before.is_some_and(char::is_alphanumeric) {
                continue;
            }
            let rest = code[at + mark.len()..].trim_start();
            if rest.starts_with("if ") {
                let end = rest.find(')').map_or(rest.len(), |_| closing(rest));
                found.extend(literals(&rest[..end]));
            } else if rest.starts_with('"') {
                found.extend(literals(rest).into_iter().next());
            } else if *mark == "$(t " || *mark == "$(marca " {
                found.extend(rest.split([')', ' ']).next().map(Into::into));
            }
        }
    }
    found.retain(|text| text.chars().any(char::is_alphabetic));
    found
}

/// The gaps of a `frase!` that get no value: they would be read as they are written.
fn empty_gaps(code: &str) -> impl Iterator<Item = String> + '_ {
    code.split("frase!(").skip(1).flat_map(|rest| {
        let call = &rest[..closing(rest)];
        let text = literals(call).into_iter().next().unwrap_or_default();
        // The text is written once; a gap with a value, twice.
        let given: Vec<String> = gaps(&text)
            .into_iter()
            .filter(|gap| call.matches(gap).count() < 2)
            .map(|gap| format!("{text:?} without {gap}"))
            .collect();
        given
    })
}

/// Where the parenthesis that was open before `text` closes.
fn closing(text: &str) -> usize {
    let mut open = 1;
    for (at, letter) in text.char_indices() {
        match letter {
            '(' => open += 1,
            ')' => open -= 1,
            _ => {}
        }
        if open == 0 {
            return at;
        }
    }
    text.len()
}

/// The strings of the code, without what surrounds the phrase.
fn literals(code: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut letters = code.chars();
    while letters.by_ref().any(|letter| letter == '"') {
        let mut text = String::new();
        while let Some(letter) = letters.next() {
            match letter {
                '"' => break,
                '\\' => match letters.next() {
                    Some('n') => text.push('\n'),
                    Some(other) => text.push(other),
                    None => {}
                },
                _ => text.push(letter),
            }
        }
        found.push(text.trim().to_string());
    }
    found
}

/// What a fix says after its command: `"df -h   # which one is full"`.
fn notes(code: &str) -> Vec<String> {
    let Some((_, table)) = code.split_once("const TABLA:") else {
        return Vec::new();
    };
    let table = table.split("pub fn reconocer").next().unwrap_or_default();
    literals(table)
        .iter()
        .filter_map(|text| Some(text.rsplit_once(" # ")?.1.trim().to_string()))
        .collect()
}

fn compare(language: &str, base: &Catalog, other: &Catalog) -> Vec<String> {
    let mut problems = Vec::new();
    for (key, text) in base {
        match other.get(key) {
            None => problems.push(format!("{language}: {key} is missing")),
            Some(translated) if gaps(translated) != gaps(text) => {
                problems.push(format!("{language}: {key} has different gaps"));
            }
            Some(_) => {}
        }
    }
    let extra = other.keys().filter(|key| !base.contains_key(*key));
    problems.extend(extra.map(|key| format!("{language}: {key} is not in es")));
    problems
}

fn gaps(text: &str) -> Vec<&str> {
    let mut gaps: Vec<&str> = text
        .split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}'))
        .map(|(name, _)| name)
        .collect();
    gaps.sort_unstable();
    gaps
}

#[cfg(test)]
mod tests {
    use super::{Catalog, RUST_MARKS, compare, notes, phrases};

    fn catalog(entries: &[(&str, &str)]) -> Catalog {
        entries
            .iter()
            .map(|(key, text)| (key.to_string(), text.to_string()))
            .collect()
    }

    #[test]
    fn finds_missing_extra_and_different_gaps() {
        let base = catalog(&[("a", "{x} de {y}"), ("b", "hola")]);
        let same = catalog(&[("a", "{y}: {x}"), ("b", "hello")]);
        let wrong = catalog(&[("a", "{x}"), ("c", "extra")]);
        assert!(compare("en", &base, &same).is_empty());
        assert_eq!(compare("en", &base, &wrong).len(), 3);
    }
    #[test]
    fn finds_the_phrases_of_the_code() {
        let code = r#"ctx.ok("listo"); str("no"); tr(if a { "uno" } else { "dos" }); ctx.nota(x);
            frase!("  {n} \"más\"", n);"#;
        let mut found = phrases(code, &RUST_MARKS);
        found.sort_unstable();
        assert_eq!(found, ["dos", "listo", "uno", "{n} \"más\""]);
        assert_eq!(notes("const TABLA: x = \"ls   # mira\";"), ["mira"]);
    }
}
