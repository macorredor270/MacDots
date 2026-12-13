//! Enlaces de configuración, copias ajustadas por equipo y binarios.

use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::ctx::{copiar_con_permisos, which, Ctx, BINARIOS};

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk_files(&p, out);
        } else if p.is_file() {
            out.push(p);
        }
    }
}

fn archivos(dir: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    walk_files(dir, &mut v);
    v.sort();
    v
}

fn contenido_ajustado(ctx: &Ctx, from: &Path) -> Option<String> {
    let original = fs::read_to_string(from).ok()?;
    let mut texto = original.clone();
    if texto.contains("@HOME@") {
        texto = texto.replace("@HOME@", &ctx.home.to_string_lossy());
    }
    if let Some(dev) = &ctx.hwmon {
        let aguja = "\"hwmon-path\": \"/sys/class/hwmon/hwmon1/temp1_input\"";
        let nuevo = format!("\"hwmon-path-abs\": \"{dev}\", \"input-filename\": \"temp1_input\"");
        texto = texto.replace(aguja, &nuevo);
    }
    if from
        .to_string_lossy()
        .ends_with("config/waybar/config.jsonc")
        && !ctx.es_portatil
    {
        texto = texto.replace("    \"group/energia\", // @BATERIA@\n", "");
    }
    if texto != original {
        Some(texto)
    } else {
        None
    }
}

pub fn respaldar(ctx: &mut Ctx, path: &Path) {
    if !path.exists() && !path.is_symlink() {
        return;
    }
    if ctx.opts.simular {
        println!(
            "  [sim] apartar {} en {}",
            path.display(),
            ctx.backup_dir.display()
        );
        return;
    }
    let rel = path.strip_prefix("/").unwrap_or(path);
    let dst = ctx.backup_dir.join(rel);
    if let Some(dir) = dst.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Err(e) = fs::rename(path, &dst) {
        ctx.aviso(&format!("no pude apartar {}: {e}", path.display()));
    }
}

pub fn enlazar(ctx: &mut Ctx, from: &Path, to: &Path) {
    if let Some(contenido) = contenido_ajustado(ctx, from) {
        let igual = fs::read_to_string(to)
            .map(|t| t == contenido)
            .unwrap_or(false);
        if igual && !to.is_symlink() {
            return;
        }
        if ctx.opts.simular {
            println!("  [sim] copiar ajustado {}", to.display());
            return;
        }
        respaldar(ctx, to);
        if let Some(dir) = to.parent() {
            if let Err(e) = fs::create_dir_all(dir) {
                ctx.aviso(&format!("no pude crear {}: {e}", dir.display()));
                return;
            }
        }
        if let Err(e) = fs::write(to, contenido) {
            ctx.aviso(&format!("no pude escribir {}: {e}", to.display()));
            return;
        }
        if let Ok(md) = fs::metadata(from) {
            let _ = fs::set_permissions(to, fs::Permissions::from_mode(md.permissions().mode()));
        }
        ctx.apuntar(to);
        ctx.nota(&format!(
            "copiado con ajustes de este equipo: {}",
            to.display()
        ));
        return;
    }

    let source = fs::canonicalize(from).unwrap_or_else(|_| from.to_path_buf());
    if let Ok(meta) = fs::symlink_metadata(to) {
        if meta.file_type().is_symlink()
            && fs::read_link(to).ok().as_deref() == Some(source.as_path())
        {
            return;
        }
    }
    if ctx.opts.simular {
        println!("  [sim] enlazar {} → {}", to.display(), source.display());
        return;
    }
    respaldar(ctx, to);
    if let Some(dir) = to.parent() {
        if let Err(e) = fs::create_dir_all(dir) {
            ctx.aviso(&format!("no pude crear {}: {e}", dir.display()));
            return;
        }
    }
    if let Err(e) = symlink(&source, to) {
        ctx.aviso(&format!("no pude enlazar {}: {e}", to.display()));
        return;
    }
    ctx.apuntar(to);
}

