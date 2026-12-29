use std::{fs, path::Path, process::Command};

/// `--simular` goes through every phase and leaves the system alone.
#[test]
fn a_simulation_changes_nothing() {
    let home = std::env::temp_dir().join(format!("macdots-install-{}", std::process::id()));
    fs::create_dir_all(&home).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_macdots-install"))
        .args(["--simular", "--si", "--idioma=es"])
        .env("HOME", &home)
        .env(
            "MACDOTS_REPO",
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        )
        .env("NO_COLOR", "1")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("MACDOTS_GUI")
        .output()
        .unwrap();
    // It does write its log and prepares the GRUB and SDDM themes in its own folder.
    let touched: Vec<_> = [
        ".zshrc",
        ".bashrc",
        ".config/hypr",
        ".config/macdots",
        ".local/bin",
        ".local/share",
        "Pictures",
    ]
    .into_iter()
    .filter(|path| home.join(path).exists())
    .collect();
    fs::remove_dir_all(&home).unwrap();

    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(text.contains("Verificación"), "{text}");
    assert!(touched.is_empty(), "{touched:?}");
}
