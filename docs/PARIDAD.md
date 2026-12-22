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
| Botón de Ajustes | Fase 3 | |

## Desplegables, avisos, OSD y contraseñas (fase 2)

"A mano" quiere decir que falta probarlo con el ratón o con el aparato real.

| Función en 1.x | 2.0 | Comprobada |
|---|---|---|
| Abrir al pasar, cambiar de uno a otro, cerrar al salir o con Esc | Hecho | Sí |
| Calendario con mes anterior, siguiente y hoy; flechas del teclado | Hecho | El mes actual, sí; navegar, a mano |
| Círculo de hoy con el color del fondo | Azul fijo hasta la fase 3 | |
| Sistema: CPU, temperatura, memoria y disco con avisos de color | Hecho | Sí |
| Volumen y silencio en el desplegable | Hecho | El deslizador, con pruebas; cambiar el sonido, a mano |
| Wi-Fi: encender, lista, conectar y desconectar | Hecho | La lista, sí; el resto, a mano |
| Wi-Fi: formulario de contraseña | Hecho | Se dibuja y se cancela; conectar, a mano |
| Wi-Fi: redes ocultas | Pendiente: 1.x pasaba la clave como argumento | |
| Bluetooth: encender, buscar, emparejar, conectar | Hecho | Falta: no había adaptador |
| Música: portada, barra, controles, repetir, volumen | Hecho | Se dibuja; los botones, a mano |
| Música: volumen de navegadores sin MPRIS | Pendiente | |
| Mapa de escritorios 5×2 | Hecho | Se dibuja; el clic, a mano |
| Menú: aplicaciones y bloquear | Hecho; bloquea con hyprlock hasta la fase 4 | A mano |
| Menú: tareas, ajustes, fondos, ayuda, acerca de, apagar | Con sus ventanas, fases 3 y 4 | |
| Avisos: 4 a la vez, 6 s, los críticos se quedan | Hecho | Sí |
| Avisos: centro, botones, cerrar y borrar todo | Hecho | Se dibuja; los botones, a mano |
| No molestar | Hecho, lee el ajuste de 1.x | A mano |
| OSD de volumen y micrófono | Hecho | A mano |
| OSD de brillo | Hecho: `quickshell ipc call brightness refresh` | Con datos falsos; falta un portátil |
| Contraseña de sudo (`mac askpass`) | Hecho | Aceptar y cancelar, sí |
| Contraseña de aplicaciones (Polkit) | Hecho | Falta: 1.x ocupa ese puesto mientras está abierta |
