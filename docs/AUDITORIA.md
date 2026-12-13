# Auditoría completa de TypeTest

- **Fecha:** 2026-12-12
- **Proyecto:** `/home/m1ke/TypeTest` (AGS/Astal GTK4 + Rust `shell-core` + Python)
- **Versiones en el sistema:** Hyprland 0.57.2 (config Lua `hl.dsp.*`), GTK4 4.24.2, WirePlumber 0.5.21, NetworkManager 1.58.1, BlueZ 5.88, sysinfo 0.32.1, hyprland-rs 0.4.0-beta.3, Rust 1.100.1, Python 3.14.10, Node 26.15.0
- **Alcance:** 21 ficheros propios (`app.tsx`, `src/*`, `rust-backend/src/main.rs`, `scripts/*.py`, CSS, configs). Excluidos `node_modules/`, `@girs/` (41 MB generados) y `rust-backend/target/` (332 MB).
- **Docs/APIs contrastadas:** `hyprctl` de Hyprland 0.57.2 y su sistema Lua de dispatchers, hyprland-rs 0.4.0-beta.3 (docs.rs y código fuente local del crate), documentación AGS v2/Astal (aylur.github.io/ags y /astal), tipos `@girs` generados, código fuente de sysinfo 0.32, logind probado vía `gdbus` en vivo.
- **Estado:** informe de auditoría. Ningún error está corregido todavía; cada apartado incluye la dirección de arreglo sugerida. Las casillas `[ ]` son la lista de trabajo pendiente.

## Resumen por severidad

| Severidad | Nº | Bloqueantes |
|---|---|---|
| 🔴 Críticos | 7 | Workspace roto, Fondos inservible, bloqueo inseguro |
| 🟠 Altos | 16 | Red corrupta, calendario congelado, Bluetooth sin pairing, monotorización frágil |
| 🟡 Medios | 20 | Rutas hardcoded, heurísticas de sensores, fugas de caché, PAM menor |
| ⚪ Bajos/config | 7 | Doble entrypoint, dependencias sin fijar, cero tests |

---

## 🔴 Críticos

### C1. Cambio de workspace incompatible con Hyprland 0.57.2

- **Dónde:** `rust-backend/src/main.rs:171-173` (`Dispatch::call`), disparado desde `src/Bar.tsx:30` (rueda) y `src/Bar.tsx:40` (clic).
- **Evidencia:** el crate hyprland-rs 0.4.0-beta.3 envía la cadena `dispatch workspace N` (`dispatch.rs:576` del crate). En Hyprland 0.57.2 `hyprctl dispatch` traduce a Lua y `hyprctl dispatch workspace 1` responde: `error: ... hl.dispatch(workspace 1): ')' expected near '1'`. La ruta actual usa el nuevo API Lua (`hl.dsp.focus({ workspace = i })` en `hyprland.lua`), la inadecuada es la antigua por socket.
- **Efecto:** clics y rueda en la lista de workspaces no hacen nada; el error se traga con `let _ =` en las tres ramas.
- **Arreglo:** sustituir `Dispatch::call` por la llamada Lua nueva vía socket (`hl.dispatch(hl.dsp.focus({workspace=...}))` o equivalente del server socket2) o por `hyprctl eval`. Propagar/loguear el error en vez de descartarlo.

### C2. Fondos: el contrato TS ↔ Python no existe

- **Dónde:** `src/Fondos.tsx:163-168` espera `msg.dirs`; `:169` ítems con campo `root`; `:191-198` invoca `scan_walls.py --add <ruta>` y parsea la salida como array JSON; `:202-210` invoca `--remove`.
- **Realidad:** `scripts/scan_walls.py:164` (`main()` sin argv) emite meta sin `dirs` (`:167`) e ítems con `category` en vez de `root` (`:187-194`). No hay handler para `--add`/`--remove` en todo el script.
- **Evidencia:** `python3 scripts/scan_walls.py --add /tmp` ignora el argumento y vuelca NDJSON; `JSON.parse(out)` lanza y el `catch {}` de `Fondos.tsx:197,209` silencia todo: la carpeta nunca se añade ni persiste, `wallDirs` queda siempre `[]` ("Carpetas (0)"), la fila de chips nunca aparece y el filtro por raíz nunca puede funcionar.
- **Arreglo:** definir un único contrato: o el script implementa `--add/--remove` devolviendo el array de dirs y emite `dirs` en meta e ítems con `root`, o la UI deja de esperarlos. Recomendado: persistir dirs en un fichero de estado (p. ej. `~/.local/state/typetest/dirs.json`) gestionado por el script.

### C3. El selector muestra solo copias redimensionadas, nunca las originales

- **Dónde:** `scripts/scan_walls.py:26-36` (`get_current_wall` vía `awww query`), `:22-24` (`is_cache_path`), `:82-86` (orden de raíces), `:195-196` (corte tras la primera raíz con resultados).
- **Evidencia:** `awww query` devuelve `image: /home/m1ke/.local/state/fondos/ajustes/1920x1080/<hash>.png` (la copia ajustada que genera el binario `fondo`, no el original). `is_cache_path` no cubre `~/.local/state/fondos`, así que esa carpeta-caché entra como raíz primera; el `break` de `:195-196` impide llegar a `~/Pictures/wallpapers`.
- **Verificación en vivo:** `scan_walls.py` emite 16 líneas: meta + 14 ítems, **todos** bajo `ajustes/1920x1080/`, ninguno de `~/Pictures/wallpapers` (carpeta configurada en `~/.local/state/fondos/carpetas`).
- **Arreglo:** excluir `~/.local/state/fondos` en `is_cache_path`, resolver el original con `os.path.realpath`/registro de `fondo`, eliminar el `break` para escanear todas las raíces, y deduplicar por `real_path`.

