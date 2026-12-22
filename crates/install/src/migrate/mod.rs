//! Lo que 1.x guardaba en otro sitio. Se copia: quien vuelva a 1.x lo encuentra todo.
//! La identidad del chat no hace falta moverla: sigue en `~/.local/state/macdots/comunidad`.

use std::fs;
use std::path::Path;

use crate::context::{Ctx, copiar_con_permisos};

pub fn ajustes(ctx: &mut Ctx) {
    if ctx.opts.simular {
        return;
    }
    match copiar_ajustes(&ctx.home.join(".config")) {
        Ok(true) => ctx.ok("ajustes de la versión anterior copiados"),
        Ok(false) => {}
        Err(e) => ctx.fallo(&format!("no pude copiar los ajustes anteriores: {e}")),
    }
}

fn copiar_ajustes(config: &Path) -> Result<bool, String> {
    let antes = config.join("typetest/settings.json");
    let ahora = config.join("macdots/settings.json");
    if ahora.exists() || !antes.is_file() {
        return Ok(false);
    }
    fs::create_dir_all(config.join("macdots")).map_err(|e| e.to_string())?;
    copiar_con_permisos(&antes, &ahora).map(|()| true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copia_una_vez_y_no_pisa_lo_nuevo() {
        let config = std::env::temp_dir().join(format!("macdots-migrar-{}", std::process::id()));
        fs::create_dir_all(config.join("typetest")).unwrap();
        fs::write(config.join("typetest/settings.json"), "1").unwrap();
        assert_eq!(copiar_ajustes(&config), Ok(true));
        fs::write(config.join("macdots/settings.json"), "2").unwrap();
        assert_eq!(copiar_ajustes(&config), Ok(false));
        let leer = |f: &str| fs::read_to_string(config.join(f)).unwrap();
        assert_eq!(leer("typetest/settings.json"), "1");
        assert_eq!(leer("macdots/settings.json"), "2");
        fs::remove_dir_all(config).unwrap();
    }
}
