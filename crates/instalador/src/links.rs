//! Enlaces de configuración, copias ajustadas por equipo y binarios.

use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::symlink;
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
    if !original.contains("@HOME@") {
        return None;
    }
    Some(original.replace("@HOME@", &ctx.home.to_string_lossy()))
}

/// Aparta lo que haya en `path`. Devuelve `false` si sigue ahí.
pub fn respaldar(ctx: &mut Ctx, path: &Path) -> bool {
    if !path.exists() && !path.is_symlink() {
        return true;
    }
    if ctx.opts.simular {
        println!(
            "  [sim] apartar {} en {}",
            path.display(),
            ctx.backup_dir.display()
        );
        return true;
    }
    let rel = path.strip_prefix("/").unwrap_or(path);
    let dst = ctx.backup_dir.join(rel);
    if let Some(dir) = dst.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Err(e) = fs::rename(path, &dst) {
        ctx.fallo(&format!("no pude apartar {}: {e}", path.display()));
        return false;
    }
    true
}

/// Crea el sustituto junto a `to` y solo si sale bien aparta el original.
/// Con el disco lleno o sin permisos, lo que había queda intacto.
pub fn sustituir(
    ctx: &mut Ctx,
    to: &Path,
    crear: impl FnOnce(&Path) -> std::io::Result<()>,
) -> bool {
    let (Some(dir), Some(nombre)) = (to.parent(), to.file_name()) else {
        return false;
    };
    let tmp = dir.join(format!(".{}.mac-tmp", nombre.to_string_lossy()));
    let _ = fs::remove_file(&tmp);
    if let Err(e) = fs::create_dir_all(dir).and_then(|()| crear(&tmp)) {
        let _ = fs::remove_file(&tmp);
        ctx.fallo(&format!("no pude crear {}: {e}", to.display()));
        return false;
    }
    if !respaldar(ctx, to) {
        let _ = fs::remove_file(&tmp);
        return false;
    }
    if let Err(e) = fs::rename(&tmp, to) {
        let _ = fs::remove_file(&tmp);
        ctx.fallo(&format!("no pude instalar {}: {e}", to.display()));
        return false;
    }
    true
}

/// ¿`to` cae dentro del repo porque alguna carpeta intermedia es un enlace?
/// Apartarlo o escribirlo modificaría los originales.
fn dentro_del_repo(repo: &Path, to: &Path) -> bool {
    let Ok(repo) = fs::canonicalize(repo) else {
        return false;
    };
    to.parent()
        .and_then(|d| fs::canonicalize(d).ok())
        .is_some_and(|d| d.starts_with(repo))
}

