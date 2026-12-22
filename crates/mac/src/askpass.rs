use std::{
    env,
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
};

use macdots_proto::askpass::{Answer, Question, SOCKET};

/// `SUDO_ASKPASS` helper: the shell draws the dialog and sudo reads the password from stdout.
pub fn run() -> Result<(), String> {
    let dir = env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set")?;
    let message = env::args().nth(2).unwrap_or_default();
    ask(PathBuf::from(dir).join(SOCKET), message).map(|password| println!("{password}"))
}

fn ask(socket: PathBuf, message: String) -> Result<String, String> {
    let mut stream =
        UnixStream::connect(&socket).map_err(|error| format!("{}: {error}", socket.display()))?;
    let question = serde_json::to_string(&Question { message }).map_err(|e| e.to_string())?;
    writeln!(stream, "{question}").map_err(|error| error.to_string())?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|error| error.to_string())?;
    let answer: Answer = serde_json::from_str(&line).map_err(|_| "the shell closed the dialog")?;
    answer.password.ok_or_else(|| "cancelled".into())
}

#[cfg(test)]
mod tests {
    use std::{
        env,
        io::{BufRead, BufReader, Write},
        os::unix::net::UnixListener,
        process, thread,
    };

    #[test]
    fn returns_the_password_and_reports_a_cancel() {
        let path = env::temp_dir().join(format!("mac-askpass-{}", process::id()));
        let listener = UnixListener::bind(&path).unwrap();
        let shell = thread::spawn(move || {
            for reply in [r#"{"password":"a\"b ñ"}"#, r#"{"password":null}"#] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut question = String::new();
                BufReader::new(&stream).read_line(&mut question).unwrap();
                assert_eq!(question, "{\"message\":\"sudo\"}\n");
                writeln!(stream, "{reply}").unwrap();
            }
        });
        let accepted = super::ask(path.clone(), "sudo".into());
        let cancelled = super::ask(path.clone(), "sudo".into());
        shell.join().unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(accepted.unwrap(), "a\"b ñ");
        assert!(cancelled.is_err());
    }
}
