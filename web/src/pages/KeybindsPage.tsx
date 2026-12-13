import { createMemo, createSignal, For, onCleanup, onMount } from "solid-js";
import { Tabs } from "@kobalte/core/tabs";
import gsap from "gsap";

const BINDS: { combo: string; desc: string; group: string }[] = [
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
  { combo: "SUPER + L", desc: "Pantalla de bloqueo", group: "system" },
  { combo: "CTRL + ALT + W", desc: "Selector visual de fondos (awww)", group: "system" },
  { combo: "CTRL + ALT + S / K", desc: "Captura de región / pantalla completa", group: "system" },
  { combo: "CTRL + ALT + ↑ / ↓", desc: "Subir o bajar volumen (±5 %)", group: "system" },
  { combo: "SUPER + Escape", desc: "Menú de energía (rofi-power)", group: "system" },
];

export function KeybindsPage() {
  let rootRef: HTMLDivElement | undefined;
  const [group, setGroup] = createSignal("all");
  const [query, setQuery] = createSignal("");

  onMount(() => {
    if (!rootRef) return;
    const ctx = gsap.context(() => {
      gsap.fromTo(
        "[data-reveal]",
        { y: 14, opacity: 0 },
        { y: 0, opacity: 1, duration: 0.45, stagger: 0.06, ease: "power3.out", clearProps: "transform" },
      );
    }, rootRef);
    onCleanup(() => ctx.revert());
  });

  const filtered = createMemo(() => {
    const q = query().trim().toLowerCase();
    return BINDS.filter((b) => {
      if (group() !== "all" && b.group !== group()) return false;
      if (q && !b.combo.toLowerCase().includes(q) && !b.desc.toLowerCase().includes(q)) return false;
      return true;
    });
  });

  return (
    <div ref={rootRef}>
      <div class="subpage-head" data-reveal>
        <div>
          <div class="hero-meta">macdots / ATAJOS</div>
          <h1>Mapa de teclado</h1>
          <p>Los 21 atajos definidos en <code>config/hypr/hyprland.lua</code>. Filtra por categoría o busca cualquier acción.</p>
        </div>
      </div>

      <div class="keys-toolbar" data-reveal>
        <input
          class="search-input"
          placeholder="Buscar atajo (kitty, flotante, fondo, volumen)..."
          value={query()}
          onInput={(e) => setQuery(e.currentTarget.value)}
        />
        <Tabs value={group()} onChange={setGroup} class="kb-tabs">
          <Tabs.List class="kb-tabs-list">
            <Tabs.Trigger value="all" class="kb-tab-trigger">Todos</Tabs.Trigger>
            <Tabs.Trigger value="apps" class="kb-tab-trigger">Apps</Tabs.Trigger>
            <Tabs.Trigger value="windows" class="kb-tab-trigger">Ventanas</Tabs.Trigger>
            <Tabs.Trigger value="workspaces" class="kb-tab-trigger">Workspaces</Tabs.Trigger>
            <Tabs.Trigger value="system" class="kb-tab-trigger">Sistema</Tabs.Trigger>
            <Tabs.Indicator class="kb-tab-indicator" />
          </Tabs.List>
        </Tabs>
      </div>

      <div class="binds-grid" data-reveal>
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
