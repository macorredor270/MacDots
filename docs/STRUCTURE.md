# Estructura de MacDots 2.0

Árbol del proyecto. Lo que falta está en [PARITY.md](PARITY.md).

## Árbol

```
MacDots/
├── .cargo/config.toml             alias `cargo xtask`
├── .github/workflows/             check.yml: lo mismo que `cargo xtask check` · binaries.yml: binarios
├── .editorconfig  .gitattributes  .gitignore
├── .qmllint.ini
├── Cargo.toml  Cargo.lock         workspace; aquí vive la única versión del proyecto
├── rust-toolchain.toml            versión de Rust
├── deny.toml                      licencias y avisos de seguridad
├── install.sh  update.sh          instalar y actualizar
├── instalar.sh  actualizar.sh     los llaman los equipos con 1.x (ruta fija)
├── estado.json                    aviso público (ruta fija)
├── README.md  LICENSE  PLAN.md  CLAUDE.md
│
├── crates/                        RUST: toda la lógica
│   ├── proto/                     contrato único entre todos
│   │   ├── src/                   message.rs · chat.rs · settings.rs · paths.rs · server.rs · chat_api.rs · askpass.rs
│   │   └── fixtures/              un JSON por mensaje; lo leen las pruebas de Rust y de QML
│   ├── macd/                      demonio de la shell
│   │   ├── src/
│   │   │   ├── main.rs  bus.rs    arranque · entrada y salida por líneas
│   │   │   ├── metrics/           cpu, memoria, temperatura, red
│   │   │   ├── network.rs         redes guardadas, ocultas y conexión actual
│   │   │   ├── processes.rs       administrador de tareas
│   │   │   ├── equalizer.rs       MAC EQ
│   │   │   ├── monitors.rs  hyprland.rs
│   │   │   ├── admin.rs           seguridad y cambios con contraseña
│   │   │   ├── diagnostics.rs  reports.rs  welcome.rs
│   │   │   ├── files.rs  magick.rs
│   │   │   ├── settings/          leer, validar, guardar
│   │   │   ├── theme/             paleta a partir del fondo; plantillas de kitty, rofi y GTK
│   │   │   ├── wallpapers/        escaneo, fondo por pantalla, imagen del bloqueo
│   │   │   ├── desktop/           inactividad, zona horaria, brillo, lanzador
│   │   │   ├── chat/              conexión, claves age, archivos, fotos, Markdown y vault.rs (cifrado local)
│   │   │   └── updates/           versión nueva, paquetes y progreso
│   │   └── tests/                 el proceso entero, por stdin y stdout
│   ├── mac/src/                   orden `mac`: screenshot, record, volume, wallpaper, clean, restore, crashes, rofi, shell, askpass, claude
│   ├── install/
│   │   ├── src/
│   │   │   ├── phases/            backup, packages, links, system, security, login, boot, grub, verify…
│   │   │   ├── hardware/          detección, energía, wifi, compatibilidad
│   │   │   ├── migrate/           de 1.x a 2.0: copia, nunca mueve
│   │   │   └── progress.rs
│   │   └── tests/                 instalación simulada en una carpeta temporal
│   ├── server/
│   │   ├── src/                   routes · accounts · messages · files · moderation · limits · reports…
│   │   ├── deploy/                Dockerfile · compose*.yaml · .env.example
│   │   ├── migrations/            SQL numerado; parte del esquema de 1.x
│   │   └── tests/                 las mismas pruebas contra el servidor de Python y el de Rust
│   └── xtask/src/                 check, format, i18n, qml
│
├── quickshell/                    QML: solo pinta
│   ├── shell.qml                  entrada de la barra y las ventanas
│   ├── apps/                      una entrada por aplicación, cada una en su proceso: Settings, Wallpapers,
│   │                              Tasks, Updates, Help. Los enlaces a las demás carpetas hacen falta para que `qs.` las encuentre
│   ├── lock.qml                   entrada del bloqueo, en otro proceso
│   ├── theme/                     Colors · Metrics · Typography · Motion
│   ├── services/                  Macd (cliente del demonio) · I18n · Popovers · Audio · Wifi · Notifications…
│   ├── utils/                     funciones puras, con pruebas: Units · Month
│   ├── widgets/                   Label, Icon, Card, TextButton, Slider, Switch, Select, ListRow, HeaderWindow, AppWindow…
│   ├── modules/
│   │   ├── bar/                   Launcher, Workspaces, Media, Clock, Tray, System, Output
│   │   ├── popovers/              PopoverHost y su contenido: Calendar, System, Connections, Media…
│   │   ├── desktop/               sin ventana: NightLight, Timezone, Wallpapers, avisos del chat y de versiones
│   │   ├── notifications/  osd/  passwords/
│   │   ├── settings/              SettingsWindow, sus filas y *Page: Desktop, Bar, Displays, Input, Sound,
│   │   │                          Network, Session, Lock, Security, Community, Diagnostics, About
│   │   ├── wallpapers/  taskmanager/  help/  setup/  updater/  photo/
│   │   ├── chat/                  Sidebar, MessageList, MessageText, Composer, InfoPanel, Unlock…
│   │   └── lock/                  LockScreen, Password, Notes, Music, Power
│   ├── assets/icons/              SVG de la interfaz
│   └── tests/                     tst_*.qml con qmltestrunner
│
├── i18n/                          un JSON por idioma (12) y grub.jsonl
│
├── config/                        → ~/.config       (ruta fija)
│   ├── hypr/                      Lua: hyprland.lua carga un archivo por tema
│   ├── kitty/  rofi/  fastfetch/  bat/  fish/  nano/  gtk-3.0/  gtk-4.0/  qt6ct/
│   ├── pipewire/  wireplumber/  macdots/
│   └── starship.toml  mimeapps.list  code-flags.conf  community.url
├── shell/                         → ~/.zshrc y ~/.bashrc    (ruta fija)
├── local-share/                   → ~/.local/share  (ruta fija)
├── system/etc/                    → /etc: sysctl, NetworkManager, systemd
├── packages/                      pacman.txt · aur.txt
├── extras/                        grub/ · plymouth/ · sddm/
├── samples/                       fondos de muestra
│
├── tests/                         lo que cruza varias piezas: actualizador, zsh, vuelta atrás
└── docs/
    ├── STRUCTURE.md
    ├── PARITY.md                 cada función de 1.x y su estado
    └── assets/                   capturas del README
```

