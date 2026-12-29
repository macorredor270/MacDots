# Paridad con la 1.x

Una fila se cierra cuando la función está hecha y comprobada.

## Barra (fase 1)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Una barra por monitor, reserva su espacio | Hecho | Con dos pantallas virtuales, poner y quitar en caliente, sí; varios monitores reales, no se puede aquí |
| Escritorios 1-5 fijos y 6-10 si se usan | Hecho | Sí |
| Clic en un escritorio, rueda para cambiar | Hecho | Sí, en un escritorio aparte |
| Escritorio activo | Cambia: cada barra marca el de su monitor (1.x: el global) | Un monitor |
| Ventanas y aplicaciones de cada escritorio al pasar el ratón | Hecho | Sí, en un escritorio aparte |
| Multimedia: título, clic central, rueda | Hecho | Sí, en un escritorio aparte |
| Multimedia: icono de la aplicación | Hecho | Sí |
| Multimedia: icono de la web (YouTube, etc.) | Hecho, en el desplegable y si no hay carátula | Sí, en un escritorio aparte; un navegador real, a mano |
| Hora (12 o 24 h) y fecha | Hecho | 24 h |
| CPU, temperatura y memoria, con avisos de color | Hecho; apagadas de serie, se encienden en Ajustes. El desplegable también se abre desde Inicio | Sí |
| Batería | Hecho, con UPower | Con un UPower falso, sí; falta un portátil |
| Volumen: misma curva, rueda y silencio | Hecho | Sí, en un escritorio aparte |
| Velocidad de descarga | Hecho; en el desplegable de la red. En la barra solo está el icono | Sí |
| Icono de la red: Wi-Fi con su señal, cable, o atenuado sin conexión | Hecho | El cable, sí; la señal, con un NetworkManager falso |
| Bandeja: abrir, menú, clic central | Hecho, con menú propio | Sí, en un escritorio aparte, con submenús y clic central |
| Mostrar u ocultar cada dato según los ajustes | Hecho, lee el `settings.json` de 1.x | Lectura, sí |
| Logo: clic abre Inicio, clic derecho Rofi | Hecho | Sí, en un escritorio aparte |
| Menú del logo, buscador, ventanas y portapapeles | Cambia: todo en Inicio, un panel sobre las ventanas. Super + Espacio, Super + D o el logo; Super + Tab, las ventanas; Super + Shift + V, lo copiado | Sí, en un escritorio aparte, con dos pantallas; apagar, con un `systemctl` falso |
| Escritorios: clic derecho abre su mapa | Hecho | Sí, en un escritorio aparte |
| Super a solas: los escritorios en un cubo, con teclado, clic, rueda y arrastre | Nuevo en 2.0. Con las ventanas quietas no dibuja; los lados son una foto fija | Sí, en un escritorio aparte |
| Desplegables de reloj, sistema, sonido y música | Hecho, con un clic; al pasar el ratón se abrían y cerraban sin querer | Sí |
| Junto al reloj: grabando, micrófono en uso y luz nocturna, solo mientras pasa | Nuevo en 2.0 | Sí, en un escritorio aparte, con un micrófono virtual |
| Botón de avisos | Hecho; un punto dice que hay alguno | Sí |
| Mensajes y actualizaciones en ese botón | Hecho | Las actualizaciones, sí; los mensajes, en el chat |
| Botón de Ajustes | Hecho | Sí, en un escritorio aparte |

## Desplegables, avisos, OSD y contraseñas (fase 2)

