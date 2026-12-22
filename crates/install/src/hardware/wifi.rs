//! Opciones de `modprobe` para la tarjeta wifi real de este equipo.
//!
//! No se copia un archivo fijo de una sola tarjeta: se mira el driver que usa
//! la interfaz y se escribe solo lo que corresponde. Si no hay una opción
//! segura, no se escribe nada.

use std::fs;
use std::path::Path;

use crate::context::Ctx;

fn driver() -> Option<String> {
    let rd = fs::read_dir("/sys/class/net").ok()?;
    for e in rd.flatten() {
        let p = e.path();
        if !p.join("wireless").is_dir() {
            continue;
        }
        let enlace = p.join("device/driver");
        let destino = fs::read_link(enlace).ok()?;
        return destino.file_name().map(|n| n.to_string_lossy().to_string());
    }
    None
}

pub fn opciones(driver: &str) -> Option<String> {
    match driver {
        "mt7925e" | "mt7925u" | "mt7921e" => Some(format!("options {driver} disable_aspm=1\n")),
        "iwlwifi" => Some("options iwlwifi power_save=0\n".to_string()),
        "rtw89_pci" => {
            Some("options rtw89_pci disable_aspm_l1=y disable_aspm_l1ss=y\n".to_string())
        }
        "rtw88_pci" => Some("options rtw88_pci disable_aspm=y\n".to_string()),
        _ => None,
    }
}

pub fn configurar(ctx: &mut Ctx) {
    let Some(drv) = driver() else {
        ctx.nota("wifi: no encuentro el driver, no escribo modprobe");
        return;
    };
    let Some(opciones) = opciones(&drv) else {
        ctx.nota(&format!(
            "wifi {drv}: no hay opciones extra seguras, no escribo modprobe"
        ));
        return;
    };
    let contenido = format!(
        "# Generado por MAC para el driver {drv}.\n\
         # Mejora la estabilidad o la latencia de esta tarjeta.\n\
         # Puedes borrar este archivo y reiniciar sin miedo.\n\
         {opciones}"
    );

    if ctx.opts.simular {
        println!("  [sim] escribiría /etc/modprobe.d/99-wifi-rendimiento.conf para {drv}");
        return;
    }

    crate::phases::packages::escribir_root(
        ctx,
        "/etc/modprobe.d/99-wifi-rendimiento.conf",
        &contenido,
    );
    if Path::new("/etc/modprobe.d/mt7925e.conf").exists() {
        let _ = ctx.run("rm", &["-f", "/etc/modprobe.d/mt7925e.conf"], true);
        ctx.nota("quito el archivo viejo específico mt7925e.conf");
    }
    ctx.ok(&format!("opciones de wifi para {drv}"));
}

#[cfg(test)]
mod tests {
    use super::opciones;

    #[test]
    fn mt7925_desactiva_aspm() {
        assert_eq!(
            opciones("mt7925e").as_deref(),
            Some("options mt7925e disable_aspm=1\n")
        );
    }

    #[test]
    fn intel_baja_power_save() {
        assert_eq!(
            opciones("iwlwifi").as_deref(),
            Some("options iwlwifi power_save=0\n")
        );
    }

    #[test]
    fn realtek_desactiva_aspm() {
        assert_eq!(
            opciones("rtw89_pci").as_deref(),
            Some("options rtw89_pci disable_aspm_l1=y disable_aspm_l1ss=y\n")
        );
        assert_eq!(
            opciones("rtw88_pci").as_deref(),
            Some("options rtw88_pci disable_aspm=y\n")
        );
    }

    #[test]
    fn otro_driver_no_se_toca() {
        assert_eq!(opciones("ath11k_pci"), None);
    }
}
