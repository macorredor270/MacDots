<div align="center">

<img src="docs/assets/banner.svg" alt="MAC · MacDots" width="100%" />

<br />
<br />

**Un escritorio completo para Arch y CachyOS con Hyprland: se instala con una orden y se actualiza con un botón.**

<p>
  <img src="https://img.shields.io/badge/MacDots-v1.1-EDEDED?style=flat-square&labelColor=111114" alt="MacDots v1.1" />
  <img src="https://img.shields.io/badge/OS-Arch%20%7C%20CachyOS-0C0C0E?style=flat-square&logo=archlinux&logoColor=EDEDED" alt="Arch / CachyOS" />
  <img src="https://img.shields.io/badge/WM-Hyprland-0C0C0E?style=flat-square&logo=wayland&logoColor=EDEDED" alt="Hyprland" />
  <img src="https://img.shields.io/badge/Shell-AGS%20v3%20%2B%20GTK4-0C0C0E?style=flat-square&logo=typescript&logoColor=EDEDED" alt="AGS v3 + GTK4" />
  <img src="https://img.shields.io/badge/Core-Rust-0C0C0E?style=flat-square&logo=rust&logoColor=EDEDED" alt="Rust" />
</p>
<p>
  <img src="https://img.shields.io/github/stars/macorredor270/MacDots?style=flat-square&labelColor=111114&color=EDEDED" alt="Estrellas" />
  <img src="https://img.shields.io/github/last-commit/macorredor270/MacDots?style=flat-square&labelColor=111114&color=EDEDED" alt="Último cambio" />
  <img src="https://img.shields.io/github/commit-activity/m/macorredor270/MacDots?style=flat-square&labelColor=111114&color=EDEDED" alt="Cambios al mes" />
  <img src="https://img.shields.io/github/actions/workflow/status/macorredor270/MacDots/actualizador.yml?style=flat-square&labelColor=111114&label=pruebas" alt="Pruebas" />
</p>

<img src="docs/assets/shot-desktop.jpg" alt="Escritorio MacDots con la barra y una terminal" width="100%" />

</div>

---

**[La guía completa, con todas las capturas →](docs/GUIA.md)**

---

## En cifras

| ≈36 000 | 12 | 10 MB | ≈100–135 MB |
|:---:|:---:|:---:|:---:|
| líneas propias | idiomas en la barra | por archivo en el chat | de memoria usa la barra |

Medidas en el repositorio y en un equipo en marcha. Además: 76 pruebas automáticas (58 de Rust y 18 del servidor) y las del actualizador, que se repiten en GitHub con cada cambio.

---

## Un vistazo

### Chat de la comunidad · `Super + M`

<img src="docs/assets/shot-chat.jpg" alt="Chat de la comunidad" width="100%" />

Al estilo Telegram: canal general, **mensajes directos cifrados de extremo a extremo**, archivos de hasta 90 MB, arrastrándolos o pegándolos con Ctrl+V, avatares, quién está en línea y pantalla completa (`F11`). Viene apagado: hasta que lo activas no se envía nada.

Cada mensaje nuevo llega como **notificación**, con botones para abrir el chat, silenciarlo una hora o silenciarlo. La campana de la cabecera lo vuelve a activar. El chat, el administrador de tareas y el selector de fondos aparecen **los primeros** en el lanzador (`Super + D`).

### Ajustes en vivo · `Super + ,`

<img src="docs/assets/shot-ajustes.jpg" alt="Panel de Ajustes" width="100%" />

Idioma, huecos y esquinas, cristal, monitores, audio por aplicación, Wi-Fi, Bluetooth, energía y diagnóstico, aplicados al momento.

<table>
<tr>
<td width="50%"><img src="docs/assets/shot-avisos.jpg" alt="Centro de avisos" /><p align="center"><sub><b>Un solo botón</b> para notificaciones, actualizaciones y mensajes</sub></p></td>
<td width="50%"><img src="docs/assets/shot-bienvenida.jpg" alt="Bienvenida" /><p align="center"><sub><b>Bienvenida</b> (<code>Super + H</code>) con atajos y novedades</sub></p></td>
</tr>
<tr>
<td width="50%"><img src="docs/assets/shot-fondos.jpg" alt="Selector de fondos" /><p align="center"><sub><b>Fondos</b> (<code>Ctrl + Alt + W</code>): la barra toma sus colores</sub></p></td>
<td width="50%"><img src="docs/assets/shot-bloqueo.jpg" alt="Pantalla de bloqueo" /><p align="center"><sub><b>Bloqueo</b> (<code>Super + L</code>) con PAM, sistema y música</sub></p></td>
</tr>
</table>

Las capturas las genera [`tools/capturas.sh`](tools/capturas.sh) en un escritorio aislado; las personas del chat son inventadas.

---

## Qué incluye

