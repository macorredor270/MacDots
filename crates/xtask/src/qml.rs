use std::{
    fs, io,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{Result, exec, root};

const QT_BIN: &str = "/usr/lib/qt6/bin";

pub fn run() -> Result {
    let shell = root().join("quickshell");
    let files = qml_files(&shell).map_err(|error| error.to_string())?;
    for file in &files {
        let formatted = Command::new(format!("{QT_BIN}/qmlformat"))
            .arg(file)
            .output()
            .map_err(|error| format!("qmlformat: {error}"))?;
        let current = fs::read(file).map_err(|error| error.to_string())?;
        if !formatted.status.success() || formatted.stdout != current {
            return Err(format!("{file:?}: run `cargo xtask format`"));
        }
    }

    let modules = root().join("target/qml");
    let linked = link_modules(&shell, &files, &modules.join("qs")).map_err(|e| e.to_string())?;
    exec(
        Command::new(format!("{QT_BIN}/qmllint"))
            .args(["--max-warnings", "0", "-I"])
            .arg(&modules)
            .args(&linked),
    )?;
    exec(
        Command::new(format!("{QT_BIN}/qmltestrunner"))
            .env("QT_QPA_PLATFORM", "offscreen")
            .env("QML_XHR_ALLOW_FILE_READ", "1")
            .arg("-import")
            .arg(&modules)
            .arg("-input")
            .arg(shell.join("tests")),
    )
}

pub fn format() -> Result {
    let files = qml_files(&root().join("quickshell")).map_err(|error| error.to_string())?;
    exec(
        Command::new(format!("{QT_BIN}/qmlformat"))
            .arg("-i")
            .args(files),
    )
}

fn qml_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        // The folders of `apps/` are links to the ones already collected.
        if path.is_symlink() {
            continue;
        }
        if path.is_dir() {
            files.extend(qml_files(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "qml") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Quickshell builds the `qs.*` modules in memory. Qt's own tools need them on disk, so this
/// links every file into `target/` next to a generated `qmldir`.
fn link_modules(shell: &Path, files: &[PathBuf], out: &Path) -> io::Result<Vec<PathBuf>> {
    if out.exists() {
        fs::remove_dir_all(out)?;
    }
    let shell = shell.canonicalize()?;
    let mut linked = Vec::new();
    for file in files {
        let file = file.canonicalize()?;
        let relative = file.strip_prefix(&shell).unwrap();
        let folder = relative.parent().unwrap();
        fs::create_dir_all(out.join(folder))?;
        let link = out.join(relative);
        symlink(&file, &link)?;
        linked.push(link);

        let name = file.file_stem().unwrap().display().to_string();
        if name.starts_with(char::is_uppercase) {
            let qmldir = out.join(folder).join("qmldir");
            let mut text = match fs::read_to_string(&qmldir) {
                Ok(text) => text,
                Err(_) => {
                    let module = folder.display().to_string().replace('/', ".");
                    format!("module qs.{module}\n")
                }
            };
            if fs::read_to_string(&file)?.contains("pragma Singleton") {
                text += "singleton ";
            }
            text += &format!("{name} 1.0 {name}.qml\n");
            fs::write(qmldir, text)?;
        }
    }
    Ok(linked)
}
