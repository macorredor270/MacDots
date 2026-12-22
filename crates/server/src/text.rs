//! Everything that comes from outside goes through here.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

/// One line without control characters or changes of direction.
pub fn clean(value: &Value, most: usize) -> String {
    static HIDDEN: LazyLock<Regex> = LazyLock::new(|| regex(r"\p{C}"));
    let text = value.as_str().unwrap_or_default();
    let text = text.replace(char::is_whitespace, " ");
    let text = HIDDEN.replace_all(&text, "");
    let words: Vec<_> = text.split_whitespace().collect();
    words.join(" ").chars().take(most).collect()
}

/// Several lines, as they were written: spaces at the start are part of the code.
pub fn clean_lines(value: &Value, most: usize) -> String {
    static HIDDEN: LazyLock<Regex> = LazyLock::new(|| regex(r"[\p{C}--\t]"));
    let mut text = String::new();
    let mut empty = 0;
    for line in value.as_str().unwrap_or_default().lines() {
        let line = HIDDEN.replace_all(line, "");
        let line = line.trim_end();
        empty = if line.is_empty() { empty + 1 } else { 0 };
        // Nobody fills the screen of the others with nothing.
        if empty < 2 && !(text.is_empty() && line.is_empty()) {
            text.push_str(line);
            text.push('\n');
        }
    }
    let text: String = text.trim().chars().take(most).collect();
    text.trim_end().into()
}

/// Without folders, and never hidden.
pub fn file_name(name: &str) -> String {
    let name = clean(&name.into(), 200).replace('\\', "/");
    let last = name.rsplit('/').next().unwrap_or_default();
    let last = last.trim_start_matches(['.', ' ']);
    let extra = last.chars().count().saturating_sub(120);
    let name: String = last.chars().skip(extra).collect();
    if name.is_empty() {
        "archivo".into()
    } else {
        name
    }
}

pub fn hexadecimal(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// For the patterns written in this program.
pub fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the pattern is a constant")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{clean, clean_lines, file_name};

    #[test]
    fn leaves_one_visible_line() {
        assert_eq!(clean(&json!("  mi\u{202e}ke\n\ta\u{0} "), 16), "mike a");
        assert_eq!(clean(&json!("ñandú"), 3), "ñan");
        assert_eq!(clean(&json!(["x"]), 9), "");
    }

    #[test]
    fn keeps_the_lines_of_a_message() {
        let text = json!("\n\n```\r\n  a  \n\tb\u{202e}\n\n\n\n```\n\n");
        assert_eq!(clean_lines(&text, 99), "```\n  a\n\tb\n\n```");
        assert_eq!(clean_lines(&json!(" \n\t\n"), 99), "");
        assert_eq!(clean_lines(&json!("ab\ncd"), 3), "ab");
    }

    #[test]
    fn a_name_does_not_escape() {
        assert_eq!(file_name("../../.bashrc"), "bashrc");
        assert_eq!(file_name("a\\..\\ .x"), "x");
        assert_eq!(file_name("../"), "archivo");
        assert_eq!(file_name(&format!("{}.png", "a".repeat(150))).len(), 120);
    }
}