### C4. Si TypeTest muere, la máquina nunca se bloquea (idle/sleep)

- **Dónde:** `~/.config/hypr/hypridle.conf:2` (`lock_cmd = ags request -i typetest lock`) y `:3` (`before_sleep_cmd = loginctl lock-session`, que señaliza Lock a logind y espera a que el shell la recoja en `src/LockScreen.tsx:252-288`).
- **Efecto:** con el shell caído o la instancia `typetest` inexistente, el timeout de idle y el suspend no bloquean nunca: la sesión queda abierta indefinidamente. No hay red de seguridad con `hyprlock`.
- **Arreglo:** `lock_cmd = pgrep -f 'ags run.*TypeTest' >/dev/null && ags request -i typetest lock || hyprlock` (o equivalente), y valorar un listener mínimo independiente.

### C5. Fallback de bloqueo con ventana desbloqueada

- **Dónde:** `src/LockScreen.tsx:226-242` (`fallbackToHyprlock`), usado en `:344-347` (sin soporte `ext-session-lock`), `:367-375` (señal `failed`) y `:386-390` (`instance.lock()` devuelve false).
- **Efecto:** se lanza `hyprlock` con `spawn_command_line_async` sin retener ningún bloqueo de sesión mientras tanto; entre el fallo y que hyprlock agarre la pantalla, el escritorio está expuesto. Además, en la ruta `failed` ya puede haber otro lock activo rechazando el nuestro.
- **Arreglo:** lanzar el fallback de forma síncrona/bloqueante antes de soltar el estado (o mantener una superficie de bloqueo mínima mientras arranca), y notificar el error también por log persistente.

### C6. PAM: el fallback se salta `pam_faillock` y nunca se comprueba la cuenta

- **Dónde:** `scripts/check_pass.py:81-90` (intenta servicios `login` y `system-auth` solo con `pam_authenticate`, sin `pam_acct`), `:102-110` (fallback a `/usr/bin/unix_chkpwd`).
- **Efecto:** una cuenta bloqueada por faillock, expirada o restringida por `pam_time`/`pam_securetty` (servicio `login`) puede ser aceptada por el fallback si la contraseña es correcta: la política de bloqueo de la distro queda anulada en la pantalla de bloqueo.
- **Arreglo:** tras `pam_authenticate` llamar a `pam_acct_mgmt` y exigir éxito; eliminar el fallback a `unix_chkpwd` o condicionarlo a que PAM no haya denegado por cuenta/faillock. (La ruta PAM como usuario sin privilegios depende del helper setuid de `pam_unix`; funciona en Arch, pero debe ser la única vía.)

### C7. Captura del escritorio desbloqueado como fondo del lock

- **Dónde:** `scripts/blur_lock_wall.py:101-110` (fallback `grim` → `screen-raw.png`), `:59-84` (`blur_image` devuelve `str(src)` si todo falla), consumido en `src/LockScreen.tsx:87-117`.
- **Efecto:** si no se detecta wallpaper y además falla el desenfoque, el backdrop del bloqueo es la captura **sin desenfocar** del escritorio (fuga de contenido previo al bloqueo). Agravante: `LockScreen.tsx:395` invoca `refreshLockBackdrop()` al arrancar el shell, capturando la pantalla aunque nadie vaya a bloquear.
- **Arreglo:** si el blur falla, devolver vacío/color sólido, nunca la ruta cruda; no ejecutar `grim` salvo petición expresa de bloqueo; borrar `screen-raw.png` en todos los caminos.

---

## 🟠 Altos

### A1. `net_text` se corrompe en cada evento de Hyprland/PipeWire

- **Dónde:** `rust-backend/src/main.rs:96-105,154`.
- **Detalle:** en sysinfo 0.32, `NetworkData::received()` devuelve los bytes **desde el último `refresh()`** (confirmado en `src/common/network.rs:146` del crate). En los emits con `refresh_hw=false` (handlers en `:224-228` y thread `pactl subscribe` en `:213`) no hay refresh: se reutiliza el delta del último tick de 1 s dividido por un `elapsed` que crece hasta el siguiente tick. Resultado: tras cada evento, el valor mostrado cae artificialmente y pisa al correcto.
- **Arreglo:** en emits sin refresh, repetir el último `net_text` calculado (guardarlo en `MetricsState`) o refrescar redes también ahí.

### A2. El Mutex se retiene durante subprocesos e IPC

- **Dónde:** `rust-backend/src/main.rs:77-94,107-110,143-157`.
- **Detalle:** `emit_snapshot` mantiene el lock mientras ejecuta `nvidia-smi` cada 2 ticks (50-200 ms), `wpctl get-volume` en cada emit (1 Hz mínimo) y dos llamadas IPC a Hyprland (`Workspace::get_active`, `Workspaces::get`). Los threads de eventos y audio se bloquean en cadena y entregan ráfagas al liberarse.
- **Arreglo:** hacer el trabajo pesado fuera del lock (subprocesos/IPC primero, coger el lock solo para leer/escribir estado) o cachear volumen/GPU en campos actualizados por threads dedicados.

### A3. `toggle-fondos aleatorio` devuelve `unknown`

- **Dónde:** `app.tsx:31-34` (match exacto de string) vs `~/.config/hypr/hyprland.lua:182` (`SUPER+SHIFT+W → ags request -i typetest toggle-fondos aleatorio`).
- **Evidencia:** `ags request -i typetest toggle-fondos aleatorio` → `unknown` (probado en vivo); `toggle-fondos` a secas sí funciona (`fondos-toggled`).
- **Arreglo:** parsear el request por tokens en `requestHandler` (`app.tsx:21-36`) y implementar la rama `aleatorio` (elegir wallpaper al azar y aplicarlo) o quitar el bind.

