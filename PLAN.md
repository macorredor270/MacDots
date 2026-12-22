# MacDots 2.0: plan definitivo

Se desarrolla en `~/MacDots-2.0` y al final sustituye a MacDots en su mismo repositorio.
Hasta entonces `~/MacDots` no se toca.

## Por qué

MacDots empezó como prueba y se nota: restos de otro proyecto (`typetest`, unas 130 veces),
archivos de hasta 3.300 líneas, lógica repartida entre TypeScript, Python, shell y Rust, y un
aspecto genérico. La versión 2.0 conserva **todas las funciones**, con una sola base ordenada:

- **Quickshell (QML):** solo pinta.
- **Rust:** toda la lógica, incluido el servidor del chat.
- **Interfaz nueva**, no copiada: superficies sólidas, tipografía grande y clara, un color de
  acento sacado del fondo y animaciones cortas.

## Decisiones

| Tema | Decisión | Motivo |
|---|---|---|
| QML y Rust | `macd`, un demonio que habla JSON por líneas en stdin/stdout | Sin C++ ni `cxx-qt`. Se prueba solo y, si cae, se relanza sin cerrar la barra |
| Lo que Quickshell ya trae | Hyprland, PipeWire, MPRIS, bandeja, notificaciones, red, Bluetooth, batería y Polkit, directos desde QML | No duplicar en Rust. Sustituye a mako y al agente Polkit de KDE |
| Bloqueo | **Proceso aparte** que nace al bloquear y termina al desbloquear; `hyprlock` de respaldo | Si la barra se cierra, el bloqueo sigue. Evita además el fallo de 0.3.2 al bloquear por segunda vez ([informe](https://github.com/olafkfreund/nixarchy/pull/1259)) |
| Traducciones | `I18n.tr("bar.volume.muted")`, un JSON por idioma, los 12 idiomas | `qsTr()` no carga catálogos en Quickshell ([PR abierta](https://github.com/quickshell-mirror/quickshell/pull/1081)) |
| Dibujo | Por CPU de serie; GPU opcional o en pantallas exigentes | Barra mínima medida: 62 MB frente a 115 MB |
| Periodicidad | Eventos siempre que existan; paquetes y versión nueva cada 30 min | Hoy se consulta cada 30 s |
| Qt | El diagnóstico avisa si Quickshell se compiló con otra versión de Qt | Ya ocurre en este equipo (6.12.0 y 6.12.1) |

## Estructura

Árbol completo, reglas y lenguajes: [docs/STRUCTURE.md](docs/STRUCTURE.md).

**Lo que no puede ser Rust ni QML**, porque lo exige otro programa: configuración de Hyprland
(Lua), traductor de la terminal (zsh), el complemento de Kitty (Python), los temas de GRUB y
Plymouth, los ganchos de Claude Code y la web. `install.sh` y `update.sh` siguen como
lanzadores mínimos: los equipos ya instalados los llaman por ese nombre.

## Funciones: de dónde salen y adónde van

| Función | Hoy | 2.0 | Fase |
|---|---|---|---|
| Barra: escritorios, reloj, métricas, multimedia, bandeja | `Bar.tsx`, `Tray.tsx`, `shell-core` | `modules/bar` + `macd` | 1 |
| Desplegables: reloj y calendario, sistema, E/S, multimedia, escritorios, menú | `Popovers.tsx` | `modules/popovers` | 2 |
| Notificaciones, no molestar, OSD | `Notifications.tsx`, `Osd.tsx` | `modules/notifications`, `modules/osd` | 2 |
| Contraseñas de administrador | `pedir_clave*.sh` | Agente Polkit y `mac askpass` para sudo | 2 |
| Ajustes: 12 páginas | `Settings.tsx`, `settings.ts` | `modules/settings`, un archivo por página | 3 |
| Fondos, colores, desenfoque | `Fondos.tsx`, 4 scripts de Python, `mac fondo` | `modules/wallpapers` + `macd` | 3 |
| Luz nocturna, inactividad, zona horaria, batería | `desktop.ts`, `timezone.ts` | `macd` | 3 |
| Bloqueo, notas, música, apagado; SDDM | `LockScreen.tsx`, `check_pass.py` | `lock.qml` con PAM; SDDM comparte tema | 4 |
| Administrador de tareas, bienvenida, asistente | `TaskManager.tsx`, `Welcome.tsx`, `Setup.tsx` | `modules/*` | 4 |
| Chat: canal, directos cifrados, archivos, avatares | `community.ts`, `apps/community` | `modules/chat`; red y cifrado `age` en `macd` | 5 |
| Actualizador, informes de fallos, compatibilidad | `UpdaterModal.tsx`, `actualizar.sh`, `fallos.rs` | `modules/updater` + `macd` | 6 |
| Instalador, restaurar, seguridad, energía, KDE, GRUB | `crates/instalador`, `restaurar.rs` | `crates/install`: se reaprovecha y se ordena | 6 |
| Órdenes `mac`: capturas, grabar, color, anotar, volumen, limpiar, Claude | `crates/mac` | `crates/mac`: se reaprovecha | 6 |
| Servidor, moderación, avisador | `server/*.py` | `crates/server` | 7 |

Antes de cada fase se lee el código original de esa fila y se apunta en `docs/PARITY.md` cada
comportamiento, atajo y ajuste. Una fila se cierra solo cuando todo está comprobado.

## Reglas de calidad

- CI desde el primer commit: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `qmllint`, `qmlformat` y prueba de traducciones (claves que faltan, sobran o con huecos distintos).
- La shell arranca sin ningún aviso de QML.
- Un archivo, una función. Colores y tamaños solo en `theme/`.
- Sin errores silenciados ni `sh -c` con datos variables; secretos por stdin, nunca como argumento.
- Cada dependencia se comprueba (versión y mantenimiento) antes de añadirla.
- Código, comentarios y commits en inglés. Nada llamado `typetest`.

## Fases

Tiempos de trabajo mío, estimados; no incluyen tus pruebas ni esperas.

| Fase | Resultado | Tiempo |
|---|---|---|
| 0 | Esqueleto, protocolo, traductor, tema, CI y 2 maquetas de la barra para elegir | 30-40 min |
| 1 | Barra completa y medida frente a AGS. **Decides si seguimos** | 45-60 min |
| 2 | Desplegables, notificaciones, OSD y contraseñas | 60-75 min |
| 3 | Ajustes, fondos y servicios del escritorio | 75-100 min |
| 4 | Bloqueo, SDDM, tareas, bienvenida y asistente | 60-75 min |
| 5 | Chat | 45-60 min |
| 6 | Instalador, actualizador, órdenes `mac` y migración | 60-90 min |
| 7 | Servidor en Rust | 45-60 min |
| | **Total** | **7-9,5 h** |

Después, al menos una o dos semanas de uso diario tuyo antes de publicarlo.

## Migración y vuelta atrás

- **Nada llega a `main` de MacDots antes de tiempo:** la barra de cada usuario mira esa rama cada 30 s.
- Antes de publicar, etiqueta con la última 1.x.
- El instalador copia, no mueve, `~/.config/typetest` y la identidad del chat a su sitio nuevo:
  perder esa clave es perder la cuenta. Quien vuelva a 1.x lo encuentra todo.
- Se mantienen `instalar.sh` y `actualizar.sh` (llaman a `install.sh` y `update.sh`) y `estado.json`.
- El servidor en Rust usa la misma API y la misma base de datos. Se prueba con una copia y con las
  mismas pruebas contra los dos servidores; el de Python queda listo para volver. Corrige las
  subidas lentas que hoy pueden ocupar los 2 huecos.

## Cómo se comprueba

1. CI en verde y `docs/PARITY.md` sin filas abiertas de esa fase.
2. Quickshell en una sesión de Hyprland anidada, con capturas, sin tocar tu escritorio.
3. Memoria (PSS) y CPU en reposo, con el mismo método que AGS (129 MB y 0,37 %).
4. Bloqueo: dos veces seguidas, contraseña mala, varios monitores, cierre forzado con la pantalla
   bloqueada y suspensión.
5. Instalador: máquina virtual limpia y actualización desde 1.2.0, incluida la vuelta atrás.
6. A mano, por ti: monitor en caliente, Wi-Fi, Bluetooth, portátil y mandos multimedia.

## Riesgos

- **Quickshell es 0.3.x** y puede romper cosas entre versiones: se fija una versión mínima y se prueba cada salto.
- **La memoria final no se sabe** hasta la fase 1, y habrá que vigilarla según crezca.
- **Paridad total es mucho trabajo:** lo más delicado es bloqueo, instalador y migración.
