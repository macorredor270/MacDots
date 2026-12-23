# Paridad con la 1.x

Una fila se cierra cuando la función está hecha y comprobada.

## Barra (fase 1)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Una barra por monitor, reserva su espacio | Hecho | Un monitor; falta con varios y en caliente |
| Escritorios 1-5 fijos y 6-10 si se usan | Hecho | Sí |
| Clic en un escritorio, rueda para cambiar | Hecho | La orden, sí; falta con el ratón |
| Escritorio activo | Cambia: cada barra marca el de su monitor (1.x: el global) | Un monitor |
| Ventanas y aplicaciones de cada escritorio al pasar el ratón | Hecho | A mano |
| Multimedia: título, clic central, rueda | Hecho | A mano |
| Multimedia: icono de la aplicación | Hecho | Sí |
| Multimedia: icono de la web (YouTube, etc.) | Hecho, en el desplegable y si no hay carátula | A mano |
| Hora (12 o 24 h) y fecha | Hecho | 24 h |
| CPU, temperatura y memoria, con avisos de color | Hecho | Sí |
| Batería | Hecho, con UPower | Falta un portátil |
| Volumen: misma curva, rueda y silencio | Hecho | La curva, sí; rueda y clic, a mano |
| Velocidad de descarga | Hecho | Sí |
| Icono de Wi-Fi atenuado si está apagado | Hecho | A mano |
| Bandeja: abrir, menú, clic central | Hecho, con menú propio | A mano; los clics del menú nuevo, sin probar |
| Mostrar u ocultar cada dato según los ajustes | Hecho, lee el `settings.json` de 1.x | Lectura, sí |
| Logo: clic abre el menú, clic derecho Rofi | Hecho | El menú, sí; los clics, a mano |
| Escritorios: clic derecho abre su mapa | Hecho | El mapa, sí; el clic, a mano |
| Desplegables al pasar por reloj, sistema, sonido y música | Hecho | Sí |
| Botón de avisos | Hecho | Sí |
| Mensajes y actualizaciones en ese botón | Hecho | Las actualizaciones, sí; los mensajes, en el chat |
| Botón de Ajustes | Hecho | Se dibuja; el clic, a mano |

## Desplegables, avisos, OSD y contraseñas (fase 2)

"A mano" quiere decir que falta probarlo con el ratón o con el aparato real.

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Abrir al pasar, cambiar de uno a otro, cerrar al salir o con Esc | Hecho | Sí |
| Calendario con mes anterior, siguiente y hoy; flechas del teclado | Hecho | El mes actual, sí; navegar, a mano |
| Círculo de hoy con el color del fondo | Hecho | A mano |
| Sistema: CPU, temperatura, memoria y disco con avisos de color | Hecho | Sí |
| Volumen y silencio en el desplegable | Hecho | El deslizador, con pruebas; cambiar el sonido, a mano |
| Wi-Fi: encender, lista, conectar y desconectar | Hecho | La lista, sí; el resto, a mano |
| Wi-Fi: formulario de contraseña | Hecho | Se dibuja y se cancela; conectar, a mano |
| Wi-Fi: redes ocultas | Hecho, en Ajustes; la clave va por stdin, no como argumento | Con un `nmcli` falso, sí; una red real, a mano |
| Bluetooth: encender, buscar, emparejar, conectar | Hecho | Falta: no había adaptador |
| Música: portada, barra, controles, repetir, volumen | Hecho | Se dibuja; los botones, a mano |
| Música: volumen de navegadores sin MPRIS | Hecho, con PipeWire | A mano |
| Mapa de escritorios 5×2 | Hecho | Se dibuja; el clic, a mano |
| Menú: aplicaciones y bloquear | Hecho, con el bloqueo propio | A mano |
| Menú: ajustes y fondos | Hecho | A mano |
| Menú: tareas y ayuda | Hecho | Las ventanas, sí |
| Avisos: 4 a la vez, 6 s, los críticos se quedan | Hecho | Sí |
| Avisos: centro, botones, cerrar y borrar todo | Hecho | Se dibuja; los botones, a mano |
| No molestar | Hecho, lee el ajuste de 1.x | A mano |
| OSD de volumen y micrófono | Hecho | A mano |
| OSD de brillo | Hecho: `quickshell ipc call brightness refresh` | Con datos falsos; falta un portátil |
| Contraseña de sudo (`mac askpass`) | Hecho | Aceptar y cancelar, sí |
| Contraseña de aplicaciones (Polkit) | Hecho | Falta: 1.x ocupa ese puesto mientras está abierta |