### A4. Calendario congelado en el momento de arranque

- **Dónde:** `src/Popovers.tsx:17-34,34`: `buildCalendarWeeks()` se calcula una vez al crear el componente; sin suscripción ni recomputo.
- **Efecto:** el encabezado de mes (`clockState.monthHeader`, `src/state.ts:80-90`) sí avanza, pero las semanas y el día marcado como "hoy" quedan fijos hasta reiniciar el shell (rollover de mes incorrecto tras 1+ días encendido).
- **Arreglo:** derivar las semanas de un estado reactivo (p. ej. `createComputed` sobre el poll de reloj o recomputar al abrir el módulo `clock`).

### A5. Bluetooth: dispositivos no emparejados inconnectables

- **Dónde:** `src/network.ts:260-267` (`toggleBtDevice` solo hace `connect`/`disconnect`), render en `src/Popovers.tsx:412-438`.
- **Efecto:** un dispositivo descubierto pero no emparejado aparece en la lista y al pulsarlo `bluetoothctl connect` falla en silencio (sin pairing, sin trust, sin agente). El usuario no tiene vía de emparejar desde la UI.
- **Arreglo:** si `!paired`, ejecutar `pair` + `trust` + `connect` (registrar un agente `NoInputNoOutput` o delegar en el agente del escritorio), y mostrar el error en vez de tragárselo.

### A6. Sin hotplug de monitores; referencias globales cruzadas

- **Dónde:** `app.tsx:13-19` (solo `app.get_monitors()` al arrancar, sin escuchar altas/bajas de Astal), `src/state.ts:98-99` (`ioBoxRef` único global), fijado en `src/Bar.tsx:86`.
- **Efecto:** conectar/desconectar un monitor no crea/destruye barras ni popovers en esa salida. En multimonitor, `ioBoxRef` apunta al último `Bar` creado, así que `systemMarginRight` (`state.ts:119-123`) se mide en el monitor equivocado.
- **Arreglo:** suscribirse a `monitor-added`/`monitor-removed` de AGS y crear/destruir ventanas por monitor; guardar la referencia del box por monitor o medir en el monitor que abre el popover.

### A7. `LockScreen(monitor, idx)` ignora sus argumentos y duplica efectos por monitor

- **Dónde:** llamada en `app.tsx:17`; definición en `src/LockScreen.tsx:393-396` (`export function LockScreen()` sin parámetros: `listenForLogindLock()` + `refreshLockBackdrop()` por llamada).
- **Efecto:** con N monitores hay N proxies DBus de logind (solo se conserva el último en `logindProxy`, `LockScreen.tsx:38,268-284`: el resto queda suscrito y fugado) y N refrescos de backdrop (mitigado a medias por `backdropBusy`, `:36-37`). Mismo patrón en `Popovers.tsx:39-48`: suscripción a `wifiPassSsid` por instancia de `Popovers`, jamás desuscrita, con `passEntryRef` pisándose entre monitores.
- **Arreglo:** una sola inicialización global (flag de módulo) para listeners/suscripciones; la parte por-monitor se limita a construir superficies.

### A8. Triple aplicación de wallpaper en carrera

- **Dónde:** `src/Fondos.tsx:276-285`: ejecuta `FONDO_BIN` (`~/.local/bin/fondo` → binario `mac`, que ya aplica con aww/swaybg y guarda estado en `~/.local/state/fondos/`), y **después**, en paralelo, `awww img` con fallback a `swww img`.
- **Efecto:** dos daemons de fondo compiten; el resultado final depende del timing. Además `Fondos.tsx:273-274` escribe `~/.cache/fondo_current` antes de confirmar éxito, alimentando a `get_current_wall` de ambos scripts con un valor quizá nunca aplicado. (Y `swww` no está instalado en este sistema.)
- **Arreglo:** un único aplicador: o `fondo poner <path>` o `awww img`. Escribir cachés solo tras éxito confirmado.

### A9. `browseAndAddFolder`: diálogo modal huérfano + cascada rota

- **Dónde:** `src/Fondos.tsx:212-243`.
- **Detalle:** oculta el overlay (`setFondosVisible(false)`), espera 80 ms y abre `Gtk.FileDialog` con `modal: true` pero sin `transient_for`: en Wayland el diálogo portal puede aparecer desenfocado o en otro workspace. Al confirmar, llama al `--add` inexistente (ver C2) y recarga el escáner igualmente, ocultando el fallo.
- **Arreglo:** mantener el overlay visible y pasar la ventana padre al diálogo, o usar llamada no modal con callback; propagar el error de `--add` a la UI cuando el contrato funcione.

### A10. Subproceso `shell-core` sin supervisión ni aviso

- **Dónde:** `src/state.ts:8` (ruta hardcoded a `target/release/shell-core`), `:27-35` (`createSubprocess` con `JSON.parse` sin try/catch por línea).
- **Efecto:** si el binario no existe (build en debug, ruta movida) o muere (`main.rs:230-232` sale con código 1 si el socket2 de Hyprland no responde), la barra muestra para siempre los valores por defecto de `:28-32`. Una línea corrupta por stdout rompería el parseo en silencio.
- **Arreglo:** verificar existencia del binario al arrancar y avisar; parsear con guard; considerar reintento con backoff o log al journal.

### A11. Workspaces 7-10 invisibles en la barra

- **Dónde:** `src/Bar.tsx:10` (`[1..6]`) vs binds 1-10 en `~/.config/hypr/hyprland.lua:169-172`.
- **Efecto:** los workspaces 7-10 existen por teclado pero no tienen botón ni indicador de ocupado/activo.
- **Arreglo:** pintar 1-10 (o derivar el rango de la config de Hyprland).

### A12. Botones de energía del lock sin estado `armed` y error no fiable

