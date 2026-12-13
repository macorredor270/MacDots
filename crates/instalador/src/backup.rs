//! Copia de seguridad antes de enlazar.

use std::fs;
use std::path::{Path, PathBuf};

use crate::ctx::{Ctx, BINARIOS};

const RUTAS: [&str; 21] = [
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
    args.extend(hay);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    if ctx.run("tar", &refs, false) {
        ctx.ok(&format!("copia completa: {}", tar.display()));
        ctx.nota("para restaurarla: tar -C ~ -xzf ~/.dotfiles-backup-FECHA.tar.gz");
        Ok(())
    } else {
        ctx.fallo("no se pudo hacer la copia de seguridad: no sigo para no perder nada");
        Err("fallo en la copia de seguridad".to_string())
    }
}
