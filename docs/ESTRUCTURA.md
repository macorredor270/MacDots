# Estructura del proyecto

Mapa de MacDots para saber dónde tocar cada cosa. Antes de mover algo, lee
**Rutas fijas**: hay equipos instalados que dependen de ellas.

## Raíz

| Ruta | Qué es |
|---|---|
| `app.tsx`, `style.css` | Entrada de la shell (AGS v3 + GTK4) y todos sus estilos |
| `instalar.sh`, `actualizar.sh` | Instalar y actualizar (los usa la gente y el botón de la barra) |
| `Cargo.toml` | Workspace de Rust (`crates/`); la versión de MacDots está aquí |
| `package.json`, `tsconfig.json`, `env.d.ts` | Herramientas de TypeScript |
| `estado.json` | Aviso público que la barra lee de GitHub si el servidor no responde |

## Shell (`src/`)

| Carpeta | Contenido |
|---|---|
| `src/shell/` | Lo que siempre está en pantalla: `bar/`, `popovers/`, `osd/`, `tray/`, `notifications/`, `lockscreen/` |
| `src/apps/` | Ventanas que se abren: `settings/` (Ajustes, una página por archivo), `setup/` (asistente de primer arranque), `welcome/` (Super+H), `fondos/`, `taskmanager/`, `updater/`, `community/` (chat) |
| `src/components/` | Piezas compartidas: logo 3D (`MacAscii3D`), tarjeta del proyecto y `VERSION` |
| `src/services/` | Lógica y estado sin interfaz: ajustes, audio, red, multimedia, tema, chat, zona horaria… |
| `src/i18n.ts` | `tx()`; los textos están en `i18n/ui.jsonl` (12 idiomas, un test comprueba que no falte ni sobre ninguno) |

Regla: la interfaz importa de `services/`; `services/` no importa interfaz.

## Rust (`crates/`)

| Crate | Qué hace |
|---|---|
| `instalador` | Instalación por fases, copia y diagnóstico; subórdenes `seguridad`, `sddm`, `energia`, `compat` |
| `mac` | Orden `mac`: fondos, capturas, portapapeles, volumen, `limpiar`, `restaurar`, `fallos` |
| `shell-core` | Demonio residente que da a la shell datos de Hyprland, PipeWire y sysfs |

## Dotfiles y sistema

| Carpeta | Destino |
|---|---|
| `config/` | Enlazado en `~/.config/` (Hyprland, Kitty, Rofi, Mako, Starship…) |
| `shell/` | `.zshrc` y `.bashrc` |
| `local-share/` | Lanzadores e iconos en `~/.local/share/` |
| `system/etc/` | Plantillas que se copian a `/etc` (sysctl, NetworkManager, zram…) |
| `extras/` | GRUB, SDDM, Plymouth, ecualizador de PipeWire y Claude Code |
| `packages/` | Listas de paquetes pacman y AUR |

## Scripts, herramientas y pruebas

| Carpeta | Contenido |
|---|---|
| `scripts/` | Lo que el escritorio ejecuta al funcionar: `macdots-shell`, escaneo de fondos, desenfoque del bloqueo, PAM, petición de contraseña, binarios precompilados |
| `tools/` | Solo para desarrollar: `gen_grub_theme.sh`, `gen_boot_theme.py`, `gen_eq.py`, `gen_mac_logos.py`, `capturas.sh`, `capturas_grub.sh`, `typecheck.sh` |
| `tests/` | Pruebas del actualizador y de los scripts de Python |
| `server/` | Servidor de la comunidad (chat, informes de fallos, compatibilidad) y su `README` |
| `web/` | Web del proyecto (Vite + React) |
| `docs/` | Guía, arquitectura, instalador, este mapa y `historial/` (auditorías antiguas) |
| `assets/`, `samples/` | Iconos y logos de la interfaz · fondos de muestra |

## Rutas fijas

Estas rutas las usan equipos ya instalados (enlaces simbólicos, servicios o
URLs). Si se mueven, alguien puede quedarse sin barra al actualizar:

- `app.tsx` y `scripts/macdots-shell`: `config/hypr/hyprland.lua` busca la barra ahí.
- `config/`, `shell/`, `local-share/`: los enlaces de `~/.config`, `~/.zshrc`… apuntan a ellas.
- `instalar.sh`, `actualizar.sh`: los nombran la guía, el actualizador y la barra.
- `estado.json`: la barra lo descarga de `raw.githubusercontent.com/…/main/estado.json`.
- `config/comunidad.url`: dirección del servidor que leen la barra, `mac` y el instalador.
- `extras/grub/macdots/theme.txt` y `extras/plymouth/macdots/macdots.script`: no se
  tocan (ni sus comentarios) para no reinstalar GRUB o Plymouth en cada actualización.
  Sus comentarios citan `scripts/gen_*`; los generadores están en `tools/`.

## Comprobar antes de subir

```sh
cargo fmt --all -- --check && cargo clippy --workspace --all-targets && cargo test --workspace
npm run typecheck   # tools/typecheck.sh: solo cuentan los errores de MacDots (npm install la primera vez)
(cd web && npx tsc --noEmit && npx vite build)   # la web tiene su propio tsconfig
(cd server && python -m unittest test_comunidad)
sh tests/actualizador.sh
./target/release/instalador --simular
```
