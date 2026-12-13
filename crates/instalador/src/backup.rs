//! Copia de seguridad antes de enlazar.

use std::fs;
use std::path::{Path, PathBuf};

use crate::ctx::{Ctx, BINARIOS};

const RUTAS: [&str; 24] = [
    ".config/fish",
    ".config/macdots",
    ".config/qt6ct",
    ".config/hypr",
    ".config/rofi",
    ".config/kitty",
    ".config/mako",
    ".config/fastfetch",
    ".config/pipewire",
    ".config/gtk-3.0",
    ".config/gtk-4.0",
    ".config/starship.toml",
    ".config/mimeapps.list",
    ".zshrc",
    ".bashrc",
    ".local/state/fondos",
    ".claude/settings.json",
    ".claude/CLAUDE.md",
    ".claude/agents",
    ".claude/commands",
    ".claude/skills",
    ".claude/themes",
    ".claude/hooks",
    ".claude/scripts",
];

fn tars(home: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(home)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    let n = p.file_name().unwrap_or_default().to_string_lossy();
                    n.starts_with(".dotfiles-backup-") && n.ends_with(".tar.gz")
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// `tar -h` sigue los enlaces y falla con los rotos: se listan para excluirlos.
fn enlaces_colgantes(dir: &Path, rel: String, depth: usize, out: &mut Vec<String>) {
    let Ok(meta) = fs::symlink_metadata(dir) else {
        return;
    };
    if meta.file_type().is_symlink() && !dir.exists() {
        out.push(rel);
    } else if dir.is_dir() && depth > 0 {
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let hijo = format!("{rel}/{}", e.file_name().to_string_lossy());
            enlaces_colgantes(&e.path(), hijo, depth - 1, out);
        }
    }
}

fn escapar_glob(ruta: &str) -> String {
    ruta.chars()
        .flat_map(|c| {
            let barra = matches!(c, '*' | '?' | '[' | '\\').then_some('\\');
            barra.into_iter().chain([c])
        })
        .collect()
}

pub fn fase_copia(ctx: &mut Ctx) -> Result<(), String> {
    if !ctx.quiere("copia") {
        return Ok(());
    }
    ctx.fase("Copia de seguridad");
    let existentes = tars(&ctx.home);
    if ctx.applied.exists() && !existentes.is_empty() {
        ctx.ok("ya existe la copia de antes de la primera instalación: no se acumulan más");
        return Ok(());
    }

    let mut hay: Vec<String> = Vec::new();
    for rel in RUTAS {
        if ctx.home.join(rel).exists() {
            hay.push(rel.to_string());
        }
    }
    for nombre in BINARIOS.iter().chain(["mac"].iter()) {
        if ctx.home.join(".local/bin").join(nombre).exists() {
            hay.push(format!(".local/bin/{nombre}"));
        }
    }
    if hay.is_empty() {
        ctx.ok("no hay configuraciones previas que guardar");
        return Ok(());
    }

    let tar = ctx
        .home
        .join(format!(".dotfiles-backup-{}.tar.gz", ctx.stamp));
    let home_s = ctx.home.to_string_lossy().to_string();
    let tar_s = tar.to_string_lossy().to_string();
    let mut args: Vec<String> = vec![
        "-C".into(),
        home_s,
        "-czhf".into(),
        tar_s.clone(),
        "--exclude=*/bak".into(),
        "--exclude=*.bak*".into(),
        "--exclude=*/node_modules".into(),
    ];
    let mut rotos = Vec::new();
    for rel in &hay {
        enlaces_colgantes(&ctx.home.join(rel), rel.clone(), 8, &mut rotos);
    }
    if !rotos.is_empty() {
        ctx.nota(&format!(
            "enlaces rotos fuera de la copia: {}",
            rotos.join(" ")
        ));
    }
    args.extend(
        rotos
            .iter()
            .map(|r| format!("--exclude={}", escapar_glob(r))),
    );
    args.extend(hay);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    if ctx.run("tar", &refs, false) {
        ctx.ok(&format!("copia completa: {}", tar.display()));
        ctx.nota("para restaurarla: tar -C ~ -xzf ~/.dotfiles-backup-FECHA.tar.gz");
        Ok(())
    } else {
        let _ = fs::remove_file(&tar);
        ctx.fallo("no se pudo hacer la copia de seguridad: no sigo para no perder nada");
        Err("fallo en la copia de seguridad".to_string())
    }
}
