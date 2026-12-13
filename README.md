# TypeTest

Entorno de escritorio completo para **Arch Linux / CachyOS + Hyprland**, construido sobre **AGS v3 + GTK4 (TypeScript)** y un **workspace Rust** optimizado para baja latencia y consumo mínimo de memoria.

Dirección visual: **Vercel Geist + Apple Liquid Glass** — paleta monocroma oscura (`#0C0C0E`, `#EDEDED`, bordes al 8–14 %), tipografía tabular (`Geist` / `Inter` + `JetBrainsMono Nerd Font`) y cero elementos decorativos redundantes.

---

## Instalación rápida

El lanzador `install.sh` es **POSIX `sh` puro**: funciona desde **bash, zsh, fish, dash, TTY pura (`tty1–tty6`) y shells de emergencia**. Si falta Rust/Cargo en un Arch recién instalado, lo instala automáticamente con `pacman` antes de compilar el instalador.

```sh
./install.sh                  # Instalación completa interactiva
./install.sh --simular        # Dry-run: muestra todo sin modificar nada
./install.sh --si             # Modo desatendido (ideal para TTY o scripts)
./install.sh --solo=enlaces   # Ejecuta únicamente una fase concreta
```

Consulta [docs/INSTALADOR.md](docs/INSTALADOR.md) para ver todas las opciones, compatibilidad con NVIDIA/CachyOS, uso en chroot/emergencia y restauración de copias de seguridad.

---

## Estructura del proyecto

```text
TypeTest/
├── README.md                 # Esta guía
├── install.sh                # Bootstrapper POSIX (sh/bash/zsh/fish/TTY)
├── Cargo.toml                # Workspace Rust unificado
├── package.json              # Dependencias TypeScript / AGS
├── app.tsx                   # Punto de entrada de la shell AGS v3
├── style.css                 # Tokens de diseño y estilos GTK4
├── assets/                   # Iconos SVG monocromos
├── src/                      # Interfaz TypeScript modular
│   ├── bar/                  # Barra superior de 3 islas flotantes
│   ├── popovers/             # Calendario, sistema, audio/red, multimedia y escritorios
│   ├── lockscreen/           # Pantalla de bloqueo con wallpaper desenfocado
│   ├── fondos/               # Selector de fondos de pantalla (rejilla 3x16:10)
│   └── services/             # Estado reactivo, MPRIS/media y NetworkManager/Bluetooth
├── crates/                   # Workspace Rust
│   ├── shell-core/           # Daemon ligero (~10 MB RAM): Hyprland + PipeWire + sysfs
│   ├── mac/                  # CLI unificada: fondo, screenshot, rofi-clipboard, fmt-code
│   └── instalador/           # Instalador robusto para Arch / CachyOS
├── config/                   # Dotfiles enlazados a ~/.config/ (Hyprland, Kitty, Rofi, Mako…)
├── extras/                   # Configuración custom de Claude Code (~/.claude) y PipeWire EQ
├── shell/                    # .zshrc y .bashrc
├── system/                   # Plantillas genéricas para /etc/ (sysctl, NetworkManager, systemd)
├── packages/                 # Listas de paquetes pacman y AUR
├── scripts/                  # Helpers Python (blur_lock_wall, scan_walls, check_pass)
├── tests/                    # Tests de scripts Python
└── docs/                     # Documentación técnica (arquitectura, instalador, auditoría)
```

---

## Desarrollo y verificación

```sh
# Rust (formato, tests, clippy estricto y compilación release)
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo build --release --workspace

# TypeScript (0 errores en app.tsx y src/)
npx -y -p typescript tsc --noEmit --skipLibCheck -p tsconfig.json

# Python
python3 -m unittest discover -s tests

# Relanzar la shell en vivo
ags quit -i typetest 2>/dev/null || true
setsid ags run "$PWD/app.tsx" > ~/.local/state/typetest/shell.log 2>&1 < /dev/null &
```

Más detalles técnicos en [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md).
