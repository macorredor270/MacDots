//! Requests to other servers, with `curl`: here there is no TLS. Everything goes through its input, not as arguments.

use std::{
    env,
    io::{Error, Result, Write},
    process::{Command, Stdio},
};

use serde_json::{Value, json};

pub struct Remote {
    pub base: String,
    pub token: String,
    pub headers: &'static [&'static str],
}

impl Remote {
    pub fn community() -> Self {
        let port = env::var("PUERTO").unwrap_or_else(|_| "8787".into());
        Self {
            base: env::var("COMUNIDAD").unwrap_or_else(|_| format!("http://127.0.0.1:{port}")),
            token: env::var("ADMIN_TOKEN").unwrap_or_default(),
            headers: &[],
        }
    }

    pub fn admin(&self, action: &str, number: &Value, text: &Value) -> Result<Value> {
        let order = json!({ "accion": action, "n": number, "texto": text });
        self.post("/admin", &order)
    }

    pub fn post(&self, route: &str, body: &Value) -> Result<Value> {
        let mut options = vec![
            ("url", self.base.trim_end_matches('/').to_string() + route),
            ("header", format!("Authorization: Bearer {}", self.token)),
            ("header", "Content-Type: application/json".into()),
            ("user-agent", "macdots-avisador".into()),
            ("data-raw", body.to_string()),
        ];
        options.extend(self.headers.iter().map(|line| ("header", (*line).into())));
        run(&options)
    }

    pub fn healthy(&self) -> Result<Value> {
        run(&[("url", format!("{}/salud", self.base))])
    }
}

fn run(options: &[(&str, String)]) -> Result<Value> {
    let mut child = Command::new("curl")
        .args(["-sS", "--max-time", "20", "-w", "\n%{http_code}", "-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let config: String = options
        .iter()
        .map(|(name, value)| format!("{name} = {}\n", quoted(value)))
        .collect();
    if let Some(mut input) = child.stdin.take() {
        input.write_all(config.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let (body, code) = text.rsplit_once('\n').unwrap_or_default();
    if !code.starts_with('2') {
        let body: String = body.chars().take(300).collect();
        return Err(Error::other(format!("{code}: {body}")));
    }
    Ok(serde_json::from_str(body)?)
}

/// As a value of a configuration file of curl.
fn quoted(text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", text.replace('\n', "\\n").replace('\r', "\\r"))
}

#[cfg(test)]
mod tests {
    use super::quoted;

    #[test]
    fn a_value_does_not_add_options() {
        assert_eq!(quoted("a\"\nurl=\\x"), "\"a\\\"\\nurl=\\\\x\"");
    }
}