- **Dónde:** `src/LockScreen.tsx:571-600` asigna la clase `armed` al segundo clic; `style.css` no define `.armed` (verificado por grep: 0 coincidencias). `runPower:219-224` usa `systemctl --no-block`, cuyo exit 0 no implica autorización de logind.
- **Efecto:** el doble-clic de confirmación no tiene feedback visual salvo el texto `lock-power-hint` (tampoco estilizada); si logind deniega la acción, no se muestra error.
- **Arreglo:** añadir `.lock-pwr-btn.armed` y `.lock-power-hint` a `style.css`; usar `systemctl ...` sin `--no-block` con timeout o consultar el job resultante.

### A13. Tres errores de tipos reales en `LockScreen.tsx`

- **Dónde:** `:294` `get_connector()` sobre `Object` (el `get_item(0)` de `GListModel` tipa como `Object` en `@girs`); `:306` `win.set_child(<LockSurface/>)` donde se espera `Widget` y llega `Object`; `:415` `Accessor<File|null>` no asignable a la propiedad `file` de `Gtk.Picture`.
- **Evidencia:** salida de `tsc --noEmit --skipLibCheck` (con el resto de ruido de librerías filtrado, solo quedan estos 3 en código propio).
- **Arreglo:** casts tipados (`as Gdk.Monitor`, `as Gtk.Widget`) y para la imagen aceptar `File | undefined` en vez de `null` o mapear `null→undefined` en la computed.

### A14. Doble entrypoint: plantilla muerta junto al shell real

- **Dónde:** `app.ts` + `widget/Bar.tsx` + `style.scss` (plantilla `ags init`) frente a `app.tsx` + `src/Bar.tsx` + `style.css`.
- **Efecto:** `ags run` sin fichero usa por defecto `--directory ~/.config/ags` (inexistente en este sistema) y búsqueda de entry `app.*`: ambiguo qué arranca. La instancia en vivo corre `ags run /home/m1ke/TypeTest/app.tsx` (confirmado en `ps`), pero cualquier automatización que invoque solo el directorio puede lanzar la plantilla de ejemplo ("Welcome to AGS!") con su propio `instanceName` ausente.
- **Arreglo:** borrar `app.ts`, `widget/` y `style.scss`, o renombrarlos a `*.bak`.

### A15. Promesas sin `catch` en la barra

- **Dónde:** `src/Bar.tsx:24,30,40,96` (`execAsync` de rofi, de `shell-core ws`, de volumen) sin `.catch`.
- **Efecto:** un binario ausente genera unhandled rejection en el journal del shell y ninguna señal al usuario; en volumen, la UI ya cambió optimistamente (`state.ts:62-68`).
- **Arreglo:** `.catch(() => {})` sistemático como mínimo, idealmente con log.

### A16. Carrera de mute contra volumen en vuelo

- **Dónde:** `src/state.ts:74-78` (`toggleMuteLive` no marca `wpctlBusy` ni espera a `pendingVol`) frente a `flushVolumeCommand:48-60`.
- **Efecto:** `wpctl set-mute toggle` y un `set-volume` en vuelo pueden ejecutarse en orden inverso al de la UI; el estado optimista y el real divergen hasta el siguiente emit de PipeWire.
- **Arreglo:** serializar también el mute por la misma cola (`pendingVol`/busy) o esperar a que `flushVolumeCommand` termine.

---

## 🟡 Medios

### M1. Rutas absolutas hardcoded a `/home/m1ke`

- **Dónde:** `src/state.ts:8-10` (`CORE_BIN`, `FONDO_BIN`, `ICONS_DIR` → symlinks de Waybar en `dotfiles`), `src/LockScreen.tsx:10-11,457,548`, `src/Fondos.tsx:135,192,203`.
- **Efecto:** el proyecto no es portable ni a otro usuario; `ICONS_DIR` acopla la barra a una config externa (si Waybar desaparece, iconos rotos sin aviso).
- **Arreglo:** resolver con `GLib.get_home_dir()`/`SRC` y copiar los iconos necesarios a `assets/` del proyecto.

### M2. Sensor de temperatura por heurística frágil

- **Dónde:** `rust-backend/src/main.rs:113-127`: primer `Component` cuyo label contiene `tctl`/`package`/`cpu`; fallback a `/sys/class/thermal/thermal_zone0/temp`.
- **Efecto:** el primer match de sysinfo no garantiza CPU (orden no documentado); `thermal_zone0` puede ser ACPI/WiFi según enumeración del kernel. En este equipo devuelve 48-50 °C (verosímil), pero no es robusto.
- **Arreglo:** preferir `x86_pkg_temp`/`k10temp Tctl` explícitos y validar rango (20-120 °C); marcar `temp` ausente como tal en vez de inventarla.

### M3. GPU solo NVIDIA

- **Dónde:** `main.rs:41-49,88-90` (`nvidia-smi`, lectura síncrona cada 2 ticks).
- **Efecto:** en GPU AMD/Intel el popover de sistema muestra 0 % permanente. Además la llamada bloqueante dentro del lock (ver A2) penaliza cada 2 s.
- **Arreglo:** leer `/sys/class/drm/card*/device/gpu_busy_percent` como fallback AMD; mover la lectura fuera del lock (ver A2).

### M4. `occupied_ws` incluye workspaces especiales y efímeros

- **Dónde:** `main.rs:108-110` vuelca todos los IDs de `Workspaces::get()` sin filtrar negativos (especiales) ni persistentes vacíos.
- **Efecto:** la UI recibe IDs que nunca pintará (1-6) y que ensucian cualquier lógica futura de "ocupado".
- **Arreglo:** filtrar `id > 0` en Rust o en `Bar.tsx`.

### M5. Red: solo RX, suma todas las interfaces, sin GB/s

