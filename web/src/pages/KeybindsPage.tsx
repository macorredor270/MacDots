import { createMemo, createSignal, For } from "solid-js";

type Group = "all" | "apps" | "windows" | "workspaces" | "system";

const BINDS: { combo: string; desc: string; group: Exclude<Group, "all"> }[] = [
  { combo: "SUPER + Return", desc: "Abrir terminal kitty", group: "apps" },
  { combo: "CTRL + ALT + T", desc: "Abrir terminal kitty (alternativo)", group: "apps" },
  { combo: "SUPER + E", desc: "Abrir gestor de archivos Nautilus", group: "apps" },
  { combo: "SUPER + D / ALT + Space", desc: "Lanzador de aplicaciones rofi", group: "apps" },
  { combo: "SUPER + Tab", desc: "Cambiar entre ventanas abiertas (rofi)", group: "apps" },
  { combo: "SUPER + Shift + V", desc: "Historial del portapapeles (cliphist)", group: "apps" },
  { combo: "SUPER + Q", desc: "Cerrar ventana activa", group: "windows" },
  { combo: "SUPER + F", desc: "Alternar pantalla completa", group: "windows" },
  { combo: "SUPER + V", desc: "Alternar modo flotante", group: "windows" },
  { combo: "SUPER + P / J", desc: "Modo pseudo / alternar split dwindle", group: "windows" },
  { combo: "SUPER + Flechas", desc: "Mover el foco entre ventanas", group: "windows" },
  { combo: "SUPER + Shift + Flechas", desc: "Intercambiar posición de ventanas", group: "windows" },
  { combo: "SUPER + Botón Izq / Der", desc: "Arrastrar o redimensionar con ratón", group: "windows" },
  { combo: "SUPER + 1..0", desc: "Cambiar al workspace 1–10 (slide)", group: "workspaces" },
  { combo: "SUPER + Shift + 1..0", desc: "Mover ventana activa al workspace 1–10", group: "workspaces" },
  { combo: "SUPER + Rueda ratón", desc: "Cambiar al workspace anterior / siguiente", group: "workspaces" },
  { combo: "SUPER + L", desc: "Pantalla de bloqueo TypeTest", group: "system" },
  { combo: "CTRL + ALT + W", desc: "Selector visual de fondos (awww)", group: "system" },
  { combo: "CTRL + ALT + S / K", desc: "Captura de región / pantalla completa", group: "system" },
  { combo: "CTRL + ALT + ↑ / ↓", desc: "Subir o bajar volumen (±5 %)", group: "system" },
  { combo: "SUPER + Escape", desc: "Menú de energía (rofi-power)", group: "system" },
];

export function KeybindsPage() {
  const [group, setGroup] = createSignal<Group>("all");
  const [query, setQuery] = createSignal("");

  const filtered = createMemo(() => {
    const q = query().trim().toLowerCase();
    return BINDS.filter((b) => {
      if (group() !== "all" && b.group !== group()) return false;
      if (q && !b.combo.toLowerCase().includes(q) && !b.desc.toLowerCase().includes(q)) return false;
      return true;
    });
  });

  return (
    <div class="page-enter">
      <div class="subpage-head">
        <div>
          <div class="hero-meta">03 / ATAJOS</div>
          <h1>Mapa de teclado</h1>
          <p>Todos los atajos definidos en <code>config/hypr/hyprland.lua</code>. Filtra por categoría o busca cualquier acción.</p>
        </div>
      </div>

      <div class="keys-toolbar">
        <input
          class="search-input"
          placeholder="Buscar atajo (ej. kitty, flotante, fondo, volumen)..."
          value={query()}
          onInput={(e) => setQuery(e.currentTarget.value)}
        />
        <div class="stage-tabs">
          <button class="stage-tab" classList={{ active: group() === "all" }} onClick={() => setGroup("all")}>Todos</button>
          <button class="stage-tab" classList={{ active: group() === "apps" }} onClick={() => setGroup("apps")}>Apps</button>
          <button class="stage-tab" classList={{ active: group() === "windows" }} onClick={() => setGroup("windows")}>Ventanas</button>
          <button class="stage-tab" classList={{ active: group() === "workspaces" }} onClick={() => setGroup("workspaces")}>Workspaces</button>
          <button class="stage-tab" classList={{ active: group() === "system" }} onClick={() => setGroup("system")}>Sistema</button>
        </div>
      </div>

      <div class="binds-grid">
        <For each={filtered()}>
          {(b) => (
            <div class="bind-item">
              <kbd>{b.combo}</kbd>
              <span>{b.desc}</span>
            </div>
          )}
        </For>
      </div>
    </div>
  );
}
