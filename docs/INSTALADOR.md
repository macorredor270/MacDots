# Guía del Instalador de MacDots (MAC)

El instalador está dividido en dos piezas:
1. **`install.sh`** (POSIX `sh` puro): funciona desde `sh`, `bash`, `zsh`, `fish`, `dash`, consolas TTY (`tty1–tty6`) y shells de emergencia. Si falta `cargo`, instala `rust base-devel git` en Arch/CachyOS y compila `target/release/instalador`.
2. **`crates/instalador`** (Rust): realiza el reconocimiento de hardware, copia de seguridad, instalación de paquetes, enlaces de configuración, ajustes del equipo y verificación final.

---

## Opciones disponibles

| Opción | Descripción |
| --- | --- |
| `--actualizar`, `-u` | Trae cambios del repo (`git pull --ff-only`) y aplica/recarga solo lo modificado (equivale a `./actualizar.sh`) |
| `--simular`, `-n` | Simula todas las fases sin modificar archivos ni ejecutar comandos con efectos |
| `--si`, `-y`, `--yes` | Modo no interactivo (no pregunta por perfil ni monitores; ideal en TTY/scripts) |
| `--solo=FASE` | Ejecuta únicamente una fase: `copia`, `paquetes`, `enlaces`, `equipo`, `shell`, `servicios`, `tema`, `sistema`, `verificar` |
| `--sin-paquetes` | Salta `pacman`, drivers y AUR |
| `--sin-sistema` | Salta `systemctl` y archivos en `/etc/` |
| `--sin-rendimiento` | Salta `sysctl`, `modprobe` Wi-Fi y servicios de rendimiento |
| `--pantallas` | Fuerza la reconfiguración interactiva de `~/.config/hypr/equipo.lua` |
| `-h`, `--help` | Muestra la ayuda |

---

## Compatibilidad con TTY y shells de emergencia

- **Degradación automática a ASCII**: cuando `TERM=linux`, `TERM=dumb` o falta locale UTF-8, los separadores Unicode (`▌`, `·`, `→`) pasan automáticamente a ASCII (`>`, `-`, `->`).
- **Sin `systemd` activo (chroot / emergencia)**: si `/run/systemd/system` no existe, el instalador omite las llamadas a `systemctl` en vivo con un aviso claro en lugar de abortar.
- **Sin sesión gráfica (`WAYLAND_DISPLAY` / `DBUS`)**: omite `gsettings`, restauración de wallpaper y `systemctl --user`, dejando todo listo para el primer arranque gráfico.

---

## Correcciones integradas (NVIDIA, CachyOS y Wi-Fi)

- **Kernels con módulo NVIDIA integrado** (como `linux-cachyos-nvidia-open`): el instalador detecta el módulo real antes de intentar instalar otro driver para evitar conflictos de paquetes.
- **Initramfs multi-herramienta**: detecta automáticamente `mkinitcpio`, `dracut` o `booster` tras escribir la configuración de módulos NVIDIA.
- **Wi-Fi dinámico**: inspecciona `/sys/class/net/*/device/driver` y solo genera `/etc/modprobe.d/99-wifi-rendimiento.conf` para drivers verificados (`mt7925e`, `mt7925u`, `iwlwifi`).
- **AUR sin root**: `paru` y `makepkg` se ejecutan siempre con el usuario normal, nunca bajo `sudo`.

---

## Copias de seguridad y recuperación

Antes de tocar cualquier archivo existente, el instalador crea un único respaldo inicial en `~/.dotfiles-backup-FECHA.tar.gz` y registra toda la salida en `~/.dotfiles-install.log`.

Para restaurar tu configuración anterior:

```sh
tar -C ~ -xzf ~/.dotfiles-backup-FECHA.tar.gz
```
