//! Lo que 1.x guardaba en otro sitio. Se copia: quien vuelva a 1.x lo encuentra todo.
//! La identidad del chat no hace falta moverla: sigue en `~/.local/state/macdots/comunidad`.
//! En `/etc` sí se cambia el nombre: con los dos archivos, el viejo seguiría mandando.

use std::path::Path;

use macdots_proto::system;
use serde_json::{Map, Value};

use crate::context::{Ctx, copiar_con_permisos};
use crate::frase;

/// Nombre en 1.x y nombre de ahora, dentro de tu carpeta.
const RENOMBRADOS: [(&str, &str); 12] = [
    (
        ".config/typetest/settings.json",
        ".config/macdots/settings.json",
    ),
    (
        ".config/macdots/comunidad.url",
        ".config/macdots/community.url",
    ),
    (".config/macdots/idioma", ".config/macdots/language"),
    (".config/macdots/informes", ".config/macdots/reports"),
    (".config/macdots/seguridad", ".config/macdots/security"),
    (".config/hypr/equipo.lua", ".config/hypr/machine.lua"),
    (".config/hypr/equipo.conf", ".config/hypr/machine.conf"),
    (
        ".local/state/macdots/contado",
        ".local/state/macdots/reported",
    ),
    (
        ".local/state/macdots/fallos.pos",
        ".local/state/macdots/crashes.pos",
    ),
    (
        ".local/state/macdots/sysctl-antes-de-seguridad",
        ".local/state/macdots/sysctl-before-security",
    ),
    (
        ".local/state/dotfiles/conflictos",
        ".local/state/dotfiles/conflicts",
    ),
    (
        ".local/state/dotfiles/instalado",
        ".local/state/dotfiles/installed",
    ),
];

/// Entrada de menú de 1.x que ahora tiene otro nombre: saldría repetida.
const LANZADOR_VIEJO: &str = ".local/share/applications/macdots-fondos.desktop";

/// Cómo venían en 2.1. Cada grupo se cambia entero o no se toca.
const ASPECTO_VIEJO: [&[(&str, f64)]; 2] = [
    &[("lockClockSize", 160.0), ("lockClockWeight", 300.0)],
    &[("terminalOpacity", 0.8)],
];
const MARCA_ASPECTO: &str = ".local/state/macdots/look-2.2";

pub fn fase_migrar(ctx: &mut Ctx) {
    if !ctx.opts.simular {
        match quitar_lanzador_viejo(&ctx.home) {
            Ok(true) => ctx.ok("quitada la entrada repetida de «Fondos de pantalla»"),
            Ok(false) => {}
            Err(e) => ctx.fallo(frase!("no pude quitar la entrada repetida: {e}", e)),
        }
        match copiar_ajustes(&ctx.home) {
            Ok(true) => ctx.ok("ajustes de la versión anterior copiados"),
            Ok(false) => {}
            Err(e) => ctx.fallo(frase!("no pude copiar los ajustes anteriores: {e}", e)),
        }
        match soltar_valores_viejos(&ctx.home) {
            Ok(true) => ctx.ok("el bloqueo y la terminal pasan al aspecto nuevo"),
            Ok(false) => {}
            Err(e) => ctx.fallo(frase!("no pude poner al día el aspecto: {e}", e)),
        }
    }
    if ctx.do_sistema {
        sistema(ctx);
    }
}

fn copiar_ajustes(home: &Path) -> Result<bool, String> {
    let mut copiado = false;
    for (antes, ahora) in RENOMBRADOS {
        let (antes, ahora) = (home.join(antes), home.join(ahora));
        if ahora.exists() || !antes.is_file() {
            continue;
        }
        copiar_con_permisos(&antes, &ahora)?;
        copiado = true;
    }
    Ok(copiado)
}

