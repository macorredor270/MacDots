# MacDots

**Un escritorio completo para Arch y CachyOS con Hyprland: se instala con una orden y se actualiza con un botón.**

![Escritorio de MacDots](docs/assets/desktop.webp)

La barra, los ajustes, el bloqueo y el resto de ventanas son [Quickshell](https://quickshell.org) (QML). Toda la lógica está en Rust.

## Instalar

```sh
git clone https://github.com/macorredor270/MacDots.git ~/MacDots
cd ~/MacDots && ./install.sh
```

Lo primero es elegir el idioma, entre 12. Instala los paquetes, enlaza la configuración y prepara el arranque. Guarda antes una copia de lo que había, y repetirlo es seguro.

| Opción | Efecto |
|---|---|
| `--simular` | Enseña lo que haría, sin tocar nada |
| `--idioma=XX` | `es en pt fr de it ru pl tr zh ja ko`; sin preguntar. Vale también para el escritorio |
| `--mantener-kde` | Conserva los paquetes de KDE Plasma |

Puedes clonarlo en cualquier carpeta. Si la mueves, ejecuta `./install.sh` desde el sitio nuevo.

**Actualizar:** con el botón de la barra o escribiendo `actualizar` en una terminal.
**Volver atrás:** `mac restaurar` recupera el escritorio que tenías antes.

## Los escritorios, en un cubo

Pulsa `Super` y gira entre tus escritorios.

![El cubo de escritorios girando](docs/assets/cube.webp)

## Qué incluye

- **Barra:** escritorios, reloj, métricas, música, bandeja y avisos, con desplegables.
- **Ajustes en vivo:** ventanas, pantallas, teclado, sonido, red, energía, seguridad y diagnóstico.
- **Fondos:** el acento de la interfaz, la terminal y GTK toman sus colores.
- **Bloqueo propio:** en un proceso aparte, así que sigue ahí aunque se cierre la barra.
- **Chat de la comunidad:** canal general, mensajes directos cifrados de extremo a extremo y archivos.
- **Agentes en la terminal:** `agents` abre un chat con Claude, Codex, OpenCode, Copilot y otros, cada uno con su cuenta; `claude` empieza en Claude.
- **Arranque:** temas para GRUB, Limine, rEFInd, Syslinux, Plymouth y SDDM, y logo en las imágenes unificadas del kernel. Funciona con discos LUKS2. Para volver atrás en Limine, rEFInd, Syslinux o un preset de mkinitcpio, restaura su copia `.macdots-backup`.
- **Además:** administrador de tareas, luz nocturna, ecualizador, historial del portapapeles, capturas y grabación.

### Desplegables de la barra

![Música, calendario, avisos y sistema](docs/assets/popovers.webp)

| | |
|---|---|
| **Ajustes en vivo**<br>![Ajustes](docs/assets/settings.webp) | **Fondos**<br>![Fondos de pantalla](docs/assets/wallpapers.webp) |
| **Agentes**<br>![Chat de agentes en la terminal](docs/assets/agents.webp) | **Chat**<br>![Chat de la comunidad](docs/assets/chat.webp) |
| **Bloqueo**<br>![Pantalla de bloqueo](docs/assets/lock.webp) | **Administrador de tareas**<br>![Administrador de tareas](docs/assets/tasks.webp) |

Las capturas son de un escritorio aislado y las personas del chat son inventadas.

## Atajos

| Atajo | Acción |
|---|---|
| `Super` | Los escritorios en un cubo; otra vez, o `Enter`, entra en el elegido |
| `Super + Enter` | Terminal |
| `Super + Espacio` | Inicio: aplicaciones, ventanas, ajustes y órdenes |
| `Super + ,` | Ajustes |
| `Super + H` | Ayuda, todos los atajos y novedades |
| `Super + Q` | Cerrar la ventana |
| `Super + 1…0` | Cambiar de escritorio; con `Shift`, llevar la ventana |
| `Super + L` | Bloquear |
| `Super + N` | Avisos |
| `Super + M` | Chat |
| `Super + S` | Capturar una región; con `Shift`, la pantalla entera |
| `Super + Shift + V` | Historial del portapapeles |
| `Super + Shift + R` | Empezar o terminar una grabación |
| `Ctrl + Alt + W` | Fondos |
| `Ctrl + Shift + Esc` | Administrador de tareas |

Los tuyos van en `~/.config/hypr/personal.lua`: las actualizaciones no lo tocan. En la terminal, `mac ayuda` enseña el resto de órdenes.

## Equipos

El instalador reconoce el equipo y elige controladores y servicios: gráficas AMD, Intel y NVIDIA, portátiles con dos gráficas, discos USB y máquinas virtuales. No todo ese hardware está probado; [docs/PARITY.md](docs/PARITY.md) dice qué se ha comprobado.

## Privacidad

El chat viene apagado: hasta que lo activas no envía nada. Las claves que guarda en tu equipo se pueden cifrar con contraseña. Para usar tu propio servidor, escribe su dirección en `~/.config/macdots/community.url` y sigue [`compose.yaml`](crates/server/deploy/compose.yaml).

## Desarrollo

```sh
cargo xtask check     # formato, clippy, pruebas, licencias, traducciones y QML
cargo xtask format
```

La estructura, las reglas y las decisiones están en [docs/STRUCTURE.md](docs/STRUCTURE.md).

## Gracias

- [@SrWiest](https://github.com/SrWiest), por avisar de que el instalador daba un fallo con Limine.

## Licencia

[MIT](LICENSE). Los logos de las distribuciones de los menús de GRUB, rEFInd y Syslinux son del tema de iconos Papirus (GPL-3.0); cada marca es de su dueño.
