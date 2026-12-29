//! Traduce un error (el mensaje propio o la salida de una orden) a su causa y
//! a los pasos para arreglarlo, y junta los repetidos en un solo informe.

use crate::frase;
use crate::language::{Frase, tr};

pub struct Diagnostico {
    /// Fragmentos en minúsculas; basta con que aparezca uno.
    pistas: &'static [&'static str],
    pub causa: &'static str,
    pub arreglo: &'static [&'static str],
    /// Afecta a todo lo que venga detrás: no tiene sentido reintentar uno a uno.
    pub sistemico: bool,
}

// El orden importa: gana la primera coincidencia, de la causa más concreta a
// la más genérica (un disco lleno también produce errores de red o permisos).
const TABLA: &[Diagnostico] = &[
    Diagnostico {
        pistas: &["animación de arranque"],
        causa: "El initramfs no se pudo reconstruir con Plymouth.",
        arreglo: &[
            "sudo mkinitcpio -P           # el error real sale aquí; arréglalo antes de reiniciar",
            "./install.sh --solo=arranque",
        ],
        sistemico: false,
    },
    Diagnostico {
        pistas: &[
            "no space left",
            "os error 28",
            "not enough free disk",
            "disk quota",
            "gb libres",
        ],
        causa: "No queda espacio en el disco.",
        arreglo: &[
            "df -h / \"$HOME\"            # ver qué partición está llena",
            "sudo pacman -Sc              # vaciar la caché de paquetes",
            "du -xsh \"$HOME\"/.cache/*     # buscar cachés grandes",
        ],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["unable to lock database", "db.lck"],
        causa: "Pacman está bloqueado: hay otro gestor de paquetes abierto o uno se cortó a medias.",
        arreglo: &[
            "pgrep -a 'pacman|paru|yay'   # si sale algo, espera a que termine",
            "sudo rm /var/lib/pacman/db.lck   # solo si la orden anterior no muestra nada",
        ],
        sistemico: true,
    },
    Diagnostico {
        pistas: &[
            "could not resolve",
            "failed retrieving file",
            "network is unreachable",
            "couldn't connect",
            "could not connect",
            "connection timed out",
            "connection refused",
            "temporary failure in name resolution",
            "unable to access",
            "failed to synchronize",
            "enotfound",
            "eai_again",
            "etimedout",
            "spurious network error",
            "sin red",
            "no pude contactar",
        ],
        causa: "No hay conexión a internet, o el servidor o espejo no responde.",
        arreglo: &[
            "ping -c1 archlinux.org       # comprobar la conexión",
            "nmtui                        # conectar a una red wifi",
            "sudo reflector --latest 20 --sort rate --save /etc/pacman.d/mirrorlist   # si solo fallan los espejos",
        ],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["signature", "unknown trust", "corrupted package", "keyring"],
        causa: "Las firmas de los paquetes no se pueden verificar (claves desactualizadas).",
        arreglo: &[
            "sudo pacman -Sy --needed archlinux-keyring && sudo pacman -Su",
            "sudo pacman-key --init && sudo pacman-key --populate   # si sigue igual",
        ],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["exists in filesystem", "conflicting files"],
        causa: "Un paquete quiere escribir un archivo que ya existe fuera de pacman.",
        arreglo: &[
            "pacman -Qo /ruta/del/archivo   # ver de quién es (la ruta sale en el error)",
            "sudo mv /ruta/del/archivo /ruta/del/archivo.viejo   # si no es de nadie",
        ],
        sistemico: false,
    },
    Diagnostico {
        pistas: &[
            "could not satisfy dependencies",
            "unable to satisfy dependency",
            "breaks dependency",
            "are in conflict",
        ],
        causa: "Hay dependencias o paquetes en conflicto.",
        arreglo: &[
            "sudo pacman -Syu             # actualizar primero todo el sistema",
            "pacman -Qi nombre-del-paquete   # ver quién depende de quién",
        ],
        sistemico: false,
    },
    Diagnostico {
        pistas: &["target not found"],
        causa: "Ese paquete no existe en tus repositorios (cambió de nombre o el repo está desactivado).",
        arreglo: &[
            "pacman -Ss nombre            # buscar el nombre actual",
            "grep -A1 '^\\[' /etc/pacman.conf   # ver qué repositorios tienes activos",
        ],
        sistemico: false,
    },
    Diagnostico {
        pistas: &["linker `", "linker 'cc'", "failed to find tool"],
        causa: "Falta el compilador o enlazador de C que Rust necesita.",
        arreglo: &["sudo pacman -S --needed base-devel"],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["requires rustc", "edition2024", "newer version of cargo"],
        causa: "Tu versión de Rust es demasiado antigua para este proyecto.",
        arreglo: &["rustup update stable         # o: sudo pacman -Syu rust"],
        sistemico: true,
    },
    Diagnostico {
        pistas: &[
            "no default toolchain",
            "rustup could not choose",
            "no override and no default",
        ],
        causa: "Rustup está instalado pero sin ninguna versión de Rust elegida.",
        arreglo: &["rustup default stable"],
        sistemico: true,
    },
    Diagnostico {
        pistas: &[
            "incorrect password",
            "password is required",
            "not in the sudoers",
            "sin sudo",
            "unless you are root",
            "no new privileges",
            "a terminal is required",
        ],
        causa: "No se pudieron obtener permisos de administrador (sudo).",
        arreglo: &[
            "sudo -v                      # comprobar tu contraseña",
            "su -c \"usermod -aG wheel $USER\"   # si tu usuario no puede usar sudo (y activa %wheel con visudo)",
        ],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["como root"],
        causa: "El instalador se ejecutó como root y escribiría en la carpeta equivocada.",
        arreglo: &["./install.sh                 # con tu usuario normal, sin sudo"],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["read-only file system", "os error 30"],
        causa: "Se intentó escribir en un sitio de solo lectura.",
        arreglo: &[
            "echo \"$HOME\"; ls -ld \"$HOME\"   # comprobar tu carpeta personal",
            "findmnt -T \"$HOME\"            # ver si está montada como ro",
        ],
        sistemico: true,
    },
    Diagnostico {
        pistas: &[
            "permission denied",
            "permiso denegado",
            "os error 13",
            "cannot open",
        ],
        causa: "No tienes permiso sobre un archivo o carpeta (suele ser algo creado con sudo).",
        arreglo: &[
            "sudo chown -R \"$USER\": \"$HOME\"/.config \"$HOME\"/.local   # recuperar tus carpetas",
            "ls -l /ruta/del/error        # la ruta sale en el mensaje",
        ],
        sistemico: false,
    },
    Diagnostico {
        pistas: &[
            "file exists (os error 17)",
            "not a directory",
            "os error 20",
        ],
        causa: "Hay un archivo donde debería haber una carpeta.",
        arreglo: &["ls -ld /ruta/del/error && mv /ruta/del/error /ruta/del/error.viejo"],
        sistemico: false,
    },
    Diagnostico {
        pistas: &["non-standard shell", "pam: authentication", "chsh"],
        causa: "No se pudo cambiar tu shell por defecto.",
        arreglo: &[
            "command -v zsh | sudo tee -a /etc/shells   # si zsh no está en la lista",
            "chsh -s \"$(command -v zsh)\"",
        ],
        sistemico: false,
    },
    Diagnostico {
        pistas: &[
            "failed to connect to bus",
            "cannot autolaunch d-bus",
            "gsettings",
        ],
        causa: "No hay sesión gráfica o D-Bus desde la que aplicar el ajuste.",
        arreglo: &["./install.sh --solo=tema     # repetir ya dentro de Hyprland"],
        sistemico: false,
    },
    Diagnostico {
        pistas: &["no encuentro pacman"],
        causa: "El sistema se identifica como Arch pero no tiene pacman en el PATH.",
        arreglo: &[
            "echo $PATH                   # debe incluir /usr/bin",
            "./install.sh --sin-paquetes  # enlazar solo las configuraciones",
        ],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["lista de paquetes vacía"],
        causa: "El archivo con la lista de paquetes falta o está vacío.",
        arreglo: &["git -C \"$REPO\" checkout -- packages/   # $REPO = carpeta del proyecto"],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["la lista de paquetes de tus repos"],
        causa: "Pacman no tiene la base de datos de los repositorios.",
        arreglo: &["sudo pacman -Syu             # descargarla y repetir el instalador"],
        sistemico: true,
    },
    Diagnostico {
        pistas: &[
            "herramientas básicas",
            "no such file or directory (os error 2)",
            "command not found",
        ],
        causa: "Falta un programa necesario.",
        arreglo: &["sudo pacman -S --needed base-devel git rust tar"],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["paru"],
        causa: "No se pudo preparar el ayudante del AUR (paru).",
        arreglo: &[
            "sudo pacman -S --needed base-devel git",
            "git clone https://aur.archlinux.org/paru-bin.git && cd paru-bin && makepkg -si",
        ],
        sistemico: false,
    },
    Diagnostico {
        pistas: &["compilar", "could not compile", "target/release"],
        causa: "La compilación de las herramientas en Rust no terminó.",
        arreglo: &[
            "cargo build --release --workspace   # dentro del proyecto, para ver el error completo",
            "cargo clean && ./install.sh         # si quedó una compilación a medias",
        ],
        sistemico: false,
    },
    Diagnostico {
        pistas: &["repositorio git"],
        causa: "La carpeta del proyecto no es un clon de git, así que no se puede actualizar.",
        arreglo: &[
            "git clone https://github.com/macorredor270/MacDots.git && cd MacDots && ./install.sh",
        ],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["zshrc tiene errores"],
        causa: "El archivo .zshrc del proyecto tiene un error de sintaxis.",
        arreglo: &[
            "zsh -n shell/.zshrc          # indica la línea",
            "git diff shell/.zshrc",
        ],
        sistemico: false,
    },
    Diagnostico {
        pistas: &["orden desconocida", "fase desconocida", "nombre de fase"],
        causa: "La orden está mal escrita.",
        arreglo: &["./install.sh --help"],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["no encuentro home"],
        causa: "La variable HOME no está definida.",
        arreglo: &["export HOME=\"$(getent passwd \"$(id -un)\" | cut -d: -f6)\""],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["no encuentro el repositorio", "/config"],
        causa: "No se encuentran los archivos del proyecto (clon incompleto o carpeta equivocada).",
        arreglo: &["cd /carpeta/del/proyecto && git status && ./install.sh"],
        sistemico: true,
    },
    Diagnostico {
        pistas: &["falta /"],
        causa: "Una configuración no llegó a copiarse (mira el fallo anterior a este).",
        arreglo: &["./install.sh --solo=enlaces"],
        sistemico: false,
    },
];