- **Dónde:** `main.rs:68-74` (`format_speed` sin rama GB), `:98-102` (suma todo `iface != "lo"`).
- **Efecto:** túneles VPN/Docker/Tailscale doble-cuentan el tráfico; descargas grandes se muestran como MB/s con decimal en vez de GB/s; no hay TX por ninguna parte (la barra sugiere "red" simétrica).
- **Arreglo:** usar `total_received` con delta propio (y TX si se quiere), filtrar interfaces virtuales o elegir la interfaz default vía ruta por defecto.

### M6. `vol` puede superar 100 en el estado

- **Dónde:** `main.rs:51-66` (`read_volume` no clampea tras el cast).
- **Efecto:** si el sink se fuerza >100 %, la UI muestra p. ej. 137 % mientras `setVolumeLive` (`state.ts:63`) clampea a 100 al interactuar: inconsistencia visual.
- **Arreglo:** `min(100)` en Rust o al consumir.

### M7. Contraseña WiFi visible en `ps` y perfil borrado antes de conectar

- **Dónde:** `src/network.ts:154,173` (password como argv de `nmcli`), `:172` (`connection delete id <ssid>` previo a conectar).
- **Efecto:** cualquier proceso local puede leer la clave en `/proc/<pid>/cmdline` durante la conexión. Si el usuario escribió mal la contraseña en una red que ya tenía perfil guardado, ese perfil se destruye antes del intento.
- **Arreglo:** preferir crear perfil temporal con nombre distinto y borrar el antiguo solo si el nuevo conecta; documentar la exposición por argv (NetworkManager no ofrece stdin para el secreto vía nmcli).

### M8. Toggles de radio optimistas sin rollback

- **Dónde:** `src/network.ts:109-116` (WiFi), `:235-243` (Bluetooth — este además hace `rfkill unblock` que puede requerir privilegios y falla en silencio).
- **Efecto:** si `nmcli radio`/`bluetoothctl power` falla, la UI afirma el nuevo estado hasta el próximo `refresh*` manual (al abrir el popover). Sin refresh periódico, el estado puede quedar stale indefinidamente ante cambios externos (tecla Fn, `rfkill`, otro escritorio).
- **Arreglo:** refrescar tras el comando con su resultado real y anteponer `await` al refresco en vez de `setTimeout` fijo (600/500 ms).

### M9. Redes ocultas (SSID vacío) inalcanzables

- **Dónde:** `src/network.ts:87` (`if (!ssid) continue`).
- **Efecto:** las redes con broadcast desactivado aparecen en nmcli con SSID `--`/vacío y se descartan sin posibilidad de conexión manual.
- **Arreglo:** aceptar la fila con marcador "Red oculta" o añadir entrada manual de SSID.

### M10. Doble escaneo WiFi al expandir

- **Dónde:** `src/Popovers.tsx:197-198`: `refreshWifi(false)` y `refreshWifi(true)` seguidos.
- **Efecto:** dos listados concurrentes; el segundo (con rescan) puede ser pisado por el primero si resuelve más tarde, dejando el spinner desincronizado (`wifiScanning`).
- **Arreglo:** dejar solo `refreshWifi(true)`.

### M11. Recomposición masiva de la rejilla de fondos

- **Dónde:** `src/Fondos.tsx:107-131` (`commitBatch` cada 6 ítems y timer de 45 ms que llama `recomputeFiltered`), `:488-497` (`For` sobre `wallRows` recreado en cada commit).
- **Efecto:** con bibliotecas grandes, cada commit reconstruye arrays y remonta celdas: parpadeo y pérdida de posición de scroll. Si el proceso Python se cuelga, el timer `SOURCE_CONTINUE` (`:130`) vive para siempre.
- **Arreglo:** acumular y commitear en lotes mayores (p. ej. 24) o al terminar el stream; tope de tiempo para el timer.

### M12. Cachés que nunca se limpian

- **Dónde:** `scripts/scan_walls.py:120-129` (miniaturas `t3:` sin GC), `scripts/blur_lock_wall.py:86-98` (solo borra `lock-*.jpg` previos al generar uno nuevo).
- **Efecto:** crecimiento indefinido de `~/.cache/typetest-thumbs/` con cada cambio de fondo/mtime; claves basadas solo en ruta+mtime_ns no detectan cambios de contenido con mismo mtime.
- **Arreglo:** GC por antigüedad/tamaño o invalidar incluyendo tamaño; limpiar thumbs huérfanos al escanear.

### M13. Parseo de procesos `swaybg` con falsos positivos y sin espacios

- **Dónde:** `scripts/scan_walls.py:48-58`, `scripts/blur_lock_wall.py:34-42` (`ps -eo args` + regex `(?:-i|--image)\s+([^\s]+)`).
- **Efecto:** incluye procesos de otros usuarios y cualquier línea que contenga "swaybg" (incluido un editor con ese texto); rutas con espacios truncadas.
- **Arreglo:** filtrar por UID/ejecutable (`pgrep -x swaybg` + `/proc/<pid>/cmdline` tokenizado).

### M14. Rama `hyprpaper` muerta

- **Dónde:** `scripts/scan_walls.py:38-46`, `scripts/blur_lock_wall.py:22-31`.
- **Efecto:** `hyprpaper` no está instalado (`command -v` vacío) y el subcomando `hyprctl hyprpaper listactive` pertenece a la era pre-0.57; la rama solo añade latencia de subprocess en cada apertura a su dataset (14 ítems / lock).
- **Arreglo:** eliminar la rama o tras el binario `hyprpaper` real si se instala.

### M15. Detalles PAM menores

