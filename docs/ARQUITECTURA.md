# Arquitectura de MacDots

## Visión general

MacDots separa la capa de presentación (TypeScript + GTK4 en AGS v3) del trabajo de sistema en tiempo real (Rust), evitando sondeos costosos desde JavaScript y manteniendo un consumo mínimo de RAM y CPU.

```text
Hyprland IPC + PipeWire (pactl) + /proc + /sys
                     │
                     ▼
         crates/shell-core (Rust)      ~10 MB RSS · JSON por stdout solo al cambiar
                     │
                     ▼
        src/services/state.ts (AGS)    Señales reactivas gnim + coalescing
         ┌───────────┼───────────┬─────────────┐
         ▼           ▼           ▼             ▼
      Bar.tsx   Popovers.tsx  LockScreen.tsx  Fondos.tsx
```

---

## Capas principales

### 1. Interfaz TypeScript (`app.tsx`, `src/`, `style.css`)
- **`src/shell/bar/Bar.tsx`**: tres islas flotantes (`typetest-bar`) alineadas al `gaps_out` de Hyprland (8 px). Indicador de escritorios 1–5 + extras dinámicos 6–10, chip multimedia plegable, reloj/fecha centrado y métricas tabulares (CPU, temperatura, RAM, volumen y red).
- **`src/shell/popovers/Popovers.tsx`**: popovers de calendario, sistema, audio/Wi-Fi/Bluetooth, reproductor multimedia (MPRIS) y mapa de escritorios 1–10. Un solo popover abierto a la vez con transición suave y cierre rápido.
- **`src/shell/lockscreen/LockScreen.tsx`**: pantalla de bloqueo nativa sobre `gtk4-layer-shell` (`Layer.OVERLAY`) con fondo pre-desenfocado (`scripts/blur_lock_wall.py`), autenticación PAM vía `scripts/check_pass.py`, fallback a `hyprlock` y soporte multi-monitor.
- **`src/apps/fondos/Fondos.tsx`**: selector de fondos con escaneo progresivo (`scripts/scan_walls.py`), rejilla 16:10 de 3 columnas, liberación total de texturas GTK al cerrar y diálogo de carpetas vía `env GTK_USE_PORTAL=0 zenity`.
- **`src/services/`**: `state.ts` (conexión persistente a `shell-core` y reloj exacto al cambio de minuto), `media.ts` (polling adaptativo de `playerctl` + tick local de posición) y `network.ts` (`nmcli` y `bluetoothctl`).

### 2. Workspace Rust (`crates/`)
- **`crates/shell-core`**: daemon compilado en `target/release/shell-core`. Escucha eventos de Hyprland (socket2) y `pactl subscribe` sin hacer fork en el tick de 1 Hz de `/proc` y `/sys`; deduplica snapshots antes de emitir JSON.
- **`crates/mac`**: binario único instalado en `~/.local/bin/mac` con enlaces simbólicos para:
  - `fondo` (gestión de wallpapers con `awww`/`swaybg`, `fondo abrir` delega en `ags request -i typetest toggle-fondos`)
  - `screenshot` (`grim` + `slurp` + `wl-copy`)
  - `rofi-clipboard` (`cliphist` + `rofi` + `wl-copy`)
  - `fmt-code` y `claude-sessions`
- **`crates/instalador`**: instalador completo para Arch/CachyOS.

### 3. Configuración y sistema (`config/`, `shell/`, `system/`)
- **`config/`**: enlazado a `~/.config/` (`hypr/hyprland.lua`, `hypr/hyprlock.conf`, `hypr/hypridle.conf`, `kitty/`, `rofi/`, `mako/`, `fastfetch/`, `starship.toml`, `gtk-3.0/`, `gtk-4.0/`, `pipewire/`, `bat/`, `nano/`).
- **`extras/`**: configuración custom de **Claude Code** (`extras/claude/` → `~/.claude/`: `settings.json`, `CLAUDE.md`, `agents/`, `commands/`, `skills/`, `themes/`, `hooks/`, `scripts/`) y ecualización PipeWire (`extras/pipewire/`).
- **`shell/`**: `.zshrc` y `.bashrc` enlazados a `~/`.
- **`system/etc/`**: únicamente configuraciones genéricas seguras (`sysctl.d/99-rendimiento.conf`, `NetworkManager/conf.d/99-wifi-rendimiento.conf`, `systemd/system/max-performance.service`, `systemd/system/scx-sched.service`). Los ajustes específicos de hardware (módulos NVIDIA, opciones `modprobe.d` de Wi-Fi, monitores `equipo.lua`) se generan dinámicamente en tiempo de instalación.
