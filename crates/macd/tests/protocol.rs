use std::{
    env, fs,
    io::Write,
    path::Path,
    process::{self, Command, Stdio},
};

use macdots_proto::message::Event;

#[test]
fn answers_every_request_and_survives_bad_input() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../proto/fixtures/requests");
    let mut input = String::from("not json\n");
    let mut requests = 0;
    for entry in fs::read_dir(fixtures).unwrap() {
        input += &fs::read_to_string(entry.unwrap().path()).unwrap();
        requests += 1;
    }

    // Some requests save files and talk to the desktop: this one has neither.
    let home = env::temp_dir().join(format!("macd-home-{}", process::id()));
    fs::create_dir_all(&home).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_macd"))
        .env_clear()
        .env("HOME", &home)
        // Without it, `Command` still looks in /usr/bin, and these would be real changes.
        .env("PATH", &home)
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
    let saved = fs::read_to_string(home.join(".config/macdots/settings.json")).unwrap();
    fs::remove_dir_all(&home).unwrap();
    assert!(output.status.success());
    assert!(saved.contains("\"gapsIn\""));

    let events: Vec<Event> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|event| !matches!(event, Event::Metrics { .. }))
        .collect();
    assert_eq!(events.len(), requests + 1);
    let errors = events.iter().filter(|e| matches!(e, Event::Error { .. }));
    // Those that need a file, a network or a service that this home does not have.
    assert_eq!(errors.count(), 13);
}

/// The bar and the settings have a daemon each, over the same file.
#[test]
fn two_daemons_saving_at_once_keep_both_changes() {
    let home = env::temp_dir().join(format!("macd-two-{}", process::id()));
    fs::create_dir_all(&home).unwrap();
    let writers = ["gapsIn", "gapsOut"].map(|key| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_macd"))
            .arg("--quiet")
            .env_clear()
            .env("HOME", &home)
            .env("PATH", &home)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let mut input = String::new();
        for value in 1..=20 {
            input += &format!("{{\"type\":\"set_settings\",\"settings\":{{\"{key}\":{value}}}}}\n");
        }
        // Fits in the pipe, so both read it at the same time.
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(input.as_bytes()).unwrap();
        child
    });
    for mut writer in writers {
        assert!(writer.wait().unwrap().success());
    }
    let saved = fs::read_to_string(home.join(".config/macdots/settings.json")).unwrap();
    fs::remove_dir_all(&home).unwrap();
    assert!(saved.contains("\"gapsIn\": 20"), "{saved}");
    assert!(saved.contains("\"gapsOut\": 20"), "{saved}");
}