## Ajustes, fondos y colores (fase 3)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Ventana de Ajustes, con teclado y Esc | Hecho | Sí |
| Idioma: 12, al instante | Hecho | Sí |
| Separación, radio, borde, desenfoque, animaciones, modo juego | Hecho | La separación y restaurar, sí; el resto, a mano |
| Datos visibles, 24 h, opacidad, movimiento reducido, OSD | Hecho | Se dibujan; a mano |
| Distribución de teclado con buscador, ratón y panel táctil | Hecho | Se dibujan; a mano |
| Mezclador por aplicación, salida y entrada | Hecho | La lista, sí; cambiar, a mano |
| Red y Bluetooth en Ajustes | Hecho | La lista de Wi-Fi, sí |
| Redes guardadas: olvidar (con confirmación) y conectar sola; datos de la conexión actual | Hecho | Olvidar, con un `nmcli` falso, sí; una red real, a mano |
| Suspender, cerrar sesión, reiniciar y apagar, con confirmación | Hecho | Se dibujan; a mano |
| Apagar la pantalla y bloquear por inactividad | Hecho | A mano: reinicia hypridle |
| Pantallas: resolución, Hz y escala, con vuelta atrás a los 15 s | Hecho; además se guarda, y la escala también vuelve atrás | La escala, sí; la resolución, falta en un monitor real |
| Pantallas: escribir una resolución exacta | Hecho | Aplicar y volver, en una pantalla virtual, sí; un monitor real, a mano |
| Pantallas: posición | Como en 1.x, siempre automática | Falta con varios monitores |
| Luz nocturna | Hecho | Encender, apagar y cerrar la barra, sí; el color, a mano |
| Zona horaria: al encender, al cambiar de red y a mano | Hecho; pregunta a ipapi.co o ipinfo.io, como 1.x | Con órdenes falsas, sí; la contraseña, a mano |
| Modo de energía | Hecho | Lee el actual; cambiarlo, a mano |
| En silencioso, bajar el brillo al 50 % | Hecho | Falta un portátil |
| Instalar el servicio de energía si falta | Hecho | A mano: aquí ya está instalado |
| Aviso de batería baja al 20, 10 y 5 % | Hecho | El cálculo, con pruebas; falta un portátil |
| MAC EQ, ahora con bandas en vivo | Hecho | El sonido, en un PipeWire aparte, sí; los altavoces reales, a mano |
| Seguridad: cada capa pide la contraseña | Hecho | Con un instalador falso: aceptar y cancelar, sí |
| Diagnóstico | Hecho | Sí |
| Pantalla de bloqueo y chat en Ajustes | Hecho | Sí |
| Fondos: buscar, carpetas, miniaturas, aplicar | Hecho | Buscar y aplicar, sí; añadir y quitar carpetas, a mano |
| Fondo por pantalla, modo de ajuste, subcarpetas, aleatorio | Hecho; comparte estado con 1.x y añade `por-pantalla.json` | Sí, con una segunda pantalla virtual; varios monitores reales, a mano |
| Poner el fondo al iniciar sesión y al conectar una pantalla | Hecho, al arrancar la interfaz | Sí |
| Colores a partir del fondo: interfaz, borde y kitty | Hecho | 5 de 6 fondos iguales a 1.x; el otro, a 1/255 |
| Terminal: colores, opacidad, letra y resumen al abrir con la M teñida (fija, sin animación) | Hecho | Ajustes > Terminal. Ventanas nuevas al instante con `kitty --single-instance` |
| Colores en rofi y GTK | Hecho; un `gtk.css` propio no se toca. Las ventanas GTK abiertas cambian al reabrirse | Sí, con Nautilus, zenity y una ventana GTK 3 |
| Rofi: apps de MacDots arriba del menú | Hecho; el buscador ya no lleva textos que traducir | A mano |
| Menú de arranque: tema en GRUB, Limine, rEFInd y Syslinux; logo en las imágenes unificadas (systemd-boot no admite temas) | Limine, rEFInd, Syslinux y UKI nuevos en 2.0 | Los menús, arrancados en QEMU; falta ejecutar el instalador en un equipo con Limine o rEFInd |