- **Dónde:** `scripts/check_pass.py:59-76`: ante fallo de `malloc` se devuelve `PAM_CONV_ERR` (19) pero el array `calloc` no se libera; `:65-67` se alimenta la contraseña a cualquier prompt (incluidos `PAM_PROMPT_ECHO_ON`, style 2) sin mirar `msg`; sin `libc.memset` de la copia tras su uso.
- **Efecto:** fugas menores por intento y respuestas potencialmente erróneas ante prompts no-password (p. ej. 2FA). En lockers pam_unix `conv` debe responder solo a `PAM_PROMPT_ECHO_OFF`.
- **Arreglo:** responder solo a style 1; liberar con `free` tras `pam_end` (PAM libera las respuestas, pero el array intermedio si se abandona a mitad no).

### M16. Cuentas con contraseña vacía no pueden desbloquear

- **Dónde:** `scripts/check_pass.py:94-96` (`if not password: exit(1)`) y `src/LockScreen.tsx:170-174` (retorna sin verificar si `!pwd`), pese a que el fallback `unix_chkpwd` se invoca con `nullok`.
- **Efecto:** usuarios con password vacío (nullok) jamás entran por el lock propio.
- **Arreglo:** permitir el intento con cadena vacía cuando el campo está vacío pero el usuario confirma explícitamente (Enter), o documentar la limitación.

### M17. `disposeInstance` y gestión manual dedispose de objetos GObject

- **Dónde:** `src/LockScreen.tsx:244-250`: `GLib.idle_add` + `instance.run_dispose()` tras soltar la referencia.
- **Efecto:** `run_dispose` manual sobre un `Gtk4SessionLock.Instance` ya no referenciado puede provocar doble dispose (crash del proceso del shell con el lock aún/bien cerrado, según timing).
- **Arreglo:** dejar que el GC de GJS recoja la instancia tras `unlock()`; si hay que forzar, seguir el patrón recomendado por Gtk4SessionLock (dispose vía señal `unlocked` sin `run_dispose` manual).

### M18. Foco primario con doble fuente de verdad

- **Dónde:** `app.tsx:17` pasa `idx===0`; `src/LockScreen.tsx:293-295` recalcula `isPrimary` con `display.get_monitors().get_item(0).get_connector()`; y `:321-324` solo asigna `primaryEntry` si es `null`, compitiendo con el callback `$` de `:486-503`.
- **Efecto:** si el orden de Gdk difiere del de `app.get_monitors()`, el entry con foco puede no ser el visible en el monitor principal; con monitores reordenables en caliente, race entre ambos caminos.
- **Arreglo:** una única fuente (el índice de Astal o el conector) y asignar `primaryEntry` solo en el callback del entry.

### M19. Teclado y foco desiguales entre popovers

- **Dónde:** `src/Popovers.tsx:136` solo la ventana IO declara `keymode={ON_DEMAND}`; las ventanas clock/system (`:53-62`, `:80-90`) no. El botón ojo de contraseña (`:290-295`) es focusable y roba el foco al entry (en el lock sí se usó `focusable={false}` en `LockScreen.tsx:509,521,575,585,595`).
- **Efecto:** Escape por teclado no cierra reloj/sistema (solo IO); tras pulsar el ojo en WiFi hay que volver a clicar el campo para escribir.
- **Arreglo:** `keymode ON_DEMAND` en las tres ventanas con handler Escape común; botones auxiliares con `focusable={false}` y `grab_focus` posterior al entry.

### M20. CSS: destrucción de defaults y definiciones duplicadas

- **Dónde:** `style.css:1-6` (`* { all: unset }` + tipografía global), `:19-26` vs `:483-488` (`.fondos-card` definida dos veces: translúcida y luego opaca; gana la segunda), clases usadas sin regla: `.lock-backdrop` (`LockScreen.tsx:414`), `.lock-power-hint` (`:565`), `.lock-window` (`:300`), además de `.armed` (A12).
- **Efecto:** `all: unset` elimina indicadores de foco y comportamiento accesible de widgets (entries, scales, botones) — en una pantalla de bloqueo es especialmente grave para navegación por teclado en el único campo. La regla duplicada confunde el mantenimiento visual.
- **Arreglo:** sustituir `all: unset` por reset selectivo; fusionar `.fondos-card`; añadir las clases ausentes o retirarlas del TSX.

---

## ⚪ Bajos / configuración

### B1. Dependencias sin fijar y sin lockfile

- **Dónde:** `package.json`: `"ags": "*"` y `"gnim": "*"`; no hay `package-lock.json` en la raíz (solo dentro de `node_modules/ags/`), ni sección `scripts`, ni `typescript` como devDependency.
- **Efecto:** una instalación fresca puede resolver versiones incompatibles con el código; no hay forma estándar de typecheckear (`tsc` se invocó vía `npx -p typescript`).
- **Arreglo:** fijar versiones, commitear lockfile, añadir `"typecheck": "tsc --noEmit"`.

### B2. `tsconfig.json` sin `skipLibCheck` ni `exclude`

- **Dónde:** `tsconfig.json` (14 líneas): sin `skipLibCheck`, sin `exclude` para `node_modules`/`@girs`. `@girs` contiene tipos GTK3 y GTK4 a la vez → errores TS2300 por identificadores duplicados (`Gtk30`, `Gdk30`, `Astal40`…) que ocultan los errores reales del proyecto (ver A13).
- **Arreglo:** `"skipLibCheck": true` y/o `"exclude": ["node_modules", "@girs"]` limitando `@girs` a los módulos usados.

### B3. `.gitignore` incompleto

- **Dónde:** `.gitignore` solo ignora `node_modules/` y `@girs/`.
- **Efecto:** `rust-backend/target/` (332 MB), `scripts/__pycache__/`, y cualquier caché local quedarían commiteables.
- **Arreglo:** añadir `rust-backend/target/`, `__pycache__/`, `*.pyc`.

### B4. Ruido menor en TSX