pub fn enlazar(ctx: &mut Ctx, from: &Path, to: &Path) {
    // El proyecto ya está en el propio destino (p. ej. clonado en esa carpeta).
    if !to.is_symlink() && to.exists() && fs::canonicalize(to).ok() == fs::canonicalize(from).ok() {
        return;
    }
    if dentro_del_repo(&ctx.repo, to) {
        let mismo = fs::canonicalize(to).ok() == fs::canonicalize(from).ok();
        if !mismo || contenido_ajustado(ctx, from).is_some() {
            ctx.aviso(&format!(
                "{} está dentro del repo por un enlace de carpeta: no lo toco",
                to.display()
            ));
        }
        return;
    }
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
        let escrito = sustituir(ctx, to, |tmp| {
            fs::write(tmp, contenido)?;
            fs::set_permissions(tmp, fs::metadata(from)?.permissions())
        });
        if !escrito {
            return;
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
    if !sustituir(ctx, to, |tmp| symlink(&source, tmp)) {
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
            // Las entradas del menú y sus iconos, cada cosa en su sitio.
            let destino = match f.extension().and_then(|e| e.to_str()) {
                Some("desktop") => ".local/share/applications",
                Some("svg") => ".local/share/icons/hicolor/scalable/apps",
                _ => continue,
            };
            if let Some(name) = f.file_name() {
                enlazar(ctx, &f, &ctx.home.join(destino).join(name));
            }
        }
    }

    // Ruta fija que apunta al proyecto esté donde esté: la usan el arranque de
    // Hyprland y lo que no puede deducirla por sí mismo.
    let fijo = ctx.home.join(".local/share/macdots");
    enlazar(ctx, &ctx.repo.clone(), &fijo);

    retirar_huerfanos(ctx);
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

    retirar_avatar_generado(ctx);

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
    let built_mac = ctx.repo.join("target/release/mac");
    let built_core = ctx.repo.join("target/release/shell-core");
    // Binarios de la release ya verificados para este mismo commit: no se compila.
    let head = std::process::Command::new("git")
        .arg("-C")
        .arg(&ctx.repo)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let precompilado = !head.is_empty()
        && built_mac.is_file()
        && built_core.is_file()
        && fs::read_to_string(ctx.repo.join("target/release/.precompilado"))
            .is_ok_and(|m| m.trim() == head)
        // Con cambios locales en el código Rust hay que compilar.
        && std::process::Command::new("git")
            .arg("-C")
            .arg(&ctx.repo)
            .args(["diff", "--quiet", "HEAD", "--", "crates", "Cargo.toml", "Cargo.lock"])
            .status()
            .is_ok_and(|s| s.success());
    if precompilado {
        ctx.ok("binarios de la versión publicada (verificados): sin compilar");
    } else if which("cargo").is_some() || !built_mac.is_file() || !built_core.is_file() {
        if ctx.opts.simular {
            ctx.nota("[sim] compilaría workspace Rust con cargo build --release --workspace");
            return;
        }
        if ctx.compilacion_fallida {
            return;
        }
        let manifest = ctx.repo.join("Cargo.toml").to_string_lossy().to_string();
        let destino = ctx.repo.join("target").to_string_lossy().to_string();
        if !ctx.run(
            "cargo",
            &[
                "build",
                "--release",
                "--workspace",
                "--manifest-path",
                manifest.as_str(),
                "--target-dir",
                destino.as_str(),
            ],
            false,
        ) {
            ctx.compilacion_fallida = true;
            ctx.fallo("no pude compilar el workspace Rust (mac + shell-core); revisa cargo");
            return;
        }
    }
    if !built_mac.is_file() {
        ctx.fallo("falta target/release/mac");
        return;
    }

    let dst = ctx.home.join(".local/bin/mac");
    let mismo = fs::read(&built_mac)
        .ok()
        .zip(fs::read(&dst).ok())
        .map(|(a, b)| a == b)
        .unwrap_or(false);
    if !mismo {
        if ctx.opts.simular {
            println!("  [sim] instalar {}", dst.display());
        } else {
            let copiado = sustituir(ctx, &dst, |tmp| {
                copiar_con_permisos(&built_mac, tmp).map_err(std::io::Error::other)
            });
            if !copiado {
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
        if !sustituir(ctx, &enlace, |tmp| symlink(&dst, tmp)) {
            continue;
        }
        ctx.apuntar(&enlace);
    }

    if !ctx.repo.join("node_modules").is_dir() && ctx.repo.join("package.json").is_file() {
        if which("npm").is_some() {
            let repo_s = ctx.repo.to_string_lossy().to_string();
            ctx.run("npm", &["install", "--prefix", repo_s.as_str()], false);
        } else {
            ctx.aviso("falta npm para instalar las dependencias TypeScript de TypeTest");
        }
    }
}

/// Versiones anteriores dibujaban tu inicial en `~/Pictures/avatar.png` (256x256)
/// y acababa puesta de fondo. Se retira solo si lo creó el instalador.
fn retirar_avatar_generado(ctx: &mut Ctx) {
    let avatar = ctx.home.join("Pictures/avatar.png");
    let apuntado = fs::read_to_string(&ctx.manifest)
        .unwrap_or_default()
        .lines()
        .any(|l| Path::new(l) == avatar);
    if ctx.opts.simular || !apuntado || !es_de_256(&fs::read(&avatar).unwrap_or_default()) {
        return;
    }
    if fs::remove_file(&avatar).is_ok() {
        ctx.ok("retirado el avatar de ejemplo que creó una versión anterior");
    }
}

/// Cabecera PNG: ancho y alto van en los bytes 16..24.
fn es_de_256(png: &[u8]) -> bool {
    png.starts_with(b"\x89PNG") && png.get(16..24) == Some(&[0, 0, 1, 0, 0, 0, 1, 0])
}

fn enlazar_claude(ctx: &mut Ctx) {
    let src = ctx.repo.join("extras/claude");
    if !src.is_dir() {
        return;
    }
    let dst = ctx.home.join(".claude");
    // Es configuración personal del autor: solo se enlaza si se pide o si ya
    // estaba enlazada en este equipo.
    let enlazada = fs::read_link(dst.join("settings.json"))
        .ok()
        .and_then(|t| t.canonicalize().ok())
        .zip(src.canonicalize().ok())
        .is_some_and(|(t, s)| t.starts_with(s));
    if !ctx.opts.claude && !enlazada {
        ctx.nota("Claude Code: no toco ~/.claude (usa --claude para enlazar mi configuración)");
        return;
    }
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
    ctx.ok("Claude Code: configuración custom enlazada en ~/.claude");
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

/// Enlaces que creamos a archivos que ya no existen en el proyecto. Solo los
/// que apuntan dentro de él: un enlace roto tuyo no se toca.
fn huerfanos_del_repo(repo: &Path, bases: &[PathBuf]) -> Vec<PathBuf> {
    let mut links = Vec::new();
    for base in bases {
        walk_links(base, 6, &mut links);
    }
    links.retain(|l| !l.exists() && fs::read_link(l).is_ok_and(|t| t.starts_with(repo)));
    links
}

fn retirar_huerfanos(ctx: &mut Ctx) {
    let repo = fs::canonicalize(&ctx.repo).unwrap_or_else(|_| ctx.repo.clone());
    let bases = [ctx.home.join(".config"), ctx.home.join(".local/bin")];
    let rotos = huerfanos_del_repo(&repo, &bases);
    if rotos.is_empty() {
        return;
    }
    if ctx.opts.simular {
        ctx.nota(&format!(
            "[sim] retiraría {} enlaces que ya no apuntan a nada",
            rotos.len()
        ));
        return;
    }
    let n = rotos.iter().filter(|l| fs::remove_file(l).is_ok()).count();
    ctx.ok(&format!("{n} enlaces antiguos retirados"));
}

pub fn enlaces_rotos(ctx: &Ctx) -> Vec<PathBuf> {
    let mut links = Vec::new();
    for base in [
        ctx.home.join(".config"),
        ctx.home.join(".local/bin"),
        ctx.home.join(".local/share/applications"),
        ctx.home.join(".local/share/icons/hicolor/scalable/apps"),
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

#[cfg(test)]
mod tests {
    use super::{dentro_del_repo, huerfanos_del_repo};
    use std::fs;
    use std::os::unix::fs::symlink;

    #[test]
    fn detecta_carpeta_enlazada_al_repo() {
        let t = std::env::temp_dir().join(format!("mac-links-{}", std::process::id()));
        let repo = t.join("repo");
        let config = t.join("home/.config");
        fs::create_dir_all(repo.join("config/kitty")).unwrap();
        fs::create_dir_all(config.join("mako")).unwrap();
        symlink(repo.join("config/kitty"), config.join("kitty")).unwrap();
        assert!(dentro_del_repo(&repo, &config.join("kitty/kitty.conf")));
        assert!(!dentro_del_repo(&repo, &config.join("mako/config")));
        fs::remove_dir_all(t).unwrap();
    }

    #[test]
    fn solo_retira_enlaces_rotos_propios() {
        let t = std::env::temp_dir().join(format!("mac-huerfanos-{}", std::process::id()));
        let (repo, config) = (t.join("repo"), t.join("config"));
        fs::create_dir_all(&repo).unwrap();
        fs::create_dir_all(&config).unwrap();
        fs::write(repo.join("vivo"), "x").unwrap();
        symlink(repo.join("vivo"), config.join("vivo")).unwrap();
        symlink(repo.join("borrado"), config.join("borrado")).unwrap();
        symlink(t.join("ajeno"), config.join("ajeno")).unwrap();
        assert_eq!(
            huerfanos_del_repo(&repo, std::slice::from_ref(&config)),
            [config.join("borrado")]
        );
        fs::remove_dir_all(t).unwrap();
    }
}