/// Cambiar un ajuste guarda todos, también los que nadie eligió. Los que siguen como venían en 2.1
/// se quitan una sola vez, para que valga lo que trae esta versión; lo elegido a mano se queda.
fn soltar_valores_viejos(home: &Path) -> Result<bool, String> {
    let marca = home.join(MARCA_ASPECTO);
    if marca.exists() {
        return Ok(false);
    }
    let error = |ruta: &Path, e: &dyn std::fmt::Display| format!("{}: {e}", ruta.display());
    let ruta = home.join(".config/macdots/settings.json");
    let mut cambiado = false;
    match std::fs::read_to_string(&ruta) {
        Ok(texto) => {
            let mut ajustes: Map<String, Value> =
                serde_json::from_str(&texto).map_err(|e| error(&ruta, &e))?;
            for grupo in ASPECTO_VIEJO {
                let intacto = grupo.iter().all(|(clave, valor)| {
                    ajustes.get(*clave).and_then(Value::as_f64) == Some(*valor)
                });
                if intacto {
                    for (clave, _) in grupo {
                        ajustes.remove(*clave);
                    }
                    cambiado = true;
                }
            }
            if cambiado {
                let texto = serde_json::to_string_pretty(&ajustes).map_err(|e| error(&ruta, &e))?;
                let nuevo = ruta.with_extension("json.new");
                std::fs::write(&nuevo, texto + "\n")
                    .and_then(|()| std::fs::rename(&nuevo, &ruta))
                    .map_err(|e| error(&ruta, &e))?;
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(error(&ruta, &e)),
    }
    if let Some(carpeta) = marca.parent() {
        std::fs::create_dir_all(carpeta).map_err(|e| error(carpeta, &e))?;
    }
    std::fs::write(&marca, "").map_err(|e| error(&marca, &e))?;
    Ok(cambiado)
}

/// Solo si sigue llamando al shell de 1.x: una que hayas cambiado tú se queda.
fn quitar_lanzador_viejo(home: &Path) -> Result<bool, String> {
    let ruta = home.join(LANZADOR_VIEJO);
    let de_1x = std::fs::read_to_string(&ruta)
        .is_ok_and(|texto| texto.lines().any(|l| l.starts_with("Exec=ags ")));
    if !de_1x {
        return Ok(false);
    }
    std::fs::remove_file(&ruta).map_err(|e| format!("{}: {e}", ruta.display()))?;
    Ok(true)
}

pub fn sistema(ctx: &mut Ctx) {
    for (antes, ahora) in system::RENAMED {
        let (antes, ahora) = (format!("/{antes}"), format!("/{ahora}"));
        if !Path::new(&antes).exists() {
            continue;
        }
        let hecho = if Path::new(&ahora).exists() {
            ctx.run("rm", &["-f", &antes], true)
        } else {
            ctx.run("mv", &["-n", &antes, &ahora], true)
        };
        if hecho {
            ctx.ok(frase!("{antes} ahora es {ahora}", antes, ahora));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn quita_solo_el_lanzador_de_1x() {
        let home = std::env::temp_dir().join(format!("macdots-lanzador-{}", std::process::id()));
        let ruta = home.join(LANZADOR_VIEJO);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(&ruta, "Exec=mio\n").unwrap();
        assert_eq!(quitar_lanzador_viejo(&home), Ok(false));
        fs::write(&ruta, "Exec=ags request -i typetest toggle-fondos\n").unwrap();
        assert_eq!(quitar_lanzador_viejo(&home), Ok(true));
        assert!(!ruta.exists());
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn copia_una_vez_y_no_pisa_lo_nuevo() {
        let home = std::env::temp_dir().join(format!("macdots-migrar-{}", std::process::id()));
        fs::create_dir_all(home.join(".config/typetest")).unwrap();
        fs::create_dir_all(home.join(".config/hypr")).unwrap();
        fs::write(home.join(".config/typetest/settings.json"), "1").unwrap();
        fs::write(home.join(".config/hypr/equipo.lua"), "pantallas").unwrap();
        assert_eq!(copiar_ajustes(&home), Ok(true));
        fs::write(home.join(".config/macdots/settings.json"), "2").unwrap();
        assert_eq!(copiar_ajustes(&home), Ok(false));
        let leer = |f: &str| fs::read_to_string(home.join(f)).unwrap();
        assert_eq!(leer(".config/typetest/settings.json"), "1");
        assert_eq!(leer(".config/macdots/settings.json"), "2");
        assert_eq!(leer(".config/hypr/machine.lua"), "pantallas");
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn suelta_una_vez_solo_lo_que_nadie_eligio() {
        let home = std::env::temp_dir().join(format!("macdots-aspecto-{}", std::process::id()));
        let ruta = home.join(".config/macdots/settings.json");
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        let viejo =
            r#"{"lockClockSize":160.0,"lockClockWeight":600.0,"terminalOpacity":0.8,"nick":"ana"}"#;
        fs::write(&ruta, viejo).unwrap();
        assert_eq!(soltar_valores_viejos(&home), Ok(true));
        let ajustes: Value = serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        assert_eq!(
            ajustes,
            serde_json::json!({"lockClockSize": 160.0, "lockClockWeight": 600.0, "nick": "ana"})
        );
        // Elegido después a mano: no se vuelve a tocar.
        fs::write(&ruta, viejo).unwrap();
        assert_eq!(soltar_valores_viejos(&home), Ok(false));
        fs::remove_dir_all(home).unwrap();
    }
}
