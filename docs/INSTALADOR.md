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
| `--solo=FASE` | Ejecuta únicamente una fase: `copia`, `kde`, `paquetes`, `enlaces`, `equipo`, `shell`, `servicios`, `tema`, `sistema`, `verificar` |
| `--mantener-kde` | Con KDE Plasma instalado, no quita sus paquetes (la copia y la sesión por defecto sí se hacen) |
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

Antes de la primera instalación se guarda todo lo que define tu escritorio, venga de Omarchy, de otra distro o de tus propios dotfiles:

- `~/.dotfiles-backup-FECHA.tar.gz`: toda `~/.config` (sin cachés), los dotfiles de la carpeta personal (`.bashrc`, `.zshrc`, `.profile`, `.gitconfig`…), `~/.local/bin`, `~/.local/share/{applications,fonts,icons,themes,omarchy}` y `~/.claude`. Incluye una ficha con los paquetes instalados, los servicios activos, la shell y la distro. Las carpetas ajenas de más de 300 MB que MacDots no toca (perfiles de navegador, por ejemplo) se dejan fuera y se avisa.
- `~/.dotfiles-sistema-FECHA.tar.gz`: los archivos de `/etc` y `/boot` que el instalador puede cambiar (gestor de sesión, GRUB/Limine, mkinitcpio, pacman.conf, servicios). Necesita sudo.
- Además, cada archivo que se sustituye se aparta antes en `~/.dotfiles-backup-FECHA/`, y en btrfs hay instantáneas de snapper antes de cada actualización.

Toda la salida queda en `~/.dotfiles-install.log`.

Para volver a tu escritorio de antes:

```sh
mac restaurar                      # lista las copias
mac restaurar original             # tu configuración de antes de MacDots
mac restaurar original --sistema   # también /etc, /boot, la shell y el initramfs
mac restaurar original --sistema --paquetes   # y los paquetes: idéntico a como estaba
```

No borra nada: lo que hay en ese momento se aparta en `~/.dotfiles-antes-de-restaurar-FECHA/`. Lo que MacDots no toca (navegador, editor…) se queda como esté, con tus cambios posteriores; `--todo` lo revierte también. Los servicios de usuario que paró el instalador vuelven a activarse. `--paquetes` enseña qué quitará y qué reinstalará antes de hacerlo; reinstala cada paquete en su versión exacta (`pacman -U` desde `~/.dotfiles-backup-FECHA-paquetes/` o la caché de pacman; si ya no está, usa la del repositorio y lo avisa) y recupera su motivo de instalación (explícito o dependencia). Los paquetes se restauran antes que `/etc`, para que pacman no pise lo restaurado.

---

## Encima de Omarchy u otra distro muy modificada

El instalador reconoce Omarchy, HyDE, ML4W, end-4 (illogical-impulse), JaKooLit, Caelestia y HyprPanel, y también barras o notificadores sueltos. En la fase «Otros escritorios», después de la copia:

- Aparta su configuración de barras, lanzadores y demonios (walker, elephant, swaync, dunst, uwsm, wofi, fuzzel…) y sus entradas de inicio automático. Todo queda en la copia.
- Desactiva sus servicios de usuario (waybar, mako, swaync, hypridle, hyprpaper…). Si están activados para todos los usuarios, los tapa (`mask`).
- Impide que otro notificador se active solo por D-Bus: las notificaciones siempre las muestra la barra de MacDots.
- Cierra lo que siga abierto de la sesión anterior y, al final, la verificación avisa si algo se sigue cruzando.

No se desinstala nada. `mac restaurar original --sistema` lo deja como estaba.

## Si tienes KDE Plasma

La fase «kde» (justo después de «Otros escritorios») sustituye Plasma por Hyprland:

