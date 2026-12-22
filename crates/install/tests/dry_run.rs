use std::{fs, process::Command};

fn install() -> Command {
    Command::new(env!("CARGO_BIN_EXE_macdots-install"))
}

#[test]
fn dry_run_changes_nothing() {
    let home = std::env::temp_dir().join(format!("macdots-install-{}", std::process::id()));
    fs::create_dir_all(&home).unwrap();
    let output = install()
        .arg("--dry-run")
        .env("HOME", &home)
        .env_remove("XDG_CONFIG_HOME")
        .output()
        .unwrap();
    let files = fs::read_dir(&home).unwrap().count();
    fs::remove_dir(&home).unwrap();

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("[14/14]"));
    assert_eq!(files, 0);
}

#[test]
fn refuses_to_install() {
    assert!(!install().status().unwrap().success());
}
