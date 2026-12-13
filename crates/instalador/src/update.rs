//! Actualización inteligente: detecta qué cambió en el repo y aplica solo lo necesario.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::ctx::{which, Ctx};

#[derive(Default, Debug, PartialEq, Eq)]
pub struct PlanActualizacion {
    pub rebuild_shell_core: bool,
    pub rebuild_mac: bool,
    pub npm_install: bool,
    pub reenlazar: bool,
    pub reload_hypr: bool,
    pub reload_mako: bool,
    pub reload_shell: bool,
    pub reload_audio: bool,
    pub paquetes: bool,
    pub sistema: bool,
}

impl PlanActualizacion {
    pub fn desde_archivos(archivos: &[String]) -> Self {
        let mut p = Self::default();
        for f in archivos {
            let f = f.trim();
            if f.starts_with("crates/shell-core/") || f == "Cargo.toml" || f == "Cargo.lock" {
                p.rebuild_shell_core = true;
                p.reload_shell = true;
            }
            if f.starts_with("crates/mac/") || f == "Cargo.toml" || f == "Cargo.lock" {
                p.rebuild_mac = true;
            }
            if f == "package.json" || f == "package-lock.json" {
                p.npm_install = true;
                p.reload_shell = true;
            }
            if f.starts_with("config/") || f.starts_with("shell/") || f.starts_with("extras/") {
                p.reenlazar = true;
            }
            if f.starts_with("config/hypr/") {
                p.reload_hypr = true;
            }
            if f.starts_with("config/mako/") {
                p.reload_mako = true;
            }
            if f.starts_with("config/pipewire/")
                || f.starts_with("config/wireplumber/")
                || f.starts_with("extras/pipewire/")
            {
                p.reload_audio = true;
            }
            if f == "app.tsx"
                || f == "style.css"
                || f.starts_with("src/")
                || f.starts_with("assets/")
                || f.starts_with("scripts/")
            {
                p.reload_shell = true;
            }
            if f.starts_with("packages/") {
                p.paquetes = true;
            }
            if f.starts_with("system/") {
                p.sistema = true;
            }
        }
        p
    }

    pub fn vacio(&self) -> bool {
        !self.rebuild_shell_core
            && !self.rebuild_mac
            && !self.npm_install
            && !self.reenlazar
            && !self.reload_hypr
            && !self.reload_mako
            && !self.reload_shell
            && !self.reload_audio
            && !self.paquetes
            && !self.sistema
    }
}