- **Dónde:** `src/Bar.tsx:68,73,78` incluye `""` como clase cuando no hay warn/crit; `:20` `visible={true}` redundante; líneas vacías con espacios en `:54,64,91`.
- **Efecto:** inocuo en runtime; ensucia el código y `cssClasses` con cadena vacía puede generar claves de estilo vacías en gnim.
- **Arreglo:** construcción condicional de clases sin placeholder vacío.

### B5. Entradas `ws` inválidas silenciosas en Rust

- **Dónde:** `rust-backend/src/main.rs:169-175`: `args.len() > 2` acota pero cualquier `num` no parseable cae al `if let Ok` y sale con 0 sin mensaje.
- **Efecto:** errores de invocación desde la barra invisibles en journal.
- **Arreglo:** `eprintln!` y exit ≠ 0 ante argumento inválido.

### B6. Estilo Python one-liners y rutas duplicadas

- **Dónde:** `scripts/blur_lock_wall.py:2` y `scripts/scan_walls.py:2` (imports `hashlib, os, re, subprocess` en una línea); `get_current_wall` duplicada con variantes entre ambos scripts (`blur:9-57` vs `scan:26-73`) con conjuntos de exclusión distintos — origen directo de C3 inconsistencias.
- **Arreglo:** extraer un módulo común (`wallcurrent.py` o función compartida) para que ambos scripts detecten el fondo igual.

### B7. Cero tests

- **Dónde:** `cargo test` → 0 tests; sin tests de TypeScript ni de los scripts Python. Los parsers frágiles (nmcli `:79-94`, bluetooth `:199-223`, volumen `main.rs:51-66`, contrato de Fondos) no tienen red de regresión.
- **Arreglo:** tests unitarios para parsers (con fixtures de salida real de nmcli/bluetoothctl/wpctl) y un smoke test del contrato NDJSON de `scan_walls.py`.

---

## ✅ Verificado correcto (no tocar)

| Comprobación | Resultado |
|---|---|
| `nmcli -t -f WIFI g` (`network.ts:56`) | Sintaxis válida, devuelve `enabled` |
| `bluetoothctl devices Connected/Paired` (`network.ts:195-196`) | Subcomandos válidos en BlueZ 5.88 (sin controlador en el momento de la prueba) |
| `Manager.GetSession("auto")` de logind (`LockScreen.tsx:255-266`) | Funciona: devuelve `/org/freedesktop/login1/session/_32` |
| Contraseña PAM incorrecta | `check_pass.py` sale con código 1 |
| Regex de `awww query` (`scan_walls.py:30`, `blur_lock_wall.py:14`) | Captura bien la ruta en el formato `: HDMI-A-1: ..., currently displaying: image: <ruta>` |
| `cargo clippy -- -D warnings` | Limpio, 0 avisos |
| `python3 -m py_compile scripts/*.py` | OK |
| `shell-core` en vivo | Emite JSON completo y coherente (cpu/mem/temp/gpu/vol) |
| Instancia en ejecución | `ags run /home/m1ke/TypeTest/app.tsx`, instancia `typetest` respondiendo a requests |
| `assets/arch.svg` | XML válido |
| Req. `fondos` / `toggle-fondos` (`app.tsx:27-34`) | Responden `fondos-open` / `fondos-toggled` |

## 🔍 Cómo se verificó (comandos)

```
npx -p typescript tsc --noEmit -p tsconfig.json          # 3 errores propios, resto ruido @girs/sistema
npx -p typescript tsc --noEmit --skipLibCheck ...        # filtra ruido: solo LockScreen.tsx:294,306,415
cargo clippy --manifest-path rust-backend/Cargo.toml -- -D warnings   # limpio
cargo test --manifest-path rust-backend/Cargo.toml       # 0 tests
python3 -m py_compile scripts/*.py                       # OK
python3 scripts/scan_walls.py --add /tmp                 # ignora --add, vuelca NDJSON (C2)
timeout 8 python3 scripts/scan_walls.py                  # 14 ítems, todos ajustes/ (C3)
hyprctl dispatch workspace 1                             # error Lua: hl.dispatch(workspace 1) (C1)
ags request -i typetest toggle-fondos aleatorio          # unknown (A3)
ags request -i typetest toggle-fondos                    # fondos-toggled
timeout 3 ./rust-backend/target/release/shell-core       # JSON en vivo OK
printf 'wrongpass\n' | python3 scripts/check_pass.py     # exit 1
rg 'armed|lock-backdrop|lock-power-hint|lock-window' style.css src/   # armed/hint/backdrop sin regla CSS (A12/M20)
hyprctl -j monitors / workspaces / layers                # contexto Hyprland 0.57.2, 1 monitor, ws1
gdbus call --system ... Manager.GetSession auto          # OK (session/_32)
awww query                                               # ruta ajustes/... (C3)
ps aux | grep -E 'ags|shell-core'                        # instancia viva desde app.tsx
```

## ⚠️ Límites de esta auditoría

- No se bloqueó la pantalla real, no se introdujo la contraseña correcta en PAM y no se ejecutó un cambio de workspace a otro distinto (solo sobre el workspace 1 actual) para no interrumpir la sesión del usuario.
- No se probó el flujo completo de Fondos (aplicar wallpaper) ni el de pairing Bluetooth por ser acciones con efectos persistentes.
- La auditoría no ha modificado ningún fichero del proyecto salvo artefactos generados por las propias verificaciones (`scripts/__pycache__/`, cachés de miniaturas).

---

## Estado tras las correcciones (2026-12-12, sesión 2)