pub fn fase_enlaces(ctx: &mut Ctx) {
    if !ctx.quiere("enlaces") {
        return;
    }
    ctx.fase("Enlaces de configuración");
    let config = ctx.repo.join("config");
    let mut n = 0u32;

    for f in archivos(&config) {
        let rel = match f.strip_prefix(&config) {
            Ok(r) => r,
            Err(_) => continue,
        };
        if rel.to_string_lossy() == "mimeapps.list"
            && ctx.home.join(".config/mimeapps.list").exists()
        {
            continue;
        }
        let dst = ctx.home.join(".config").join(rel);
        let antes = dst.exists() || dst.is_symlink();
        enlazar(ctx, &f, &dst);
        if !antes {
            n += 1;
        }
    }

    enlazar(
        ctx,
        &ctx.repo.join("shell/.zshrc"),
        &ctx.home.join(".zshrc"),
    );
    enlazar(
        ctx,
        &ctx.repo.join("shell/.bashrc"),
        &ctx.home.join(".bashrc"),
    );

    let share = ctx.repo.join("local-share");
    if share.is_dir() {
        for f in archivos(&share) {
            if f.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            if let Some(name) = f.file_name() {
                enlazar(
                    ctx,
                    &f,
                    &ctx.home.join(".local/share/applications").join(name),
                );
            }
        }
    }

    instalar_binarios(ctx);
    enlazar_claude(ctx);

    for d in [
        "Pictures/wallpapers",
        "Pictures/Screenshots",
        "Descargas",
        ".local/state",
    ] {
        if !ctx.opts.simular {
            let _ = fs::create_dir_all(ctx.home.join(d));
        }
    }

    if !ctx.opts.simular {
        let avatar = ctx.home.join("Pictures/avatar.png");
        if !avatar.exists() && which("magick").is_some() {
            let inicial = std::env::var("USER")
                .unwrap_or_else(|_| "u".to_string())
                .chars()
                .next()
                .unwrap_or('u')
                .to_string();
            let avatar_s = avatar.to_string_lossy().to_string();
            let ok = ctx.run(
                "magick",
                &[
                    "-size",
                    "256x256",
                    "xc:#2b2b2b",
                    "-fill",
                    "#d0d0d0",
                    "-gravity",
                    "center",
                    "-pointsize",
                    "120",
                    "-annotate",
                    "0",
                    inicial.as_str(),
                    avatar_s.as_str(),
                ],
                false,
            );
            if ok {
                ctx.apuntar(&avatar);
                ctx.nota("avatar de ejemplo en ~/Pictures/avatar.png (cámbialo por el tuyo)");
            }
        }
    }

    if !ctx.opts.simular {
        let wallpapers = archivos(&ctx.repo.join("wallpapers"));
        for f in wallpapers {
            let ext = f
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            if !["png", "jpg", "jpeg", "webp"].contains(&ext.as_str()) {
                continue;
            }
            let Some(name) = f.file_name() else { continue };
            let dst = ctx.home.join("Pictures/wallpapers").join(name);
            if dst.exists() {
                continue;
            }
            if copiar_con_permisos(&f, &dst).is_ok() {
                ctx.apuntar(&dst);
            }
        }
    }

    let samples = ctx.repo.join("samples");
    if samples.is_dir() {
        let dst_dir = ctx.home.join("Pictures/wallpapers/samples");
        if !ctx.opts.simular {
            let _ = fs::create_dir_all(&dst_dir);
        }
        for f in archivos(&samples) {
            let ext = f
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            if !["png", "jpg", "jpeg", "webp"].contains(&ext.as_str()) {
                continue;
            }
            let Some(name) = f.file_name() else { continue };
            let dst = dst_dir.join(name);
            if dst.exists() {
                continue;
            }
            if !ctx.opts.simular && copiar_con_permisos(&f, &dst).is_ok() {
                ctx.apuntar(&dst);
            }
        }
        ctx.nota("muestras en ~/Pictures/wallpapers/samples (carpeta «samples» en el selector)");
    }

    ctx.ok(&format!("enlaces: {n} nuevos o actualizados"));
    if ctx.backup_dir.is_dir() {
        ctx.ok(&format!(
            "copias de lo anterior en {}",
            ctx.backup_dir.display()
        ));
    }
    let path = std::env::var("PATH").unwrap_or_default();
    if !path
        .split(':')
        .any(|p| p == ctx.home.join(".local/bin").to_string_lossy())
    {
        ctx.aviso("~/.local/bin no está en PATH (lo añade .zshrc al abrir una terminal nueva)");
    }
}