## Bloqueo, tareas, bienvenida y asistente (fase 4)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Bloqueo: contraseña, notas, música y apagado | Hecho, en otro proceso; si se cae, `mac` abre hyprlock | Con un PAM de prueba, sí; tu contraseña, varios monitores y suspender, a mano |
| Bloqueo: reproductor que se despliega al pulsar el título | Nuevo en 2.0 | Vista previa |
| Inicio de sesión (SDDM) con el mismo aspecto | Hecho | A mano |
| Foto de perfil: elegir, recortar y guardar | Hecho | Elegir, volver y guardar, sí; arrastrar el recorte, a mano |
| Administrador de tareas: lista, filtro y señales | Hecho, agrupado por aplicación | Las vistas, con capturas; los botones, a mano |
| Administrador: rendimiento en vivo (CPU, memoria, disco, red, GPU) | Nuevo en 2.0 | Con NVIDIA; AMD sin probar |
| Administrador: aplicaciones de arranque; `mac shell start` ejecuta `~/.config/autostart` una vez por sesión | Nuevo en 2.0 | Activar y desactivar, con un HOME temporal; falta un inicio de sesión real |
| Bienvenida, atajos y novedades | Hecho | Sí |
| Asistente del primer inicio, 8 pasos | Hecho | Se dibujan todos |

## Chat (fase 5)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Canal, directos cifrados, editar y «escribiendo» | Hecho; los mensajes seguidos llegan en orden | Sí, con dos cuentas y un servidor local |
| Archivos, fotos y pegar | Hecho | Enviar y descargar, sí; arrastrar, a mano |
| Bloquear, denunciar y silenciar | Hecho | Bloquear, sí; el resto, a mano |
| Avisos y caída del servidor | Hecho | Sí |
| Identicono de quien no tiene foto | Cambia: su inicial | Sí |
| Markdown | Nuevo; sin colores de sintaxis, fórmulas ni imágenes remotas | Sí |
| Claves y lecturas cifradas en el equipo, con contraseña | Nuevo; apagado hasta poner una | Sí |

Con el servidor de 1.x, el canal junta las líneas de un mensaje en una: el Markdown de varias
líneas necesita allí el servidor nuevo. En los directos funciona con los dos.

## Actualizador, instalador y `mac` (fase 6)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Buscar versión y paquetes, actualizar y reiniciar la interfaz | Hecho | Con un proyecto falso, sí. Sin versión nueva solo actualiza los paquetes (`pacman -Syu`) |
| Informes de fallos y máquinas | Hecho | Encender, apagar y consultar, sí |
| Instalador, migración desde 1.x y vuelta atrás | Hecho | En máquinas virtuales: instalación limpia, actualización real desde 1.x y `mac restaurar original --sistema` |
| Órdenes `mac` | Hecho | Las pruebas del código; capturas y grabación, a mano |

## Servidor (fase 7)

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Mismas rutas, base de datos e informes | Hecho | La misma prueba, contra los dos servidores |
| Moderación y avisador | Hecho | Con un GitHub falso, sí |
| Imagen de Docker | Hecho | Falta: nunca se ha construido |