"A mano" quiere decir que falta probarlo con el ratón o con el aparato real. "Un escritorio aparte" es un
Hyprland dentro de otro, con el ratón y el teclado movidos por un programa y sin tocar los datos del usuario.

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Abrir con un clic, cambiar de uno a otro, cerrar pulsando fuera o con Esc | Hecho | Sí, con dos pantallas en un escritorio aparte |
| Calendario con mes anterior, siguiente y hoy; flechas del teclado | Hecho | Sí, en un escritorio aparte, también con el teclado |
| Círculo de hoy con el color del fondo | Hecho | Sí, en un escritorio aparte |
| Sistema: CPU, temperatura, memoria y disco con avisos de color | Hecho | Sí |
| Volumen y silencio en el desplegable | Hecho | Sí, en un escritorio aparte |
| Wi-Fi: encender, lista, conectar y desconectar | Hecho | Con un NetworkManager falso, sí; desconectar, sin probar; la lista, en el equipo real |
| Wi-Fi: formulario de contraseña | Hecho | Aceptada y rechazada, con uno falso; una red real, a mano |
| Wi-Fi: redes ocultas | Hecho, en Ajustes; la clave va por stdin, no como argumento | Con un `nmcli` falso, sí; una red real, a mano |
| Bluetooth: encender, buscar, emparejar, conectar | Hecho | Con un BlueZ falso, sí; falta un aparato real |
| Música: portada, barra, controles, repetir, volumen | Hecho | Sí, en un escritorio aparte |
| Música: volumen de navegadores sin MPRIS | Hecho, con PipeWire | Con un tono en un PipeWire aparte, sí |
| Mapa de escritorios 5×2 | Hecho | Sí, en un escritorio aparte, también con el teclado |
| Menú: aplicaciones y bloquear | Hecho, con el bloqueo propio | Aplicaciones, sí; bloquear, a mano |
| Menú: ajustes y fondos | Hecho | Sí, en un escritorio aparte |
| Menú: tareas y ayuda | Hecho | Las ventanas, sí |
| Avisos: 4 a la vez, 6 s, los críticos se quedan | Hecho | Sí |
| Avisos: centro, botones, cerrar y borrar todo | Hecho | Sí, en un escritorio aparte |
| No molestar | Hecho, lee el ajuste de 1.x | Sí, en un escritorio aparte |
| OSD de volumen y micrófono | Hecho | Sí, en un escritorio aparte |
| OSD de brillo | Hecho: `quickshell ipc call brightness refresh` | Con datos falsos; falta un portátil |
| Contraseña de sudo (`mac askpass`) | Hecho | Aceptar y cancelar, sí |
| Contraseña de aplicaciones (Polkit) | Hecho | El diálogo, con `askpass` y una clave inventada; Polkit, sin probar: el escritorio aparte no lo tiene |

