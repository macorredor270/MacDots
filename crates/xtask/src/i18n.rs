use std::{collections::BTreeMap, fs};

use crate::{Result, root};

type Catalog = BTreeMap<String, String>;

const LANGUAGES: usize = 12;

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
    if problems.is_empty() {
        println!("i18n: {LANGUAGES} languages, {} keys", base.len());
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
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
    use super::{Catalog, compare};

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
}