## Reglas

1. **Dependencias en un sentido:** `macd`, `mac`, `install` y `server` usan `proto`, y nunca se
   usan entre sí.
2. **QML no decide:** `modules/` usa `widgets/`, `services/`, `utils/` y `theme/`. Un módulo no importa otro.
   Solo `services/Macd` habla con el demonio.
   Cada aplicación de `apps/` lanza su propio `macd --quiet` y avisa a la barra de lo que guarda.
   Se abren con `mac app NOMBRE [página]`. El chat es otra ventana, pero vive en el proceso de la
   barra, que recibe los mensajes. Hace falta Quickshell 0.3.
3. **Un cambio de protocolo** toca `proto`, su JSON en `fixtures/` y las pruebas de ambos lados
   en el mismo commit.
4. **Pruebas:** las unitarias, junto al código; las de un proceso entero, en el `tests/` de su
   crate; las que cruzan piezas, en `tests/`.
5. **Nombres:** código en inglés; documentos y rutas fijas, como ya estaban. QML en `PascalCase`,
   carpetas en minúscula.

## Rutas fijas

Los equipos con 1.x ya apuntan a ellas. Moverlas rompe la actualización:

- `instalar.sh`, `actualizar.sh`, `estado.json`: los usan los equipos con 1.x.
- `~/.local/state/macdots/comunidad` y `~/.local/state/fondos`: identidad del chat y fondos, compartidos con 1.x.
- Los demás nombres de 1.x los pasa a los nuevos `crates/install/src/migrate`.
- `config/`, `shell/`, `local-share/`: destino de enlaces simbólicos. `~/.zshrc` apunta a
  `shell/.zshrc`; por eso el QML va en `quickshell/` y no en `shell/`.
- `extras/grub/` y `extras/plymouth/`: el instalador los compara y, si cambian, los reinstala.

## Lenguajes

| Lenguaje | Dónde | Por qué |
|---|---|---|
| **Rust** | `crates/` | Toda la lógica |
| **QML** | `quickshell/` | Toda la interfaz; JavaScript solo en expresiones cortas |
| **SQL** (SQLite) | `crates/server/migrations/` | El servidor ya usa SQLite; se conserva la base de datos |
| **Lua** | `config/hypr/` | Lo exige Hyprland |
| Shell, Python, TypeScript | zsh y lanzadores; complemento de Kitty y ganchos de Claude; web | Lo exige cada programa; nada de lógica nueva |

Descartados:

- **C++:** añade otro sistema de compilación y ata el binario a la versión de Qt. Solo si una
  medida demuestra que JSON por stdin no basta.
- **GLSL:** el dibujo por CPU de Qt [no admite `ShaderEffect`](https://doc.qt.io/qt-6/qtquick-visualcanvas-adaptations-software.html),
  y es el modo de serie del plan.
- **Go o Python para el demonio:** repetirían lo que ya hace Rust.

## Herramientas

| Herramienta | Uso |
|---|---|
| `cargo xtask check` | Una sola orden con todo lo que comprueba la CI |
| `rustfmt`, `clippy`, `cargo test` | Rust |
| `qmlformat`, `qmllint`, `qmltestrunner` | QML; vienen con Qt |
| `cargo-deny` | Licencias y vulnerabilidades de las dependencias |
| `shellcheck` | `install.sh`, `update.sh` y las pruebas de shell |