## Ajustes, fondos y colores (fase 3)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Ventana de Ajustes, con teclado | Hecho; es una aplicación con su proceso, su icono y su entrada de menú. Se cierra con `Ctrl+W`, no con Esc ni al pulsar fuera | Sí: mover, maximizar, cerrar de tres maneras y dos procesos guardando a la vez |
| Idioma: 12, al instante | Hecho | Sí |
| Separación, radio, borde, desenfoque, animaciones, modo juego | Hecho | Sí, en un escritorio aparte |
| Datos visibles, 24 h, movimiento reducido, OSD | Hecho; sin opacidad, porque las superficies son lisas | Sí, en un escritorio aparte |
| Distribución de teclado con buscador, ratón y panel táctil | Hecho | Sí, en un escritorio aparte |
| Mezclador por aplicación, salida y entrada | Hecho | Sí, en un escritorio aparte |
| Red y Bluetooth en Ajustes | Hecho | Con servicios falsos, sí; dispositivos Bluetooth reales, a mano |
| Redes guardadas: olvidar (con confirmación) y conectar sola; datos de la conexión actual | Hecho | Olvidar, con un `nmcli` falso, sí; una red real, a mano |
| Suspender, cerrar sesión, reiniciar y apagar, con confirmación | Hecho | Con órdenes falsas, sí; las de verdad, a mano |
| Apagar la pantalla y bloquear por inactividad | Hecho | El archivo y el reinicio de hypridle, sí; esperar los minutos, a mano |
| Pantallas: resolución, Hz y escala, con vuelta atrás a los 15 s | Hecho; además se guarda, y la escala también vuelve atrás | La escala, sí; la resolución, falta en un monitor real |
| Pantallas: escribir una resolución exacta | Hecho | Aplicar y volver, en una pantalla virtual, sí; un monitor real, a mano |
| Pantallas: posición | Como en 1.x, siempre automática | Falta con varios monitores |
| Luz nocturna | Hecho | Encender y apagar, sí; el color, a mano |
| Zona horaria: al encender, al cambiar de red y a mano | Hecho; pregunta a ipapi.co o ipinfo.io, como 1.x | Con órdenes falsas, sí; la contraseña, a mano |
| Modo de energía | Hecho | Con un servicio falso, sí |
| En silencioso, bajar el brillo al 50 % | Hecho | Falta un portátil |
| Instalar el servicio de energía si falta | Hecho | A mano: aquí ya está instalado |
| Aviso de batería baja al 20, 10 y 5 % | Hecho | Con un UPower falso, sí; falta un portátil |
| MAC EQ, ahora con bandas en vivo | Hecho | El sonido, en un PipeWire aparte, sí; los altavoces reales, a mano |
| Seguridad: cada capa pide la contraseña | Hecho | Con un instalador falso: aceptar y cancelar, sí |
| Diagnóstico | Hecho | Sí |
| Pantalla de bloqueo y chat en Ajustes | Hecho; la contraseña del chat y sus avisos están en el chat | Sí |
| Fondos: buscar, carpetas, miniaturas, aplicar | Hecho; es una aplicación con su proceso | Sí, en un escritorio aparte |
| Fondo por pantalla, modo de ajuste, subcarpetas, aleatorio | Hecho; comparte estado con 1.x y añade `por-pantalla.json` | Sí, con una segunda pantalla virtual; varios monitores reales, a mano |
| Poner el fondo al iniciar sesión y al conectar una pantalla | Hecho, al arrancar la interfaz | Sí |
| Colores a partir del fondo: interfaz, borde y kitty | Hecho | 5 de 6 fondos iguales a 1.x; el otro, a 1/255 |
| Terminal: acento del fondo de pantalla, opacidad, letra y resumen al abrir con la M | Hecho | Ajustes > Terminal. Ventanas nuevas al instante con `kitty --single-instance` |
| Agentes en la terminal: `agents` elige entre Claude, Codex, Grok, OpenCode, Copilot y los del registro ACP, cada uno con su cuenta | Nuevo en 2.0 | `mac agents`; `claude` empieza en Claude. `/` lista los comandos de cada agente; los que solo existen en su terminal la abren y se vuelve al chat |
| Una sola letra: Inter en la interfaz, GTK y lo que pida «sans-serif»; JetBrains Mono en la terminal y el código | Nuevo en 2.0. La del reloj del bloqueo se elige aparte | `fc-match` |
| Colores en rofi (solo el acento) y GTK | Hecho; un `gtk.css` propio no se toca. Las ventanas GTK abiertas cambian al reabrirse | Sí, con Nautilus, zenity y una ventana GTK 3 |
| Rofi: apps de MacDots arriba del menú | Hecho, con el diseño de la shell; queda para órdenes, emojis y para cuando la interfaz no responde; el buscador ya no lleva textos que traducir | Sí, en un escritorio aparte: apps, ventanas, órdenes, portapapeles y emojis |
| Menú de arranque: tema en GRUB, Limine, rEFInd y Syslinux; logo en las imágenes unificadas (systemd-boot no admite temas) | Limine, rEFInd, Syslinux y UKI nuevos en 2.0 | Los menús, arrancados en QEMU; falta ejecutar el instalador en un equipo con Limine o rEFInd |