const DESCONOCIDO: Diagnostico = Diagnostico {
    pistas: &[],
    causa: "No reconozco este error.",
    arreglo: &[
        "tail -n 40 \"$HOME\"/.dotfiles-install.log   # las últimas líneas lo explican",
        "./install.sh                 # es seguro repetirlo",
    ],
    sistemico: false,
};

pub fn reconocer(texto: &str) -> Option<&'static Diagnostico> {
    let texto = texto.to_lowercase();
    TABLA
        .iter()
        .find(|d| d.pistas.iter().any(|p| texto.contains(p)))
}

struct Problema {
    diag: &'static Diagnostico,
    grave: bool,
    afectados: Vec<Frase>,
}

#[derive(Default)]
pub struct Informe {
    problemas: Vec<Problema>,
}

impl Informe {
    /// Anota un fallo. `salida` es lo que imprimió la orden y pesa más que
    /// `mensaje`. Devuelve la causa solo la primera vez que aparece.
    pub fn anotar(&mut self, mensaje: &Frase, salida: &str, grave: bool) -> Option<&'static str> {
        let diag = reconocer(salida)
            .or_else(|| reconocer(&mensaje.es))
            .unwrap_or(&DESCONOCIDO);
        if let Some(p) = self
            .problemas
            .iter_mut()
            .find(|p| p.diag.causa == diag.causa)
        {
            p.grave |= grave;
            p.afectados.push(mensaje.clone());
            return None;
        }
        self.problemas.push(Problema {
            diag,
            grave,
            afectados: vec![mensaje.clone()],
        });
        Some(diag.causa)
    }

    /// Texto final: qué falló, por qué y cómo arreglarlo. Lo grave va primero.
    pub fn lineas(&self) -> Vec<String> {
        let mut orden: Vec<&Problema> = self.problemas.iter().collect();
        orden.sort_by_key(|p| !p.grave);
        let mut out = Vec::new();
        for (i, p) in orden.iter().enumerate() {
            let tipo = if p.grave { "FALLO" } else { "AVISO" };
            out.push(String::new());
            out.push(format!("{}. [{}] {}", i + 1, tr(tipo), tr(p.diag.causa)));
            out.push(frase!("   Qué falló: {que}", que = recortar(&p.afectados[0].vista)).vista);
            if p.afectados.len() > 1 {
                out.push(frase!("   ...y {n} más por lo mismo", n = p.afectados.len() - 1).vista);
            }
            out.push(tr("   Cómo arreglarlo:"));
            out.extend(
                p.diag
                    .arreglo
                    .iter()
                    .map(|a| format!("     $ {}", con_nota(a))),
            );
        }
        out
    }
}

