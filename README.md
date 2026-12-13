<div align="center">

<img src="docs/assets/banner.svg" alt="MAC · MacDots" width="100%" />

<br />
<br />

**`MacDots` — entorno de escritorio minimalista y de ultra-baja latencia para Arch Linux / CachyOS + Hyprland.**  
*Estructura y tipografía estilo Vercel Geist · Materiales Apple Liquid Glass · Núcleo e instalador en Rust (`MAC`).*

<p>
  <img src="https://img.shields.io/badge/MacDots-v1.0%20Beta-EDEDED?style=flat-square&labelColor=111114" alt="MacDots v1.0 Beta" />
  <img src="https://img.shields.io/badge/OS-Arch%20%7C%20CachyOS-0C0C0E?style=flat-square&logo=archlinux&logoColor=EDEDED" alt="Arch / CachyOS" />
  <img src="https://img.shields.io/badge/WM-Hyprland-0C0C0E?style=flat-square&logo=wayland&logoColor=EDEDED" alt="Hyprland" />
  <img src="https://img.shields.io/badge/Shell-AGS%20v3%20%2B%20GTK4-0C0C0E?style=flat-square&logo=typescript&logoColor=EDEDED" alt="AGS v3 + GTK4" />
  <img src="https://img.shields.io/badge/Core-Rust%20Workspace-0C0C0E?style=flat-square&logo=rust&logoColor=EDEDED" alt="Rust" />
  <img src="https://img.shields.io/badge/License-MIT-0C0C0E?style=flat-square&labelColor=18181B" alt="MIT" />
</p>

<br />

<img src="docs/assets/shot-desktop.jpg" alt="Escritorio macdots en Hyprland" width="100%" />

</div>

---

## Galería

<table>
  <tr>
    <td width="50%">
      <img src="docs/assets/shot-terminal.jpg" alt="Terminal Kitty + Fastfetch" width="100%" />
      <p align="center"><sub><b>Kitty + Fastfetch + Starship</b> · paleta monocroma Geist</sub></p>
    </td>
    <td width="50%">
      <img src="docs/assets/shot-waves-kitty.jpg" alt="Escritorio macdots con wallpaper" width="100%" />
      <p align="center"><sub><b>Liquid Glass</b> · blur real por capa en Hyprland</sub></p>
    </td>
  </tr>
</table>

---

## Por qué `MacDots`

| Pilar | Detalle técnico |
| :--- | :--- |
| **Ligero y sin sondeos** (≈128 MB en total; el backend Rust, ~4 MB) | `crates/shell-core` (Rust) escucha sockets de Hyprland y `pactl subscribe` (misma API en tiempo real que `pavucontrol`) sin hacer *forks* en el tick de 1 Hz y deduplica snapshots JSON antes de emitir. |
| **Panel de Ajustes en tiempo real** | Ventana nativa (`Super + ,` o icono derecho de la barra) con control en vivo vía `hyprctl eval` (Hyprland Lua 0.57+) de **Hyprland** (`gaps`, `rounding`, `blur`, `Game Mode`), **Barra**, **Monitores HiDPI**, **Mezclador de audio por app**, **Wi-Fi**, **Bluetooth**, **Energía** y **Acerca de**. |
| **Administrador de tareas (`btop`)** | Monitor nativo de CPU, barras por núcleo, RAM/Caché/Swap y tabla de procesos (`/proc`) con búsqueda, ordenación y señales POSIX (`STOP`/`CONT`/`TERM`/`KILL`), accesible en el menú rápido del logo Arch (0 % CPU/RAM al cerrarse). |
| **Bienvenida (`Super + H`) y Actualizador nativo** | Modal de bienvenida, atajos, novedades y **Acerca de** con logo 3D `MAC` sincronizado al VSync nativo del monitor, comprobador discreto en segundo plano (cada 4 h + jitter) y actualizador nativo con consola terminal integrada. |
| **Diseño coherente** | Barra de 3 islas flotantes, popovers (menú rápido, calendario, sistema, audio/red, reproductor MPRIS, mapa de escritorios), OSD flotante, lockscreen nativo con PAM, selector de fondos 16:10, Rofi, Mako y Kitty compartiendo los mismos tokens. |
| **Instalador `MAC` ultrarrobusto** | `instalar.sh` en **POSIX `sh` puro** (compatible con `sh`, `bash`, `zsh`, `fish`, TTY pura `tty1–tty6`, chroot y shell de emergencia) con el mismo logo 3D raycast unificado en Rust puro. |
| **Actualización inteligente** | `./actualizar.sh` baja la última versión, compila solo lo que cambió y recarga la sesión en vivo. |
| **Claude Code integrado** | Configuración custom nativa en `extras/claude/` (`settings.json`, `CLAUDE.md`, agentes, comandos, skills, hooks y tema) enlazada automáticamente a `~/.claude/`. |

---

## Instalar y actualizar

```sh
git clone https://github.com/macorredor270/MacDots.git ~/MacDots
cd ~/MacDots && ./instalar.sh
```