Corregidos en código: backend Rust (dispatch Lua, red/TX, mutex, tests), Python
(contrato Fondos completo, PAM 1 servicio + `pam_acct_mgmt`, blur sin captura
cruda, `_wallcommon`), TSX/TS (rutas `$HOME`, cola de audio, BT pair/trust,
contraseña WiFi sin borrar perfil, calendario reactivo, workspaces 1-10,
hotplug de monitores, `toggle-fondos aleatorio`, tipos 3 corregidos), CSS
(estado armado visible), configs (`tsconfig.skipLibCheck`, `.gitignore`,
versiones fijadas, fallback `hyprlock` en hypridle) y fuente global =
JetBrainsMono Nerd Font (la de kitty).

### Lockscreen: contraseña correcta rechazada + botones reiniciando

- **Botones de energía (Causa raíz):** el primer click ARMABA la acción, pero
  las clases `.armed` y `.lock-power-hint` no existían en `style.css` → el
  armado era invisible. El segundo click (de confirmación) ejecutaba
  `systemctl reboot/poweroff` sin aviso. Arreglo: `.armed` en rojo,
  `.lock-power-hint` en grande, ventana de 4s, guarda anti-doble-disparo
  (2º click válido solo >600ms tras armar).
- **Contraseña correcta (cadena):** `check_pass.py` probaba `system-auth` y,
  si fallaba, también `login` → cada intento contaba **doble** en faillock
  (`deny=3` por defecto en Arch) → tras 2 intentos la cuenta se bloqueaba y ni
  la correcta entraba (~10 min, `unlock_time`). Arreglo: un solo servicio
  (`system-auth`); log de diagnóstico sin contraseñas en
  `~/.local/state/typetest/pass-check.log` (`auth_ret`/`acct_ret`/`pwd_len`).
  Además `verifyAndUnlock` ahora lee el texto del `Gtk.Entry` primario en vez
  del estado `lockPass` (posible desync entre monitores). Verificado en vivo
  que `pam_acct_mgmt` en system-auth devuelve 0 y que contraseña mala da
  `auth_ret=7`: el backend PAM no era el problema de fondo.
- **Pendiente de verificación manual (solo el usuario puede teclear su
  contraseña):** desbloquear la cuenta si faillock la bloqueó
  (`sudo faillock --user m1ke --reset` o esperar ~10 min), relanzar la shell
  (no hay autostart; tras el reboot accidental no quedó instancia) y probar
  SUPER+L. Tras el intento, `pass-check.log` muestra `auth_ret=0` si entró.

Verificación sesión 2: `tsc` sin errores en ficheros propios, `clippy -D
warnings` limpio, `cargo test` 2/2, `python3 -m unittest` 7/7, `py_compile` OK.
No se llegó a probar la contraseña correcta (no se dispone de ella).

---

## Cierre completo (2026-12-12, sesión 3)

Verificadas las 50 incidencias contra el código corregido por las sesiones
2-3 y corregidos los restos:

- **A6** `ioBoxRef` global → mapa por conector (`setIoBoxRef(box, connector)`,
  `removeIoBoxRef` en destroy); el margen del popover system se mide en el
  monitor que abre. Hotplug de monitores: la primera versión (señal
  `monitor-added` de Gdk) lanzaba `JS ERROR` en vivo en `GdkWaylandDisplay`
  y `app.get_monitors()` es un array JS sin señales → reconciliación por
  poll de 5s contra `seenMonitors`. Verificado en vivo sin errores JS.
- **A9** `Gtk.FileDialog` sin padre → se pasa la ventana de Fondos como
  argumento `parent` de `select_folder(parent, ...)` (la API no tiene
  `set_transient_for`); el overlay ya no se oculta.
- **A14** borrados `app.ts`, `widget/` y `style.scss` (backup en
  `/tmp/kilo/dead-entrypoints-backup.tgz`). Único entrypoint: `app.tsx`.
- **C5** el fallback a hyprlock registra la causa en
  `~/.local/state/typetest/lock.log`; la ventana de exposición si
  `ext-session-lock` es rechazado es irreducible (ningún lock retenido).
- **M1** iconos copiados a `assets/icons/` del proyecto (cpu/temp/mem/vol/
  wifi); `ICONS_DIR` ya no apunta a los symlinks de Waybar.
- **M9** redes ocultas: la fila se conserva como "Red oculta", el formulario
  pide el SSID a mano (`wifiManualSsid`) y se crea perfil con
  `wifi.hidden yes` + `connection up`.
- **M20** `.fondos-card` fusionada en una sola regla; focos repuestos
  (`entry:focus, button:focus` con outline) tras el reset global.
- **B1** `package-lock.json` generado (ags 3.1.2 / gnim 1.9.1 fijados),
  `typecheck` en scripts. **B2/B3** ya cerrados en sesión 2.
- **Bluetooth**: `bluetoothctl show` sin controlador (exit 1) se trata como
  apagado, sin ensuciar el log con `refreshBluetooth: Error`.
- **Autostart**: `hl.exec_cmd("ags run /home/m1ke/TypeTest/app.tsx")` en
  `hyprland.lua` (backup en `/tmp/kilo/hyprland.lua.bak`). `faillock`
  reseteado (`sudo faillock --user m1ke --reset`, ejecutado OK).
- **Instancia relanzada** y verificada en vivo: `ags list` → `typetest`,
  requests responden, `shell-core` emite JSON coherente, log del proceso
  sin `JS ERROR` ni errores de Bluetooth.

Verificación final sesión 3: `tsc` 0 errores propios; `clippy -D warnings`
limpio; `cargo test` 2/2; `python3 -m unittest` 7/7; `py_compile` OK;
`scan_walls.py` emite `dirs` + ítems con `root` desde `~/Pictures/wallpapers`.

Pendiente único, intransferible: la prueba con la contraseña correcta en el
lockscreen (SUPER+L) — solo el usuario puede teclearla. Tras el intento,
`~/.local/state/typetest/pass-check.log` debe mostrar `auth_ret=0`.