## Bloqueo, tareas, bienvenida y asistente (fase 4)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Bloqueo: contraseña, notas, música y apagado | Hecho, en otro proceso; hora y fecha arriba, contraseña sin recuadro (una barra y sus puntos) que al escribir se junta todo en el centro; al entrar se funde sobre las ventanas; si se cae, `mac` abre hyprlock | Con un PAM de prueba, sí; tu contraseña, varios monitores y suspender, a mano |
| Bloqueo: reproductor que se despliega al pulsar el título | Nuevo en 2.0 | Vista previa |
| Inicio de sesión (SDDM) igual que la pantalla de bloqueo, con sus animaciones | Hecho; sin batería, música ni notificaciones, que ahí no existen | Comparado con el bloqueo imagen a imagen, con `sddm-greeter-qt6 --test-mode`; entrar de verdad, a mano |
| Demasiadas contraseñas equivocadas: 5 intentos y 2 minutos, y la pantalla dice cuánto falta | Nuevo en 2.0; de fábrica son 3 y 10 minutos, y solo decía «contraseña incorrecta» | Bloqueo, inicio de sesión y ventana de contraseña, en una máquina virtual |
| Instalador en 12 idiomas, que se eligen al empezar | Nuevo en 2.0; en la consola sin gráficos, ruso, chino, japonés y coreano van en inglés | Instalación entera en una máquina virtual |
| Foto de perfil: elegir, recortar y guardar | Hecho | Sí, en un escritorio aparte, con el recorte arrastrado |
| Administrador de tareas: lista, filtro y señales | Hecho, agrupado por aplicación; es una aplicación con su proceso | Sí, con procesos de prueba: pausar, reanudar, forzar y finalizar |
| Administrador: rendimiento en vivo (CPU, memoria, disco, red, GPU) | Nuevo en 2.0 | Con NVIDIA; AMD sin probar |
| Administrador: aplicaciones de arranque; `mac shell start` ejecuta `~/.config/autostart` una vez por sesión | Nuevo en 2.0 | Activar y desactivar, con un HOME temporal; falta un inicio de sesión real |
| Atajos y novedades | Hecho; es la aplicación Ayuda. La portada de bienvenida desaparece | Sí |
| Asistente del primer inicio | Hecho; a pantalla completa: empieza como la pantalla de bloqueo y sigue en 10 pasos | Sí, en un escritorio aparte, solo con teclado y en alemán |
| Visita guiada por la barra y las ventanas | Hecho; al terminar el asistente o desde Ajustes, Acerca de | Sí, en un escritorio aparte |

## Chat (fase 5)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Canal, directos cifrados, editar y «escribiendo» | Hecho; los mensajes seguidos llegan en orden | Sí, con dos cuentas y un servidor local |
| Archivos, fotos y pegar | Hecho | Enviar, descargar y arrastrar, sí; pegar, a mano |
| Bloquear, denunciar y silenciar | Hecho | Sí, con un servidor local |
| Avisos y caída del servidor | Hecho | Sí |
| Identicono de quien no tiene foto | Cambia: su inicial | Sí |
| Markdown | Nuevo; sin colores de sintaxis, fórmulas ni imágenes remotas | Sí |
| Claves y lecturas cifradas en el equipo, con contraseña | Nuevo; apagado hasta poner una | Sí |

Con el servidor de 1.x, el canal junta las líneas de un mensaje en una: el Markdown de varias
líneas necesita allí el servidor nuevo. En los directos funciona con los dos.

## Actualizador, instalador y `mac` (fase 6)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Buscar versión y paquetes, actualizar y reiniciar la interfaz | Hecho; es una aplicación, y cerrarla no corta la actualización | Con un demonio falso, sí. Sin versión nueva solo actualiza los paquetes (`pacman -Syu`) |
| Informes de fallos y máquinas | Hecho | Encender, apagar y consultar, sí |
| Instalador, migración desde 1.x y vuelta atrás | Hecho | En máquinas virtuales: instalación limpia, actualización real desde 1.x y `mac restaurar original --sistema` |
| Órdenes `mac` | Hecho | Captura entera y por zona, sí; la grabación real, a mano |

## Servidor (fase 7)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Mismas rutas, base de datos e informes | Hecho | La misma prueba, contra los dos servidores |
| Moderación y avisador | Hecho | Con un GitHub falso, sí |
| Imagen de Docker | Hecho | Falta: nunca se ha construido |
