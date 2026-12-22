//! What someone who copies the files of the chat finds.

use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
};

use serde_json::{Value, json};

const ACCOUNT: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const IDENTITY: &str = "AGE-SECRET-KEY-1TEST";
const PASSWORD: &str = "una clave larga";

fn ask(home: &Path, requests: &[Value]) -> Vec<Value> {
    // One at a time: each one in its thread.
    let mut answers = Vec::new();
    let input: String = requests.iter().map(|line| format!("{line}\n")).collect();
    let mut child = Command::new(env!("CARGO_BIN_EXE_macd"))
        .arg("--quiet")
        .env_clear()
        .env("HOME", home)
        .env("PATH", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    for line in String::from_utf8(output.stdout).unwrap().lines() {
        let answer: Value = serde_json::from_str(line).unwrap();
        if answer["type"] == "chat_done" {
            answers.push(answer);
        }
    }
    answers
}

fn protect(home: &Path, current: &str, password: &str) -> Value {
    let order = json!({ "type": "protect_chat", "current": current, "password": password });
    ask(home, &[order]).remove(0)
}

fn unlock(home: &Path, password: &str) -> Value {
    ask(
        home,
        &[json!({ "type": "unlock_chat", "password": password })],
    )
    .remove(0)
}

fn everything(dir: &PathBuf) -> String {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect()
}

#[test]
fn the_files_of_the_chat_ask_for_the_password() {
    let home = env::temp_dir().join(format!("macd-vault-{}", process::id()));
    let dir = home.join(".local/state/macdots/comunidad");
    fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| fs::write(dir.join(name), text).unwrap();
    write("clave", ACCOUNT);
    write("cabecera", &format!("Authorization: Bearer {ACCOUNT}"));
    write("age.txt", IDENTITY);
    write("leido.json", r#"{"0011223344556677":5}"#);

    assert_eq!(protect(&home, "", "corta")["notice"]["text"], "short");
    assert_eq!(protect(&home, "", PASSWORD)["ok"], true);
    let seen = everything(&dir);
    for secret in [ACCOUNT, IDENTITY, "0011223344556677", PASSWORD] {
        assert!(!seen.contains(secret), "{secret}: {seen}");
    }

    assert_eq!(unlock(&home, "otra clave")["notice"]["text"], "password");
    assert_eq!(unlock(&home, PASSWORD)["ok"], true);
    assert_eq!(
        protect(&home, "otra clave", "")["notice"]["text"],
        "password"
    );
    assert_eq!(protect(&home, PASSWORD, "otra más larga")["ok"], true);
    assert_eq!(unlock(&home, PASSWORD)["ok"], false);

    assert_eq!(protect(&home, "otra más larga", "")["ok"], true);
    assert_eq!(fs::read_to_string(dir.join("clave")).unwrap(), ACCOUNT);
    assert_eq!(fs::read_to_string(dir.join("age.txt")).unwrap(), IDENTITY);
    assert!(!dir.join("cifrado.json").exists());
    fs::remove_dir_all(&home).unwrap();
}