| | |
|---|---|
| **Barra** | Tres islas flotantes: escritorios, reloj y sistema, con desplegables que se cierran al retirar el cursor. |
| **Actualizar con un botón** | Comprueba cada 30 s, avisa, muestra cada paso con su estado y pide la contraseña en su propia ventana. |
| **Instalador en Rust** | Funciona desde cualquier shell o una TTY; si un paso falla sigue con el resto y lo cuenta en la Ayuda. |
| **Arranque propio** | Menú de GRUB, animación de encendido e inicio de sesión con el logo M. |
| **Doble clic** | Imágenes, PDF, vídeo, audio, comprimidos y documentos de Office abren sin preguntar. |
| **Extras** | Lanzador `rofi`, administrador de tareas, historial del portapapeles, capturas y grabación. |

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
| `Clic izq. logo Arch` | Menú rápido (Administrador de tareas, Apps, Ajustes, Fondos, Ayuda, Acerca de) |
| `Super + Q` | Cerrar ventana activa |
| `Super + 1–0` | Cambiar de escritorio (`Shift` mueve la ventana) |
| `Ctrl + Alt + W` | Selector de fondos de pantalla (`Super + Shift + W` aleatorio) |
| `Super + S` / `Super + Shift + S` | Captura de región / pantalla completa al portapapeles |
| `Super + Shift + V` | Historial del portapapeles (`rofi-clipboard`) |
| `Super + Shift + A` / `R` / `C` | Anotar captura / grabar pantalla / cuentagotas |
| `Super + N` | Centro de notificaciones |
| `Super + M` | Chat de la comunidad (`F11` pantalla completa) |
| `Super + L` | Pantalla de bloqueo nativa (con fallback a `hyprlock`) |
| `Ctrl + Alt + ↑ / ↓` | Volumen ±5 % (también teclas `XF86Audio*` y `XF86MonBrightness*`) |

---

## Comunidad y privacidad

El chat está **desactivado de fábrica**. Al activarlo se envían tu apodo, tu foto y lo que escribas, identificados por una clave al azar; nada sobre tu equipo. Los directos viajan cifrados con [`age`](https://age-encryption.org) y el servidor no puede leerlos. Todo se borra a los 30 días.

Puedes montar **tu propio servidor** con Docker: [`server/README.md`](server/README.md). El oficial está en `chat.macorredor.dev`; para usar otro, pon su dirección en `~/.config/macdots/comunidad.url`.

---

## Arquitectura y estructura

```text
MacDots/
├── instalar.sh                # Bootstrapper POSIX (sh / bash / zsh / fish / TTY)
├── actualizar.sh             # Actualizador incremental inteligente
├── Cargo.toml                # Workspace Rust unificado
├── app.tsx · style.css       # Shell AGS v3 + GTK4 y tokens Vercel/Geist + Liquid Glass
├── src/
│   ├── shell/                # Lo que siempre está: barra, popovers, OSD, bandeja, avisos y bloqueo
│   ├── apps/                 # Ventanas: ajustes, asistente, bienvenida, fondos, monitor, actualizador, chat
│   ├── components/           # Piezas compartidas (logo 3D, tarjeta del proyecto)
│   └── services/             # Estado y lógica sin interfaz (ajustes, audio, red, multimedia, chat…)
├── crates/
│   ├── shell-core/           # Daemon Rust residente (~4 MB RAM): Hyprland, PipeWire, sysfs, batería
│   ├── mac/                  # CLI MAC: fondo, screenshot, rofi-clipboard, fmt-code, claude-sessions
│   └── instalador/           # Instalador + actualizador + banner 3D MAC en Rust puro
├── server/                   # Servidor de la comunidad (Python, Docker)
├── local-share/              # Lanzadores que aparecen en rofi
├── config/                   # Dotfiles enlazados a ~/.config/ (Hyprland, Kitty, Rofi, Mako, Starship…)
├── extras/                   # GRUB, inicio de sesión (SDDM), Plymouth, ecualizador y Claude Code
├── i18n/                     # Traducciones (12 idiomas)
├── shell/                    # .zshrc y .bashrc
├── system/                   # Plantillas genéricas /etc/ (sysctl, NetworkManager, zram, systemd)
├── packages/                 # Listas de paquetes pacman y AUR
├── assets/ · samples/        # Iconos y logos de la interfaz · fondos de muestra
├── scripts/                  # Lo que usa el escritorio al funcionar (escaneo de fondos, PAM, contraseñas…)
├── tools/                    # Solo para desarrollar: generadores (GRUB, Plymouth, EQ, logos) y capturas
├── tests/                    # Pruebas del actualizador y de los scripts
├── web/                      # Web del proyecto (Vite)
├── estado.json               # Aviso público que lee la barra si el servidor cae
└── docs/                     # GUIA, ARQUITECTURA, INSTALADOR, ESTRUCTURA.md (mapa) e historial/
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
sh tests/actualizador.sh
python3 -m unittest discover -s server

# Verificar configuración de Hyprland y Rofi
Hyprland --verify-config -c config/hypr/hyprland.lua
rofi -config config/rofi/config.rasi -dump-config >/dev/null
```

Documentación detallada en [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md) y [docs/INSTALADOR.md](docs/INSTALADOR.md).