pub fn instalar_binarios(ctx: &mut Ctx) {
    let built = ctx.repo.join("target/release/mac");
    if !built.is_file() {
        if ctx.opts.simular {
            ctx.nota("[sim] compilaría MAC con cargo build --release -p mac");
            return;
        }
        let manifest = ctx.repo.join("Cargo.toml").to_string_lossy().to_string();
        if !ctx.run(
            "cargo",
            &[
                "build",
                "--release",
                "-p",
                "mac",
                "--manifest-path",
                manifest.as_str(),
            ],
            false,
        ) {
            ctx.aviso("no pude compilar MAC; revisa cargo");
            return;
        }
    }
    if !built.is_file() {
        ctx.aviso("falta target/release/mac");
        return;
    }

    let dst = ctx.home.join(".local/bin/mac");
    let mismo = fs::read(&built)
        .ok()
        .zip(fs::read(&dst).ok())
        .map(|(a, b)| a == b)
        .unwrap_or(false);
    if !mismo {
        if ctx.opts.simular {
            println!("  [sim] instalar {}", dst.display());
        } else {
            respaldar(ctx, &dst);
            if let Err(e) = copiar_con_permisos(&built, &dst) {
                ctx.aviso(&e);
                return;
            }
            ctx.apuntar(&dst);
        }
    }

    for nombre in BINARIOS {
        let enlace = ctx.home.join(".local/bin").join(nombre);
        if fs::symlink_metadata(&enlace)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
            && fs::read_link(&enlace).ok() == Some(dst.clone())
        {
            continue;
        }
        if ctx.opts.simular {
            println!("  [sim] enlazar {} → mac", enlace.display());
            continue;
        }
        respaldar(ctx, &enlace);
        if let Some(dir) = enlace.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Err(e) = symlink(&dst, &enlace) {
            ctx.aviso(&format!("no pude enlazar {}: {e}", enlace.display()));
            continue;
        }
        ctx.apuntar(&enlace);
    }
}

fn enlazar_claude(ctx: &mut Ctx) {
    let src = ctx.repo.join("extras/claude");
    if !src.is_dir() {
        return;
    }
    let dst = ctx.home.join(".claude");
    if !ctx.opts.simular {
        let _ = fs::create_dir_all(&dst);
    }
    for rel in [
        "settings.json",
        "CLAUDE.md",
        "agents",
        "commands",
        "skills",
        "themes",
        "hooks",
        "scripts",
    ] {
        let from = src.join(rel);
        if from.exists() {
            enlazar(ctx, &from, &dst.join(rel));
        }
    }
    ctx.ok("Claude Code: configuración enlazada sin datos personales");
}

fn destino_en_repo(repo: &Path, target: &Path) -> Option<PathBuf> {
    let s = target.to_string_lossy();
    let parts: Vec<&str> = s.split('/').filter(|p| !p.is_empty()).collect();
    for i in 0..parts.len() {
        let tail = parts[i..].join("/");
        if tail.is_empty() {
            continue;
        }
        let cand = repo.join(&tail);
        if cand.exists() {
            return Some(cand);
        }
    }
    None
}

fn walk_links(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth == 0 {
        return;
    }
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(meta) = fs::symlink_metadata(&p) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            out.push(p);
        } else if meta.is_dir() {
            walk_links(&p, depth - 1, out);
        }
    }
}

pub fn enlaces_rotos(ctx: &Ctx) -> Vec<PathBuf> {
    let mut links = Vec::new();
    for base in [
        ctx.home.join(".config"),
        ctx.home.join(".local/bin"),
        ctx.home.join(".local/share/applications"),
    ] {
        walk_links(&base, 6, &mut links);
    }
    if let Ok(rd) = fs::read_dir(&ctx.home) {
        for e in rd.flatten() {
            let p = e.path();
            if fs::symlink_metadata(&p)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
            {
                links.push(p);
            }
        }
    }
    let mut set = HashSet::new();
    for link in links {
        let target = match fs::read_link(&link) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let target = if target.is_absolute() {
            target
        } else {
            link.parent().unwrap_or(Path::new("/")).join(target)
        };
        if !link.exists() && destino_en_repo(&ctx.repo, &target).is_some() {
            set.insert(link);
        }
    }
    let mut v: Vec<PathBuf> = set.into_iter().collect();
    v.sort();
    v
}
