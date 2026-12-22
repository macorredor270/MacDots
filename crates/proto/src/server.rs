//! Address of the MacDots server: chat, reports and compatibility.

use std::fs;

use crate::paths;

/// The one of the user, or the one that comes with MacDots.
pub fn url() -> Option<String> {
    [
        paths::config_dir().map(|dir| dir.join("community.url")),
        paths::project_dir().map(|dir| dir.join("config/community.url")),
    ]
    .into_iter()
    .flatten()
    .filter_map(|path| fs::read_to_string(path).ok())
    .find_map(|text| read(&text))
}

fn read(text: &str) -> Option<String> {
    let line = text.lines().map(str::trim).find(|line| {
        (line.starts_with("https://") || line.starts_with("http://"))
            && !line.contains(char::is_whitespace)
    })?;
    Some(line.trim_end_matches('/').into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn skips_comments_and_the_last_slash() {
        assert_eq!(
            super::read("# x\nhttps://a.b/\n").as_deref(),
            Some("https://a.b")
        );
        assert_eq!(super::read("# https://a.b\nftp://c\n"), None);
    }
}
