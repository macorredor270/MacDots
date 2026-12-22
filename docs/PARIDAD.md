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
| Multimedia: icono de la web (YouTube, etc.) | Pendiente | |
| Hora (12 o 24 h) y fecha | Hecho | 24 h |
| CPU, temperatura y memoria, con avisos de color | Hecho | Sí |
| Batería | Hecho, con UPower | Falta un portátil |
| Volumen: misma curva, rueda y silencio | Hecho | La curva, sí; rueda y clic, a mano |
| Velocidad de descarga | Hecho | Sí |
| Icono de Wi-Fi atenuado si está apagado | Hecho | A mano |
| Bandeja: abrir, menú, clic central | Hecho | A mano |
| Mostrar u ocultar cada dato según los ajustes | Hecho, lee el `settings.json` de 1.x | Lectura, sí |
| Logo: clic abre el menú, clic derecho Rofi | Hecho | El menú, sí; los clics, a mano |
| Escritorios: clic derecho abre su mapa | Hecho | El mapa, sí; el clic, a mano |
| Desplegables al pasar por reloj, sistema, sonido y música | Hecho | Sí |
| Botón de avisos | Hecho | Sí |
| Mensajes y actualizaciones en ese botón | Fases 5 y 6 | |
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
| Música: volumen de navegadores sin MPRIS | Pendiente | |
| Mapa de escritorios 5×2 | Hecho | Se dibuja; el clic, a mano |
| Menú: aplicaciones y bloquear | Hecho; bloquea con hyprlock hasta la fase 4 | A mano |
| Menú: ajustes y fondos | Hecho | A mano |
| Menú: tareas y ayuda | Con sus ventanas, fase 4 | |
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
| Pantallas: escribir una resolución exacta | Pendiente | |
| Pantallas: posición | Como en 1.x, siempre automática | Falta con varios monitores |
| Luz nocturna | Hecho | Encender, apagar y cerrar la barra, sí; el color, a mano |
| Zona horaria: al encender, al cambiar de red y a mano | Hecho; pregunta a ipapi.co o ipinfo.io, como 1.x | Con órdenes falsas, sí; la contraseña, a mano |
| Modo de energía | Hecho | Lee el actual; cambiarlo, a mano |
| En silencioso, bajar el brillo al 50 % | Pendiente | |
| Instalar el servicio de energía si falta | Fase 6 | |
| Aviso de batería baja al 20, 10 y 5 % | Hecho | El cálculo, con pruebas; falta un portátil |
| MAC EQ, seguridad y diagnóstico | Pendiente | |
| Pantalla de bloqueo y chat en Ajustes | Fases 4 y 5 | |
| Fondos: buscar, carpetas, miniaturas, aplicar | Hecho | Buscar y aplicar, sí; añadir y quitar carpetas, a mano |
| Fondo por pantalla, modo de ajuste, subcarpetas, aleatorio | Hecho; comparte estado con 1.x y añade `por-pantalla.json` | Sí, con una segunda pantalla virtual; varios monitores reales, a mano |
| Poner el fondo al iniciar sesión y al conectar una pantalla | Hecho, al arrancar la interfaz | Sí |
| Colores a partir del fondo: interfaz, borde y kitty | Hecho | 5 de 6 fondos iguales a 1.x; el otro, a 1/255 |
| Colores en rofi y GTK | Hecho; un `gtk.css` propio no se toca. Las ventanas GTK abiertas cambian al reabrirse | Sí, con Nautilus, zenity y una ventana GTK 3 |
| Rofi: apps de MacDots arriba del menú | Pendiente; el buscador ya no lleva textos que traducir | |
