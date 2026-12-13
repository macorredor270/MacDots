import { createMemo, createSignal, For } from "solid-js";

export interface FondosModalProps {
  current: () => string;
  onSelect: (url: string) => void;
  onClose: () => void;
}

const WALLS = [
  { name: "blue-waves.jpg", root: "abstract", url: "/assets/wallpaper-waves.jpg" },
  { name: "alpine-lake.png", root: "paisaje", url: "/assets/wallpaper-lake.png" },
  { name: "desk-lake.jpg", root: "paisaje", url: "/assets/shot-desktop.jpg" },
];

export function FondosModal(props: FondosModalProps) {
  const [query, setQuery] = createSignal("");
  const [root, setRoot] = createSignal<"ALL" | "abstract" | "paisaje">("ALL");

  const filtered = createMemo(() => {
    const q = query().trim().toLowerCase();
    return WALLS.filter((w) => {
      if (root() !== "ALL" && w.root !== root()) return false;
      if (q && !w.name.toLowerCase().includes(q)) return false;
      return true;
    });
  });

  return (
    <div class="fondos-backdrop" onClick={props.onClose}>
      <div class="fondos-panel" onClick={(e) => e.stopPropagation()}>
        <div class="pop-header" style={{ "margin-bottom": 0 }}>
          <h4>Fondos</h4>
          <button class="pop-badge" onClick={props.onClose}>
            Esc
          </button>
        </div>

        <div class="fondos-toolbar">
          <input
            autofocus
            placeholder="Buscar fondo..."
            value={query()}
            onInput={(e) => setQuery(e.currentTarget.value)}
          />
          <div style={{ display: "flex", gap: "6px" }}>
            <button class="dock-btn" classList={{ primary: root() === "ALL" }} onClick={() => setRoot("ALL")}>
              Todos
            </button>
            <button class="dock-btn" classList={{ primary: root() === "abstract" }} onClick={() => setRoot("abstract")}>
              Abstract
            </button>
            <button class="dock-btn" classList={{ primary: root() === "paisaje" }} onClick={() => setRoot("paisaje")}>
              Paisaje
            </button>
          </div>
        </div>

        <div class="fondos-grid">
          <For each={filtered()}>
            {(w) => (
              <div
                class="fondo-card"
                classList={{ selected: props.current() === w.url }}
                onClick={() => props.onSelect(w.url)}
              >
                <img src={w.url} alt={w.name} />
                <div class="fondo-name">
                  <span>{w.name}</span>
                  <span>{props.current() === w.url ? "●" : ""}</span>
                </div>
              </div>
            )}
          </For>
        </div>
      </div>
    </div>
  );
}