Para actualizar, escribe `actualizar` en cualquier terminal (o `./actualizar.sh`).

Eso es todo: paquetes, configuración, fondos, instantáneas y ajustes de arranque van incluidos. Pide la contraseña una vez y repetirlo es seguro.

Si algún paso falla, el instalador sigue con lo demás, lo apunta en `~/.dotfiles-install.log` y lo verás en rojo en la Ayuda (`Super + H`), con un botón para abrir una issue ya rellenada. ¿Te gusta MacDots? [Dale una estrella](https://github.com/macorredor270/MacDots).

Idioma de la barra, el inicio de sesión y GRUB: el del sistema, o `./instalar.sh --idioma=XX` (`es en pt fr de it ru pl tr zh ja ko`). La barra se cambia además en Ajustes, con todas las distribuciones de teclado.

---

### En qué carpeta clonarlo

En la que quieras: se admiten espacios, acentos y comillas. El instalador deja en `~/.local/share/macdots` un acceso fijo al proyecto. **Si mueves la carpeta, ejecuta `./instalar.sh` desde su nuevo sitio** y los enlaces se rehacen.

### Cuando algo falla

El instalador termina con la sección **«Qué pasó y cómo arreglarlo»**: la causa de cada problema (sin conexión, disco lleno, pacman bloqueado, permisos, compilador…) y las órdenes para resolverlo. Los repetidos se agrupan y todo queda en `~/.dotfiles-install.log`. Repetir `./instalar.sh` es seguro.

---

## Terminal universal: zsh, bash y fish a la vez

La terminal es zsh, pero puedes escribir o pegar órdenes de las tres:

| Escribes | La ejecuta |
| :--- | :--- |
| `ls -la`, bucles y condiciones de zsh | zsh |
| `set -gx EDITOR nvim` | zsh, traducida a `export` (la variable se queda) |
| `for x in a b; echo $x; end`, `orden; and otra` | fish |
| `echo ${!matriz[@]}` y otra sintaxis que zsh no entiende | bash |
| `bash: …` o `fish: …` | la que digas |

Antes de ejecutar ves la línea convertida, y el historial guarda lo que tú escribiste. Ante la duda, zsh. No es un traductor de scripts: un `cd` o una función definidos dentro de una línea enviada a bash o fish no se quedan en tu sesión. Se apaga con `export MAC_SHELL_ROUTE=0`.

`bash` y `fish` comparten prompt y alias con zsh (`~/.config/macdots/alias.list`).

---

## Compatibilidad de hardware

El instalador de `MacDots` detecta automáticamente el equipo y adapta drivers, servicios, escalado y variables de Hyprland sin intervención manual:

| Entorno | Detección automática y ajustes aplicados |
| :--- | :--- |
| **Pendrive o disco USB** | Se detecta por el disco de la raíz (nunca un disco interno): registro en RAM, escrituras cortas, drivers de AMD e Intel para moverlo de equipo, sin instantáneas, sin resoluciones fijas y sin tocar el initramfs. |
| **PlayStation 4, 4 Pro y 5** *(experimental, sin probar en consola)* | Se reconocen por la GPU de su APU. No se toca arranque, initramfs ni kernel. Slim y Pro de PS5 no se distinguen. |
| **Sobremesa** | `max-performance.service`, `scx_lavd` (`sched_ext`), `ananicy-cpp`, `fstrim.timer`, `paccache.timer`, TCP BBR + `fq` y `zram` (`zstd`). |
| **Laptops (Intel / AMD)** | Batería nativa en la barra (oculta en sobremesa), `upower`, `power-profiles-daemon`, `sof-firmware` + `alsa-ucm-conf` (audio interno), `tap-to-click`, brillo de pantalla/teclado y HiDPI automático (`1.5x` / `2x` en `eDP-*` ≥ 2560px). |
| **Microsoft Surface** | Detección DMI, `iio-sensor-proxy` (sensores/rotación), `sof-firmware`, escalado HiDPI y aviso guiado para `linux-surface` + `iptsd`. |
| **NVIDIA / Híbridas (Optimus)** | Respeta kernels con módulo integrado (`linux-cachyos-nvidia-open`), soporta `mkinitcpio` / `dracut` / `booster`, y en GPUs híbridas instala `nvidia-prime` + `switcheroo-control` sin forzar `GBM_BACKEND=nvidia-drm` sobre la iGPU. |
| **Wi-Fi (MediaTek / Intel / Realtek)** | Genera dinámicamente `/etc/modprobe.d/99-wifi-rendimiento.conf` solo para drivers verificados (`mt7925e/u`, `mt7921e`, `iwlwifi`, `rtw89_pci`, `rtw88_pci`). |
| **Máquinas virtuales** | Detecta `qemu`/`kvm`, `vmware` y `virtualbox`, instala guest agents y añade `WLR_NO_HARDWARE_CURSORS=1` + `WLR_RENDERER_ALLOW_SOFTWARE=1`, omitiendo microcode y servicios bare-metal. |

---

## Arranque y fondo

El instalador pone la M-A-C en 3D al encender, reiniciar y apagar (Plymouth) y, si aún no has elegido fondo, la M de cristal. Si usas SDDM, instala su pantalla de inicio de sesión propia (`extras/sddm`); con autologin en tty1 no añade ninguna.
La barra se dibuja por CPU (menos RAM y la memoria de vídeo libre para juegos); `MACDOTS_GPU=1` la devuelve a la GPU.
El menú de GRUB (`extras/grub`) lleva logos, la M-A-C girando al entrar, los USB con cargador real y «Buscar más USB». Para quitarlo:
`sudo rm /etc/grub.d/99_macdots && sudo sed -i '/^GRUB_THEME=/d' /etc/default/grub && sudo grub-mkconfig -o /boot/grub/grub.cfg`.
Los logos de distribuciones son del tema de iconos Papirus (GPL-3.0); cada marca pertenece a su dueño.

Para quitar la animación: `sudo rm /etc/mkinitcpio.conf.d/90-macdots-plymouth.conf && sudo mkinitcpio -P`.

---

## Equipos distintos

- **Portátil:** bloquea antes de suspender al cerrar la tapa. Con dos gráficas, las pantallas las sigue moviendo la integrada.
- **Teclado:** se toma del sistema (`localectl`); se puede cambiar en Ajustes.
- **Limine o systemd-boot:** el menú con logos y USBs es solo para GRUB; el resto se instala igual.
- **Arranque seguro:** GRUB se queda sin tema.

---

## Atajos principales

| Atajo | Acción |
| :--- | :--- |
| `Super + Enter` | Abrir terminal (`kitty`) |
| `Super + D` | Lanzador de aplicaciones (`rofi` con búsqueda difusa `fzf`) |
| `Super + ,` | Panel de Ajustes de `MacDots` (Hyprland, Barra, Audio, Red, BT, Energía, Acerca de) |
| `Super + H` | Bienvenida, atajos, novedades, actualizador nativo y Acerca de |
| `Clic izq. logo Arch` | Menú rápido (Administrador de tareas `btop`, Apps, Ajustes, Fondos, Ayuda, Acerca de) |
| `Super + Q` | Cerrar ventana activa |
| `Super + 1–0` | Cambiar de escritorio (`Shift` mueve la ventana) |
| `Ctrl + Alt + W` | Selector de fondos de pantalla (`Super + Shift + W` aleatorio) |
| `Super + S` / `Super + Shift + S` | Captura de región / pantalla completa al portapapeles |
| `Super + V` | Historial del portapapeles (`rofi-clipboard`) |
| `Super + Shift + A` / `R` / `C` | Anotar captura / grabar pantalla / cuentagotas |
| `Super + N` | Centro de notificaciones |
| `Super + L` | Pantalla de bloqueo nativa (con fallback a `hyprlock`) |
| `Ctrl + Alt + ↑ / ↓` | Volumen ±5 % (también teclas `XF86Audio*` y `XF86MonBrightness*`) |

---

## Arquitectura y estructura

```text
MacDots/
├── instalar.sh                # Bootstrapper POSIX (sh / bash / zsh / fish / TTY)
├── actualizar.sh             # Actualizador incremental inteligente
├── Cargo.toml                # Workspace Rust unificado
├── app.tsx · style.css       # Shell AGS v3 + GTK4 y tokens Vercel/Geist + Liquid Glass
├── src/                      # Módulos TypeScript: bar, popovers, settings, osd, lockscreen, fondos, services
├── crates/
│   ├── shell-core/           # Daemon Rust residente (~4 MB RAM): Hyprland, PipeWire, sysfs, batería
│   ├── mac/                  # CLI MAC: fondo, screenshot, rofi-clipboard, fmt-code, claude-sessions
│   └── instalador/           # Instalador + actualizador + banner 3D MAC en Rust puro
├── config/                   # Dotfiles enlazados a ~/.config/ (Hyprland, Kitty, Rofi, Mako, Starship…)
├── extras/                   # GRUB, inicio de sesión (SDDM), Plymouth, ecualizador y Claude Code
├── i18n/                     # Traducciones (12 idiomas)
├── shell/                    # .zshrc y .bashrc
├── system/                   # Plantillas genéricas /etc/ (sysctl, NetworkManager, zram, systemd)
├── packages/                 # Listas de paquetes pacman y AUR
├── scripts/ · tests/         # Helpers Python (blur_lock_wall, scan_walls, check_pass) y tests
└── docs/                     # ARQUITECTURA.md, INSTALADOR.md, AUDITORIA.md y capturas
```

---

## Desarrollo y verificación

```sh
# Rust (formato, tests, clippy estricto y compilación release)
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo build --release --workspace

# TypeScript y Python
npx -y -p typescript tsc --noEmit --skipLibCheck -p tsconfig.json
python3 -m unittest discover -s tests

# Verificar configuración de Hyprland y Rofi
Hyprland --verify-config -c config/hypr/hyprland.lua
rofi -config config/rofi/config.rasi -dump-config >/dev/null
```

Documentación detallada en [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md) y [docs/INSTALADOR.md](docs/INSTALADOR.md).
