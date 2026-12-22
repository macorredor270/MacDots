# Estructura de MacDots 2.0

Diseño del árbol completo. Cada carpeta se crea en la fase que la necesita (ver
[PLAN.md](../PLAN.md)); no hay carpetas vacías «para luego».

## Árbol

```
MacDots/
├── .cargo/config.toml             alias `cargo xtask`
├── .github/
│   ├── workflows/
│   │   ├── ci.yml                 formato, clippy, pruebas, QML, traducciones, shell
│   │   ├── install.yml            instalación limpia y actualización desde 1.2.0
│   │   └── release.yml            binarios, sumas SHA-256 y notas de versión
│   ├── ISSUE_TEMPLATE/            bug.yml · feature.yml · config.yml
│   ├── dependabot.yml
│   └── pull_request_template.md
├── .editorconfig  .gitattributes  .gitignore
├── .qmlformat.ini  .qmllint.ini
├── Cargo.toml  Cargo.lock         workspace; aquí vive la única versión del proyecto
├── rust-toolchain.toml            versión de Rust
├── deny.toml                      licencias y avisos de seguridad
├── instalar.sh  actualizar.sh     lanzadores mínimos (ruta fija)
├── estado.json                    aviso público (ruta fija)
├── README.md  CHANGELOG.md  LICENSE
├── CONTRIBUTING.md  SECURITY.md  PLAN.md
│
├── crates/                        RUST: toda la lógica
│   ├── proto/                     contrato único entre todos
│   │   ├── src/                   message.rs · settings.rs · paths.rs · chat_api.rs
│   │   └── fixtures/              un JSON por mensaje; lo leen las pruebas de Rust y de QML
│   ├── macd/                      demonio de la shell
│   │   ├── src/
│   │   │   ├── main.rs  bus.rs    arranque · entrada y salida por líneas
│   │   │   ├── metrics/           cpu, memoria, temperatura, red
│   │   │   ├── network.rs         redes guardadas, ocultas y conexión actual
│   │   │   ├── processes.rs       administrador de tareas
│   │   │   ├── settings/          leer, validar, guardar
│   │   │   ├── theme/             paleta a partir del fondo; plantillas de kitty, rofi y GTK
│   │   │   ├── wallpapers/        escaneo, miniaturas, desenfoque
│   │   │   ├── desktop/           luz nocturna, inactividad, zona horaria, batería
│   │   │   ├── chat/              cliente, identidad, cifrado age, archivos
│   │   │   └── updates/           versión nueva, paquetes, informes de fallos
│   │   └── tests/                 el proceso entero, por stdin y stdout
│   ├── mac/src/                   orden `mac`: capture, volume, clean, restore, shell, askpass, claude
│   ├── install/
│   │   ├── src/
│   │   │   ├── phases/            check, backup, packages, links, system, login, boot, verify
│   │   │   ├── hardware/          detección, energía, wifi, compatibilidad
│   │   │   ├── migrate/           de 1.x a 2.0: copia, nunca mueve
│   │   │   └── progress.rs
│   │   └── tests/                 instalación simulada en una carpeta temporal
│   ├── server/
│   │   ├── src/                   routes/ · store/ · limits.rs · moderation.rs · reports.rs
│   │   ├── migrations/            SQL numerado; parte del esquema de 1.x
│   │   └── tests/                 las mismas pruebas contra el servidor de Python y el de Rust
│   └── xtask/src/                 check, i18n, themes, logos, screenshots, bench, release
│
├── quickshell/                    QML: solo pinta
│   ├── shell.qml                  entrada de la barra y las ventanas
│   ├── lock.qml                   entrada del bloqueo, en otro proceso
│   ├── theme/                     Colors · Metrics · Typography · Motion
│   ├── services/                  Macd (cliente del demonio) · I18n · Popovers · Audio · Wifi · Notifications…
│   ├── utils/                     funciones puras, con pruebas: Units · Month
│   ├── widgets/                   Label, Icon, Card, TextButton, Slider, Switch, ListRow…
│   ├── modules/
│   │   ├── bar/                   Launcher, Workspaces, Media, Clock, Tray, System, Output
│   │   ├── popovers/              PopoverHost y su contenido: Calendar, System, Connections, Media…
│   │   ├── desktop/               sin ventana: NightLight, Timezone
│   │   ├── notifications/  osd/  passwords/
│   │   ├── settings/              SettingsWindow, sus filas y *Page: Desktop, Bar, Displays, Input, Sound,
│   │   │                          Network, Session, About; faltan Lock, Security, Diagnostics, Chat
│   │   ├── wallpapers/  taskmanager/  welcome/  setup/  updater/
│   │   ├── chat/                  Sidebar, Messages, Composer, InfoPanel, AvatarCrop
│   │   └── lock/                  Password, Clock, Notes, Media, Power
│   ├── assets/icons/              SVG de la interfaz
│   └── tests/                     tst_*.qml con qmltestrunner
│
├── i18n/                          un JSON por idioma (12) y grub.jsonl
│
├── config/                        → ~/.config       (ruta fija)
│   ├── hypr/                      Lua: hyprland.lua carga un archivo por tema
│   ├── kitty/  rofi/  fastfetch/  bat/  fish/  nano/  gtk-3.0/  gtk-4.0/  qt6ct/
│   ├── pipewire/  wireplumber/  macdots/
│   └── starship.toml  mimeapps.list  code-flags.conf  comunidad.url
├── shell/                         → ~/.zshrc y ~/.bashrc    (ruta fija)
├── local-share/                   → ~/.local/share  (ruta fija)
├── system/etc/                    → /etc: sysctl, NetworkManager, systemd
├── packages/                      pacman.txt · aur.txt
├── extras/                        grub/ · plymouth/ · sddm/ · pipewire/ · claude/
├── samples/                       fondos de muestra
│
├── deploy/                        Dockerfile · compose*.yaml · .env.example (servidor)
├── web/                           página del proyecto (Vite + React), independiente
├── tests/                         lo que cruza varias piezas: actualizador, zsh, vuelta atrás
└── docs/
    ├── ESTRUCTURA.md  ARQUITECTURA.md  PROTOCOLO.md  INSTALADOR.md  GUIA.md
    ├── PARIDAD.md                 cada función de 1.x y su estado
    ├── decisiones/                una página corta por decisión importante
    └── assets/                    capturas y banner
```

## Reglas

1. **Dependencias en un sentido:** `macd`, `mac`, `install` y `server` usan `proto`, y nunca se
   usan entre sí.
2. **QML no decide:** `modules/` usa `widgets/`, `services/`, `utils/` y `theme/`. Un módulo no importa otro.
   Solo `services/Macd` habla con el demonio.
3. **Un cambio de protocolo** toca `proto`, su JSON en `fixtures/` y las pruebas de ambos lados
   en el mismo commit.
4. **Pruebas:** las unitarias, junto al código; las de un proceso entero, en el `tests/` de su
   crate; las que cruzan piezas, en `tests/`.
5. **Nombres:** código en inglés; documentos y rutas fijas, como ya estaban. QML en `PascalCase`,
   carpetas en minúscula.

## Rutas fijas

Los equipos con 1.x ya apuntan a ellas. Moverlas rompe la actualización:

- `instalar.sh`, `actualizar.sh`, `estado.json`, `config/comunidad.url`.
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
| `shellcheck` | `instalar.sh`, `actualizar.sh` y las pruebas de shell |
