mod health;

use crate::{moderation, reports};

const NOT_IMPLEMENTED: &str = "501 Not Implemented";

/// Answers a request line with a status and a JSON body.
pub fn answer(request: &str) -> (&'static str, String) {
    let mut parts = request.split(' ');
    match (parts.next(), parts.next()) {
        (Some("GET"), Some(macdots_proto::chat_api::HEALTH)) => ("200 OK", health::body()),
        (_, Some(path)) if moderation::owns(path) || reports::owns(path) => {
            (NOT_IMPLEMENTED, "{}".into())
        }
        _ => ("404 Not Found", "{}".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::answer;

    #[test]
    fn picks_the_status() {
        assert_eq!(answer("GET /salud HTTP/1.1").1, r#"{"ok":true}"#);
        assert_eq!(answer("POST /admin HTTP/1.1").0, "501 Not Implemented");
        assert_eq!(answer("GET / HTTP/1.1").0, "404 Not Found");
        assert_eq!(answer("").0, "404 Not Found");
    }
}
