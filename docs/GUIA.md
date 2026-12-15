# MacDots 1.1 — la guía completa

Un escritorio completo para **Arch y CachyOS con Hyprland**. Se instala con una orden y se actualiza con un botón.

![Escritorio MacDots](assets/shot-desktop.jpg)

> Las capturas se generan solas en un escritorio aislado ([`tools/capturas.sh`](../tools/capturas.sh) y [`tools/capturas_grub.sh`](../tools/capturas_grub.sh)). Las personas del chat son inventadas y el administrador de tareas solo enseña los procesos del propio escritorio.

## Índice

1. [Instalar y actualizar](#instalar-y-actualizar)
2. [El arranque](#el-arranque)
3. [La barra y sus desplegables](#la-barra-y-sus-desplegables)
4. [Ajustes](#ajustes)
5. [Chat de la comunidad](#chat-de-la-comunidad)
6. [Avisos](#avisos)
7. [Actualizador](#actualizador)
8. [Administrador de tareas](#administrador-de-tareas)
9. [Lanzador](#lanzador)
10. [Fondos y colores](#fondos-y-colores)
11. [Bienvenida](#bienvenida)
12. [Bloqueo](#bloqueo)
13. [Doce idiomas](#doce-idiomas)
14. [Terminal](#terminal)
15. [Atajos de teclado](#atajos-de-teclado)
16. [Equipos compatibles](#equipos-compatibles)
17. [Privacidad y seguridad](#privacidad-y-seguridad)
18. [Tu propio servidor de chat](#tu-propio-servidor-de-chat)
19. [Cómo está hecho](#cómo-está-hecho)
20. [Capturas de las primeras versiones](#capturas-de-las-primeras-versiones)

---

## Instalar y actualizar

```sh
git clone https://github.com/macorredor270/MacDots.git ~/MacDots
cd ~/MacDots && ./instalar.sh
```

Pide la contraseña una vez y se puede repetir sin miedo. Si un paso falla, sigue con los demás, explica qué pasó y cómo arreglarlo, y lo apunta en `~/.dotfiles-install.log`.

Para actualizar: el botón de la campana, o `actualizar` en cualquier terminal. No se pierde nada tuyo: tus cambios se apartan y tus commits quedan en una rama de respaldo.

Si una actualización se corta (se va la luz, la red o se cierra la sesión), **al repetirla sigue por donde iba**: lo terminado no se rehace, y el actualizador te recuerda que quedó a medias.

Se puede clonar en cualquier carpeta. Si la mueves, ejecuta `./instalar.sh` desde su sitio nuevo.

## El arranque

**Menú de GRUB** con el logo de cada sistema, instantáneas y memorias USB:

![Menú de arranque](assets/galeria/grub.jpg)

**Animación al encender, reiniciar y apagar** (Plymouth), con la M-A-C en 3D:

![Animación de arranque](assets/galeria/arranque-animacion.jpg)

**Inicio de sesión** propio para SDDM:

![Inicio de sesión](assets/galeria/inicio-de-sesion.jpg)

## La barra y sus desplegables

Tres islas flotantes: escritorios a la izquierda, reloj en el centro, y sistema, campana y ajustes a la derecha. Los desplegables se cierran solos al retirar el cursor.

| Menú principal | Calendario |
|:---:|:---:|
| ![Menú](assets/galeria/desplegable-menu.jpg) | ![Calendario](assets/galeria/desplegable-clock.jpg) |
| **Sistema** | **Escritorios** |
| ![Sistema](assets/galeria/desplegable-system.jpg) | ![Escritorios](assets/galeria/desplegable-workspaces.jpg) |

## Ajustes

`Super + ,`. Todo se aplica y se guarda al momento.

![Ajustes](assets/shot-ajustes.jpg)

| Escritorio y Hyprland | Barra e interfaz |
|:---:|:---:|
| ![Escritorio](assets/galeria/ajustes-escritorio.jpg) | ![Barra](assets/galeria/ajustes-barra.jpg) |
| **Pantallas y entrada** | **Audio y mezclador** |
| ![Pantallas](assets/galeria/ajustes-pantallas.jpg) | ![Audio](assets/galeria/ajustes-audio.jpg) |
| **Comunidad** | **Acerca de** |
| ![Comunidad](assets/galeria/ajustes-comunidad.jpg) | ![Acerca de](assets/galeria/ajustes-acerca.jpg) |

Además: red, Bluetooth, sistema y energía, y diagnóstico.

## Chat de la comunidad

`Super + M`. Un chat entre las personas que usan MacDots, en todo el mundo.

![Chat](assets/shot-chat.jpg)

- Canal **general** y **mensajes directos cifrados de extremo a extremo**.
- Archivos de hasta **90 MB**: botón de adjuntar, arrastrándolos sobre la ventana o pegándolos con `Ctrl+V` (imágenes y archivos copiados). Doble clic en una imagen la abre; clic derecho sobre un mensaje: copiar, abrir, descargar o denunciar.
- **Editar** tus mensajes de texto hasta **2 horas** después de enviarlos (clic derecho → Editar, o `↑` con el cuadro vacío). Quedan marcados como «editado» solo si el texto cambió.
- Avisa cuando alguien **está escribiendo** (los tres puntitos) y no te arrastra al final si estás leyendo mensajes antiguos: sale un botón para volver abajo.
- Apodo, foto y frase; quién está en línea en tiempo real. Al cambiar de foto se ajusta dentro del círculo (zoom con la rueda, arrastrar para moverla).
- Pantalla completa con `F11`.
- Bloquear y denunciar a otras personas.

**Viene apagado.** Se enciende en Ajustes → Chat, donde se aceptan las normas. Hasta entonces no se envía nada.

| Límite | Valor |
|---|---|
| Tamaño por archivo | 90 MB |
| Subidas por persona | 1 GB al día |
| Espacio total de archivos | 10 GB (los mensajes no cuentan) |
| Caducidad | 30 días |
| Mensaje | 2000 caracteres |
| Ritmo | 8 mensajes seguidos y después uno cada 2 s |
| Editar | hasta 2 horas después de enviar |
| Cuenta nueva | el primer minuto sin archivos ni directos, con cuenta atrás |

## Avisos

Cada mensaje nuevo llega como notificación, con botones para **abrir el chat**, **silenciar una hora** o **silenciar**. La campana de la cabecera del chat lo reactiva, y en Ajustes hay un interruptor general.

![Aviso del chat](assets/galeria/aviso-chat.jpg)

El centro de avisos (`Super + N`) junta notificaciones, actualizaciones del sistema y de MacDots:

![Centro de avisos](assets/shot-avisos.jpg)

## Actualizador

Comprueba cada 30 segundos y avisa. La actualización se sigue paso a paso, con lo que salió bien y lo que no:

![Pasos](assets/galeria/actualizador-pasos.jpg)

Debajo hay **una terminal de verdad**: te puedes desplazar, escribir y contestar cuando `sudo` pide la contraseña (salta a ella sola).

![Terminal pidiendo la contraseña](assets/galeria/actualizador-terminal.jpg)

Al acabar, la terminal sigue abierta para lo que necesites:

![Terminado](assets/galeria/actualizador-terminado.jpg)

`Ctrl + Shift + C` y `Ctrl + Shift + V` copian y pegan.

## Administrador de tareas

`Ctrl + Shift + Esc`. CPU con un medidor por núcleo, memoria y swap. Las cabeceras ordenan; se busca por nombre, PID, usuario u orden; y se puede pausar, reanudar, terminar o forzar un proceso.

![Administrador de tareas](assets/galeria/administrador.jpg)

## Lanzador

`Super + D`. El chat, el administrador de tareas y el selector de fondos salen los primeros, en tu idioma.

![Lanzador](assets/galeria/lanzador.jpg)

## Fondos y colores

`Ctrl + Alt + W` abre el selector; `Super + Shift + W` pone uno al azar. Los colores del escritorio salen del fondo.

![Selector de fondos](assets/shot-fondos.jpg)

## Bienvenida

`Super + H`. Atajos, novedades, diagnóstico y acceso a todo lo demás. Se abre sola cada vez que enciendes el equipo; para que no salga, desmarca «Mostrar al iniciar el equipo» (abajo a la izquierda) o desactívalo en Ajustes → Barra e interfaz.

![Bienvenida](assets/shot-bienvenida.jpg)

## Bloqueo

`Super + L`.

![Bloqueo](assets/shot-bloqueo.jpg)

## Doce idiomas

Español, English, Português, Français, Deutsch, Italiano, Русский, Polski, Türkçe, 中文, 日本語 y 한국어. Se toma el del sistema y se cambia en Ajustes.

![La Bienvenida en los doce idiomas](assets/galeria/idiomas.jpg)

## Terminal

La terminal es zsh, pero puedes pegar órdenes de zsh, bash o fish: antes de ejecutar ves la línea convertida y el historial guarda lo que escribiste. Ante la duda, zsh. No es un traductor de scripts. Se apaga con `export MAC_SHELL_ROUTE=0`.

| Escribes | La ejecuta |
|---|---|
| Bucles y condiciones de zsh | zsh |
| `set -gx EDITOR nvim` | zsh, traducida a `export` |
| `for x in a b; echo $x; end` | fish |
| `echo ${!matriz[@]}` | bash |
| `bash: …` o `fish: …` | la que digas |

Además, con un doble clic se abren imágenes, PDF, vídeo, audio, comprimidos y documentos de Office.

## Atajos de teclado

| Atajo | Acción |
|---|---|
| `Super + Enter` · `Ctrl + Alt + T` | Terminal |
| `Super + E` | Archivos |
| `Super + D` · `Alt + Espacio` | Lanzador |
| `Super + Tab` | Cambiar de ventana |
| `Super + R` | Ejecutar una orden |
| `Super + ,` | Ajustes |
| `Super + H` | Bienvenida y ayuda |
| `Super + M` | Chat |
| `Super + N` | Avisos |
| `Ctrl + Shift + Esc` | Administrador de tareas |
| `Super + W` · `B` · `A` | Wi-Fi · Bluetooth · Audio |
| `Super + Esc` | Energía |
| `Super + L` | Bloquear |
| `Super + Q` | Cerrar la ventana |
| `Super + F` · `V` · `P` · `J` | Pantalla completa · flotante · pseudo · dividir |
| `Super + flechas` (`Shift` mueve) | Cambiar de ventana |
| `Super + 1–0` (`Shift` mueve) | Escritorios |
| `Super + rueda` | Escritorio siguiente o anterior |
| `Super + arrastrar` (izq. / der.) | Mover / redimensionar |
| `Super + S` · `Super + Shift + S` | Captura de región · de pantalla |
| `Ctrl + Alt + P` | Captura y copia la ruta |
| `Super + Shift + A` · `R` · `C` | Anotar · grabar · cuentagotas |
| `Super + Shift + V` | Historial del portapapeles |
| `Super + .` | Emojis |
| `Ctrl + Alt + W` · `Super + Shift + W` | Fondos · fondo al azar |
| `Ctrl + Alt + ↑ ↓` | Volumen |
| `Super + Shift + E` | Salir de la sesión |

También funcionan las teclas de volumen, micrófono, reproducción y brillo.

## Equipos compatibles

El instalador detecta el equipo y se adapta solo.

| Equipo | Qué hace |
|---|---|
| Sobremesa | Perfil de máximo rendimiento, `zram`, TCP BBR |
| Portátil | Batería, perfiles de energía, audio interno, panel táctil, escalado |
| NVIDIA e híbridas | Respeta el módulo del kernel y no fuerza la gráfica dedicada |
| Microsoft Surface | Sensores, audio, escalado y aviso para `linux-surface` |
| Memoria o disco USB | Menos escrituras y drivers para moverlo entre equipos |
| Máquinas virtuales | Agentes de invitado y dibujo por software |
| PS4, PS4 Pro y PS5 | Experimental, sin probar en consola: no toca el arranque |

El menú con logos es solo para GRUB; con Limine o systemd-boot se instala todo lo demás.

## Privacidad y seguridad

- El chat está apagado de fábrica. Encendido, se envían tu apodo, tu foto y lo que escribas, con una clave al azar; nada sobre tu equipo.
- El canal general lo puede leer cualquiera. **No escribas datos personales.**
- Los directos van cifrados con [`age`](https://age-encryption.org): el servidor no puede leerlos. Si pierdes tu clave, esos mensajes se pierden.
- Los archivos nunca se abren solos; se guardan en `Descargas/MacDots` sin permiso de ejecución y se avisa si son programas.
- El servidor oficial (`chat.macorredor.dev`) corre aislado: sin salida a la red local, con disco de solo lectura y sin privilegios.
- Para apagarlo todo: Ajustes → Chat.

## Tu propio servidor de chat

Con Docker: [`server/README.md`](../server/README.md). Cada equipo puede apuntar a otro servidor escribiendo su dirección en `~/.config/macdots/comunidad.url`.

Moderación, en el equipo del servidor:

```sh
docker exec macdots-comunidad python3 moderar.py listar
docker exec macdots-comunidad python3 moderar.py borrar 12
docker exec macdots-comunidad python3 moderar.py vetar 12
docker exec macdots-comunidad python3 moderar.py estado
```

**Cuidado con `vetar`:** bloquea la cuenta y también la dirección IP desde la que se registró, así que deja fuera a
cualquiera que comparta esa conexión (tu propia casa incluida, si la cuenta era tuya). Para un mensaje suelto usa `borrar`.

## Cómo está hecho

| Parte | Con qué |
|---|---|
| Barra y ventanas | TypeScript, AGS v3, GTK4 |
| Datos del sistema, instalador y orden `mac` | Rust |
| Servidor del chat | Python (aiohttp, SQLite) |
| Gestor de ventanas | Hyprland, configurado en Lua |

Más de 36 000 líneas propias. Pruebas: 58 de Rust, 18 del servidor y las del actualizador, que se repiten en GitHub con cada cambio.

```sh
cargo test --workspace
cargo clippy --workspace -- -D warnings
sh tests/actualizador.sh
python3 -m unittest discover -s server
```

Más detalle: [arquitectura](ARQUITECTURA.md), [estructura del proyecto](ESTRUCTURA.md), [instalador](INSTALADOR.md) y [auditoría](historial/AUDITORIA-2026-12-12.md).

## Capturas de las primeras versiones

| | |
|:---:|:---:|
| ![Terminal](assets/shot-terminal.jpg) | ![Fondo animado](assets/shot-waves-kitty.jpg) |

---

MacDots es de [macorredor270](https://github.com/macorredor270). Si te gusta, [dale una estrella](https://github.com/macorredor270/MacDots).