1. La copia lo guarda todo antes: `~/.config` entera (también las carpetas grandes), datos de KDE de `~/.local` (kwallet, plasma, konsole, dolphin…), `/etc/pam.d/sddm`, `/var/lib/sddm/state.conf`, las versiones exactas de los paquetes (`paquetes-versiones.txt`), su motivo de instalación (`dependencias.txt`) y los `.pkg` que se van a quitar en `~/.dotfiles-backup-FECHA-paquetes/`. Si ya había una copia sin KDE, se hace otra.
2. Aparta el inicio automático de Plasma y desactiva sus servicios de usuario (sin pararlos si estás dentro de Plasma).
3. Pone Hyprland como sesión por defecto de SDDM (`state.conf`) y cambia el autologin de Plasma a Hyprland.
4. Quita los paquetes de KDE sin preguntar, solo si la copia (tar, `.pkg` e instantánea de snapper) terminó bien y Hyprland está instalado. Se conservan `sddm`, `polkit-kde-agent`, `qt6*`, lo que MacDots instala y lo que otro paquete necesita. `--mantener-kde` se salta este paso.

Si estás dentro de Plasma, cierra la sesión y entra en Hyprland desde SDDM. Para volver: `mac restaurar original --sistema --paquetes --si` y reinicia (mismos paquetes y versiones cuando el `.pkg` se guardó o seguía en la caché).

## Seguridad

Fase «Seguridad» y página **Ajustes → Seguridad**, con un interruptor por capa y su estado real:

| Capa | Por defecto | Qué hace |
|---|---|---|
| Cortafuegos (ufw) | activado | Bloquea lo que entra sin pedirlo. Abre KDE Connect, LocalSend, Syncthing y SSH (con límite de intentos) si los tienes. Si ya tenías ufw activo, tus reglas se quedan. |
| SSH endurecido | activado (si hay `openssh`) | `/etc/ssh/sshd_config.d/50-macdots.conf`: sin root, 3 intentos, sin X11; quita la contraseña solo si ya entras con clave. Se prueba con `sshd -t` antes de aplicarlo y sshguard bloquea a quien prueba contraseñas. |
| Núcleo y red | activado | `/etc/sysctl.d/99-macdots-seguridad.conf`: sin redirecciones ICMP ni rutas trucadas, `kptr_restrict=2`, enlaces protegidos. No afloja nada de lo que trae la distro. |
| Llavero al iniciar sesión | activado | gnome-keyring se abre con tu contraseña de SDDM: Wi-Fi, navegador y apps guardan sus claves cifradas. |
| Mitigaciones de CPU | **desactivado** | `mitigations=off` en la línea del kernel (GRUB, Limine o systemd-boot; el tema de GRUB no se toca). Activarlas es más seguro pero cuesta rendimiento (≈0–3 % jugando, 5–15 % compilando o con máquinas virtuales). |

Lo elegido en Ajustes se guarda en `~/.config/macdots/seguridad` y el instalador lo respeta en cada actualización. Desde una terminal: `target/release/instalador seguridad estado | activar CAPA | desactivar CAPA`.

## Compatibilidad e informes

Al empezar, el instalador dice cuántas veces se instaló MacDots en tu modelo y en qué pasos falló. Al terminar
manda el resultado de esta instalación (modelo, CPU, GPU, distro, gestor de arranque y pasos con fallos), sin
nombre, usuario, carpetas ni direcciones. `MACDOTS_SIN_INFORMES=1 ./instalar.sh` o «no» en
`~/.config/macdots/informes` lo desactiva. La lista se ve en Ajustes → Diagnóstico → Equipos probados.

## Al terminar

Siempre se recomienda reiniciar. En una terminal, el instalador pregunta «¿Reiniciar ahora? [s/N]»; con `--si`, desde el botón Actualizar o sin terminal, solo lo aconseja.

## Más rápido

- En una versión publicada (`v1.0.0`, `v1.0.1`…) el instalador descarga los binarios ya compilados de la release, comprueba su SHA-256 y que arrancan en tu equipo; así no hace falta instalar ni ejecutar Rust. Si algo no cuadra (otra versión, cambios locales, sin red), compila como siempre. `MACDOTS_COMPILAR=1 ./instalar.sh` obliga a compilar.
- pacman descarga varios paquetes a la vez (`ParallelDownloads = 5`) si no lo tenías activado; la copia del `pacman.conf` original queda en `/etc/pacman.conf.antes-de-macdots`.
- Antes de actualizar se renuevan las firmas (`archlinux-keyring`, `cachyos-keyring`), se activa la hora por red si estaba desincronizada y se avisa si un portátil está sin cargador.
