import { For } from "solid-js";

export interface GalleryWindowProps {
  onSelectWallpaper: (url: string) => void;
  onLightbox: (url: string) => void;
}

const ITEMS = [
  {
    title: "Escritorio limpio · Lago alpino",
    subtitle: "TypeTest 3-pill bar · 1920×1080@75Hz",
    src: "/assets/shot-desktop.jpg",
    wallpaper: "/assets/wallpaper-lake.png",
  },
  {
    title: "Kitty + Fastfetch · Liquid Glass",
    subtitle: "CachyOS · Hyprland 0.57.2 · RTX 3050",
    src: "/assets/shot-terminal.jpg",
    wallpaper: "/assets/shot-desktop.jpg",
  },
];

export function GalleryWindow(props: GalleryWindowProps) {
  return (
    <div style={{ display: "grid", "grid-template-columns": "repeat(auto-fit, minmax(220px, 1fr))", gap: "12px" }}>
      <For each={ITEMS}>
        {(item) => (
          <div class="lab-card" style={{ padding: "8px" }}>
            <img
              src={item.src}
              alt={item.title}
              onClick={() => props.onLightbox(item.src)}
              style={{
                width: "100%",
                "border-radius": "7px",
                "aspect-ratio": "16 / 9",
                "object-fit": "cover",
                cursor: "zoom-in",
              }}
            />
            <div style={{ "font-size": "12px", "font-weight": 600 }}>{item.title}</div>
            <div style={{ "font-size": "11px", color: "var(--text-muted)" }}>{item.subtitle}</div>
            <div style={{ display: "flex", gap: "6px", "margin-top": "4px" }}>
              <button class="dock-btn primary" onClick={() => props.onLightbox(item.src)}>
                Ampliar
              </button>
              <button class="dock-btn" onClick={() => props.onSelectWallpaper(item.wallpaper)}>
                Usar fondo
              </button>
            </div>
          </div>
        )}
      </For>
    </div>
  );
}