fn git_out(repo: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .current_dir(repo)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Rutas de `git status --porcelain`. Las dos primeras columnas son el estado y
/// pueden ser espacios, así que la salida no se puede recortar por delante.
fn rutas_porcelain(salida: &str) -> Vec<String> {
    salida
        .lines()
        .filter_map(|l| l.get(3..))
        .map(|p| p.split(" -> ").last().unwrap_or(p).trim_matches('"'))
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

fn relanzar_shell(ctx: &Ctx) -> std::io::Result<()> {
    let log_dir = ctx.home.join(".local/state/typetest");
    std::fs::create_dir_all(&log_dir)?;
    let log = std::fs::File::create(log_dir.join("shell.log"))?;
    Command::new("setsid")
        .args(["ags", "run"])
        .arg(ctx.repo.join("app.tsx"))
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .spawn()
        .map(|_| ())
}

const REPO_OFICIAL_HTTPS: &str = "https://github.com/macorredor270/MacDots.git";

pub fn ejecutar(ctx: &mut Ctx) -> Result<(), String> {
    ctx.fase("Actualización inteligente");
    if which("git").is_none() || !ctx.repo.join(".git").exists() {
        return Err("no es un repositorio git válido; no puedo comprobar cambios".to_string());
    }

    let repo_s = ctx.repo.to_string_lossy().to_string();
    let head_antes = git_out(&ctx.repo, &["rev-parse", "HEAD"]).unwrap_or_default();
    let sucio = !git_out(&ctx.repo, &["status", "--porcelain"])
        .unwrap_or_default()
        .is_empty();

    // Asegurar remoto origin apuntando al repositorio oficial si no existe ninguno
    if git_out(&ctx.repo, &["remote", "get-url", "origin"]).is_none() && !ctx.opts.simular {
        let _ = ctx.run(
            "git",
            &["-C", &repo_s, "remote", "add", "origin", REPO_OFICIAL_HTTPS],
            false,
        );
    }

    let upstream = git_out(&ctx.repo, &["rev-parse", "--abbrev-ref", "@{u}"]).or_else(|| {
        git_out(&ctx.repo, &["remote", "get-url", "origin"]).map(|_| "origin/main".to_string())
    });

    let mut archivos: Vec<String> = Vec::new();

    if let Some(ref up) = upstream {
        let con_red = ctx.run("git", &["-C", &repo_s, "fetch", "--quiet", "origin"], false);
        let detras = git_out(&ctx.repo, &["rev-list", "--count", &format!("HEAD..{up}")])
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let delante = git_out(&ctx.repo, &["rev-list", "--count", &format!("{up}..HEAD")])
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);

        if sucio {
            ctx.aviso(&format!(
                "hay cambios locales sin commitear ({delante} commits locales, {detras} en {up}): omito git pull y sincronizo tus cambios locales"
            ));
            if let Ok(st) = Command::new("git")
                .current_dir(&ctx.repo)
                .args(["status", "--porcelain"])
                .output()
            {
                archivos.extend(rutas_porcelain(&String::from_utf8_lossy(&st.stdout)));
            }
        } else if ctx.opts.simular {
            let rango = format!("HEAD..{up}");
            if let Some(diff) = git_out(&ctx.repo, &["diff", "--name-only", &rango]) {
                archivos.extend(
                    diff.lines()
                        .filter(|l| !l.trim().is_empty())
                        .map(str::to_string),
                );
            }
        } else if !con_red {
            ctx.aviso("no pude contactar con origin (¿sin conexión?): sincronizo solo lo local");
        } else {
            let pull_ok = if git_out(&ctx.repo, &["rev-parse", "--abbrev-ref", "@{u}"]).is_some() {
                ctx.run("git", &["-C", &repo_s, "pull", "--ff-only"], false)
            } else {
                ctx.run(
                    "git",
                    &["-C", &repo_s, "pull", "--ff-only", "origin", "main"],
                    false,
                )
            };
            if pull_ok {
                let head_despues = git_out(&ctx.repo, &["rev-parse", "HEAD"]).unwrap_or_default();
                if !head_antes.is_empty() && head_antes != head_despues {
                    let rango = format!("{head_antes}..{head_despues}");
                    if let Some(diff) = git_out(&ctx.repo, &["diff", "--name-only", &rango]) {
                        archivos.extend(
                            diff.lines()
                                .filter(|l| !l.trim().is_empty())
                                .map(str::to_string),
                        );
                    }
                    ctx.ok(&format!(
                        "repositorio actualizado desde {up} ({} archivos cambiados)",
                        archivos.len()
                    ));
                } else {
                    ctx.ok(&format!("repositorio ya está al día con {up}"));
                }
            } else {
                ctx.aviso(&format!(
                    "no se pudo avanzar automáticamente desde {up} (historial divergente: +{delante}/-{detras}); sincronizo lo local"
                ));
            }
        }
    } else {
        ctx.nota("modo offline o sin remoto: sincronizo configuración y binarios locales");
    }

    let mut plan = PlanActualizacion::desde_archivos(&archivos);

    // Aunque no hubiera pull remoto, garantizamos que los enlaces locales y binarios estén al día.
    if plan.vacio() {
        plan.reenlazar = true;
        if !ctx.repo.join("target/release/shell-core").is_file() {
            plan.rebuild_shell_core = true;
        }
        if !ctx.repo.join("target/release/mac").is_file() {
            plan.rebuild_mac = true;
        }
    }

    if plan.paquetes && ctx.do_paquetes {
        crate::packages::fase_paquetes(ctx);
    }

    if plan.rebuild_shell_core || plan.rebuild_mac {
        ctx.fase("Recompilando binarios Rust");
        let manifest = ctx.repo.join("Cargo.toml").to_string_lossy().to_string();
        let destino = ctx.repo.join("target").to_string_lossy().to_string();
        for (pedido, paquete) in [
            (plan.rebuild_shell_core, "shell-core"),
            (plan.rebuild_mac, "mac"),
        ] {
            if !pedido {
                continue;
            }
            let args = [
                "build", "--release", "-p", paquete,
                "--manifest-path", &manifest, "--target-dir", &destino,
            ];
            if ctx.run("cargo", &args, false) {
                ctx.ok(&format!("{paquete} compilado"));
            } else {
                ctx.compilacion_fallida = true;
                ctx.fallo(&format!("no pude compilar {paquete}; revisa cargo"));
            }
        }
        if plan.rebuild_mac && !ctx.compilacion_fallida {
            crate::links::instalar_binarios(ctx);
        }
    }

    if plan.npm_install && which("npm").is_some() {
        ctx.fase("Dependencias TypeScript");
        let repo_s = ctx.repo.to_string_lossy().to_string();
        if ctx.run("npm", &["install", "--prefix", &repo_s], false) {
            ctx.ok("dependencias npm actualizadas");
        }
    }

    if plan.reenlazar {
        crate::links::fase_enlaces(ctx);
    }

    if plan.reload_audio {
        crate::links::enlazar(
            ctx,
            &ctx.repo.join("extras/pipewire/mac-eq.conf"),
            &ctx.home
                .join(".config/pipewire/filter-chain.conf.d/mac-eq.conf"),
        );
        if ctx.systemd_activo() {
            let _ = ctx.run(
                "systemctl",
                &["--user", "restart", "wireplumber.service", "filter-chain.service"],
                false,
            );
            ctx.ok("audio PipeWire + MAC EQ recargados");
        }
    }

    if plan.sistema && ctx.do_sistema && ctx.do_rendimiento {
        crate::system::fase_sistema(ctx);
    }

    if std::env::var_os("WAYLAND_DISPLAY").is_some()
        && (plan.reload_hypr || plan.reload_mako || plan.reload_shell)
    {
        ctx.fase("Recarga en vivo");
        if plan.reload_hypr && which("hyprctl").is_some() && ctx.run("hyprctl", &["reload"], false)
        {
            ctx.ok("Hyprland recargado");
        }
        if plan.reload_mako && which("makoctl").is_some() && ctx.run("makoctl", &["reload"], false)
        {
            ctx.ok("Mako recargado");
        }
        if plan.reload_shell && which("ags").is_some() {
            if std::env::var_os("MACDOTS_GUI").is_some() {
                ctx.nota("cambios de shell detectados (pulsa «tt reload» o reinicia AGS para aplicarlos sin cerrar esta ventana)");
            } else if ctx.opts.simular {
                ctx.nota("[sim] relanzaría la shell TypeTest (ags quit -i typetest && ags run)");
            } else {
                let _ = Command::new("ags")
                    .args(["quit", "-i", "typetest"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
                // Sin `sh -c`: una ruta con comillas rompía la orden y aun así
                // se anunciaba la shell como relanzada.
                std::thread::sleep(std::time::Duration::from_millis(400));
                match relanzar_shell(ctx) {
                    Ok(()) => ctx.ok("shell TypeTest relanzada"),
                    Err(e) => ctx.aviso(&format!("no pude relanzar la shell: {e}")),
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{rutas_porcelain, PlanActualizacion};

    #[test]
    fn porcelain_conserva_la_primera_ruta() {
        let r = rutas_porcelain(" M app.tsx\n?? src/services/\nR  a.ts -> b.ts\n");
        assert_eq!(r, ["app.tsx", "src/services/", "b.ts"]);
    }

    #[test]
    fn cambio_en_barra_solo_recarga_shell() {
        let p = PlanActualizacion::desde_archivos(&["src/bar/Bar.tsx".into(), "style.css".into()]);
        assert!(p.reload_shell);
        assert!(!p.rebuild_shell_core);
        assert!(!p.reenlazar);
        assert!(!p.reload_hypr);
    }

    #[test]
    fn cambio_en_hyprland_reenlaza_y_recarga_hypr() {
        let p = PlanActualizacion::desde_archivos(&["config/hypr/hyprland.lua".into()]);
        assert!(p.reenlazar);
        assert!(p.reload_hypr);
        assert!(!p.reload_shell);
    }

    #[test]
    fn cambio_en_shell_core_recompila_y_recarga_shell() {
        let p = PlanActualizacion::desde_archivos(&["crates/shell-core/src/main.rs".into()]);
        assert!(p.rebuild_shell_core);
        assert!(p.reload_shell);
        assert!(!p.rebuild_mac);
    }

    #[test]
    fn cambio_en_audio_y_eq_recarga_audio() {
        let p = PlanActualizacion::desde_archivos(&[
            "extras/pipewire/mac-eq.conf".into(),
            "config/wireplumber/wireplumber.conf.d/51-jieli-soft-mixer.conf".into(),
        ]);
        assert!(p.reenlazar);
        assert!(p.reload_audio);
        assert!(!p.reload_shell);
    }
}
