//! Requests to the community server. `curl` reads the key from its input: arguments are public.

use std::{
    io::Write,
    path::Path,
    process::{Child, Command, Stdio},
};

use macdots_proto::{chat::Notice, server};
use serde_json::Value;

use super::{files::MAX_FILE, keys};

/// The server said no. Without a code, it did not answer.
#[derive(Debug, Default)]
pub struct Refusal {
    pub code: u16,
    pub reason: String,
    pub wait: u64,
}

pub enum Body<'a> {
    Empty,
    Json(&'a Value),
    /// With its encrypted name, if it has one.
    File(&'a Path, Option<&'a str>),
}

pub fn call(method: &str, route: &str, body: &Body) -> Result<Value, Refusal> {
    let mut command = curl();
    command.args(["-X", method]);
    match body {
        Body::Empty => {}
        Body::Json(_) => {
            command.args(["-H", "Content-Type: application/json"]);
        }
        Body::File(path, sealed) => {
            command.args(["-H", "Content-Type: application/octet-stream"]);
            if let Some(name) = sealed {
                command.arg("-H").arg(format!("X-Nombre-Cifrado: {name}"));
            }
            command.arg("-T").arg(path);
        }
    }
    // Hours for a large file on a slow line, but not a dead one.
    let limits: &[&str] = match body {
        Body::File(..) => &["--speed-limit", "1000", "--speed-time", "30"],
        _ => &["--max-time", "30"],
    };
    let input = match body {
        Body::Json(json) => format!("data-raw = {}\n", quoted(&json.to_string())),
        _ => String::new(),
    };
    let answer = run(command.args(limits), route, &input).ok_or_else(Refusal::default)?;
    read(&answer)
}

/// Leaves the answer in a file.
pub fn download(route: &str, target: &Path, most: u64) -> Result<(), Refusal> {
    let mut command = curl();
    command
        .args(["--speed-limit", "1000", "--speed-time", "30"])
        .arg("--max-filesize")
        .arg(most.to_string())
        .arg("-o")
        .arg(target);
    let answer = run(&mut command, route, "").ok_or_else(Refusal::default)?;
    read(&answer).map(drop)
}

/// The events of the server, which never end.
pub fn listen() -> Option<Child> {
    let mut command = curl();
    command
        .args(["-N", "--keepalive-time", "15"])
        .args(["-w", "\nHTTP %{http_code}\n"])
        .arg(format!("{}/eventos", server::url()?));
    start(&mut command, "")
}

fn curl() -> Command {
    let mut command = Command::new("curl");
    command
        .args(["-sS", "--connect-timeout", "8", "-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    command
}

fn start(command: &mut Command, options: &str) -> Option<Child> {
    let account = keys::account()
        .inspect_err(|error| eprintln!("macd: chat: {error}"))
        .ok()?;
    let mut child = command.spawn().ok()?;
    let config = format!("header = \"Authorization: Bearer {account}\"\n{options}");
    // It can end without reading it: its code tells.
    let _ = child.stdin.take()?.write_all(config.as_bytes());
    Some(child)
}

/// As a value of its configuration.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn run(command: &mut Command, route: &str, input: &str) -> Option<String> {
    command
        .args(["-w", "\n%{http_code}"])
        .arg(server::url()? + route);
    let child = start(command, input)?;
    let output = child.wait_with_output().ok()?;
    // A refusal halfway through an upload also has a code.
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn read(answer: &str) -> Result<Value, Refusal> {
    let (body, code) = answer.rsplit_once('\n').unwrap_or_default();
    let code = code.trim().parse().unwrap_or(0);
    let json: Value = serde_json::from_str(body).unwrap_or_default();
    if code == 200 {
        return Ok(json);
    }
    Err(Refusal {
        code,
        reason: json["error"].as_str().unwrap_or_default().into(),
        wait: json["espera"].as_u64().unwrap_or(0),
    })
}

impl Refusal {
    /// A new account has to wait: the countdown tells, not a sentence.
    pub fn is_new_account(&self) -> bool {
        self.reason.contains("cuenta nueva")
    }

    pub fn notice(&self) -> Notice {
        let reasons = [
            ("límite de hoy", "daily"),
            ("lleno", "full"),
            ("ya no se puede editar", "late"),
            ("no existe ese mensaje", "gone"),
            ("ya lo has enviado", "repeated"),
        ];
        let known = reasons
            .iter()
            .find(|(reason, _)| self.reason.contains(reason));
        match (known, self.code) {
            (Some((_, text)), _) => notice(text, &[]),
            (_, 413) => notice("large", &[&(MAX_FILE / 1024 / 1024).to_string()]),
            (_, 429) => notice("wait", &[&self.wait.max(1).to_string()]),
            (_, 403) => notice("refused", &[]),
            _ => notice("offline", &[]),
        }
    }
}

pub fn notice(text: &str, values: &[&str]) -> Notice {
    Notice {
        text: text.into(),
        values: values.iter().map(ToString::to_string).collect(),
    }
}

/// For a value inside an address.
pub fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'_' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{encoded, notice, read};

    #[test]
    fn understands_what_the_server_says() {
        assert_eq!(read("{\"a\":1}\n200").unwrap()["a"], 1);
        let refused = read("{\"error\":\"espera un poco\",\"espera\":5}\n429").unwrap_err();
        assert_eq!(refused.notice(), notice("wait", &["5"]));
        let repeated = read("{\"error\":\"ese mensaje ya lo has enviado\"}\n429").unwrap_err();
        assert_eq!(repeated.notice(), notice("repeated", &[]));
        assert_eq!(read("\n000").unwrap_err().notice(), notice("offline", &[]));
    }

    #[test]
    fn a_name_cannot_add_parameters() {
        assert_eq!(encoded("a&para=ñ.png"), "a%26para%3D%C3%B1.png");
    }
}