/// La orden se deja igual; se traduce lo que explica detrás del `# `.
fn con_nota(arreglo: &str) -> String {
    match arreglo.rsplit_once(" # ") {
        Some((orden, nota)) => format!("{orden} # {}", tr(nota)),
        None => arreglo.to_string(),
    }
}

fn recortar(t: &str) -> String {
    if t.chars().count() <= 110 {
        return t.to_string();
    }
    format!("{}…", t.chars().take(110).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn causa(t: &str) -> &'static str {
        reconocer(t).map_or("", |d| d.causa)
    }

    // Mensajes copiados de las herramientas reales.
    #[test]
    fn reconoce_salidas_reales() {
        let casos = [
            (
                "error: failed retrieving file 'core.db' from x : Could not resolve host: x",
                "conexión",
            ),
            (
                "error: failed to synchronize all databases (unable to lock database)",
                "bloqueado",
            ),
            ("error: target not found: no-existe-xyz", "no existe"),
            (
                "fatal: unable to access 'https://github.com/x/y.git/': Could not resolve host",
                "conexión",
            ),
            (
                "curl: (6) Could not resolve host: archlinux.org",
                "conexión",
            ),
            (
                "warning: spurious network error: [6] Could not resolve hostname",
                "conexión",
            ),
            (
                "error: linker `cc` not found\n  = note: No such file or directory (os error 2)",
                "enlazador",
            ),
            ("gzip: stdout: No space left on device", "espacio"),
        ];
        for (salida, esperado) in casos {
            assert!(
                causa(salida).contains(esperado),
                "{salida} -> {}",
                causa(salida)
            );
        }
    }

    #[test]
    fn agrupa_repetidos_y_pone_lo_grave_primero() {
        let mut i = Informe::default();
        assert!(i.anotar(&"tema".into(), "gsettings: fail", false).is_some());
        assert!(
            i.anotar(&"a".into(), "Could not resolve host", false)
                .is_some()
        );
        assert!(
            i.anotar(&"b".into(), "Could not resolve host", true)
                .is_none()
        );
        let texto = i.lineas().join("\n");
        assert!(texto.contains("1. [FALLO] No hay conexión"));
        assert!(texto.contains("y 1 más"));
        assert!(texto.contains("2. [AVISO]"));
    }

    #[test]
    fn lo_desconocido_tambien_da_pasos() {
        let mut i = Informe::default();
        i.anotar(&"algo raro".into(), "", true);
        assert!(i.lineas().join("\n").contains("dotfiles-install.log"));
    }
}
