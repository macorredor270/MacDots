import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { TopBar } from "./components/TopBar";
import { KittyWindow } from "./components/KittyWindow";
import { AnimationLab, type AnimConfig } from "./components/AnimationLab";
import { GalleryWindow } from "./components/GalleryWindow";
import { computeDwindle, initDwindleEngine } from "./engine/dwindle";

type AppKind = "kitty" | "lab" | "gallery";

interface WinItem {
  id: number;
  ws: number;
  kind: AppKind;
  title: string;
  closing?: boolean;
}

const ROFI_ENTRIES: { kind: AppKind; name: string; desc: string; shortcut: string }[] = [
  { kind: "kitty", name: "Kitty Terminal", desc: "fastfetch + shell interactiva", shortcut: "Alt+Enter" },
  { kind: "lab", name: "Animation Lab", desc: "curva fluid, blur y hyprland.lua en vivo", shortcut: "hyprctl" },
  { kind: "gallery", name: "Capturas & Fondos", desc: "capturas reales de CachyOS + TypeTest", shortcut: "fondos" },
];

export default function App() {
  let viewportRef: HTMLDivElement | undefined;
  let nextId = 4;

  const [engineBackend, setEngineBackend] = createSignal<"wasm" | "ts">("ts");
  const [activeWs, setActiveWs] = createSignal(1);
  const [slideDir, setSlideDir] = createSignal<"left" | "right" | null>(null);
  const [wallpaper, setWallpaper] = createSignal("/assets/wallpaper-lake.png");
  const [rofiOpen, setRofiOpen] = createSignal(false);
  const [rofiQuery, setRofiQuery] = createSignal("");
  const [lightbox, setLightbox] = createSignal<string | null>(null);
  const [viewportSize, setViewportSize] = createSignal({ w: 1280, h: 680 });

  const [animCfg, setAnimCfg] = createSignal<AnimConfig>({
    speed: 3.0,
    blur: 18,
    gapsIn: 8,
    x1: 0.16,
    x2: 0.3,
  });

  const [windows, setWindows] = createSignal<WinItem[]>([
    { id: 1, ws: 1, kind: "kitty", title: "m1ke@cachyos:~" },
    { id: 2, ws: 2, kind: "lab", title: "hyprland.lua — Animation Lab" },
    { id: 3, ws: 2, kind: "gallery", title: "TypeTest — Capturas reales" },
  ]);
  const [activeWinId, setActiveWinId] = createSignal<number | null>(1);

  // Sincroniza los sliders del laboratorio con las CSS custom properties reales
  createEffect(() => {
    const c = animCfg();
    const root = document.documentElement.style;
    root.setProperty("--fluid-bezier", `cubic-bezier(${c.x1}, 1, ${c.x2}, 1)`);
    root.setProperty("--anim-win-in", `${Math.round(c.speed * 100)}ms`);
    root.setProperty("--anim-win-out", `${Math.round(Math.max(120, (c.speed - 0.5) * 100))}ms`);
    root.setProperty("--anim-win-move", `${Math.round(c.speed * 100)}ms`);
    root.setProperty("--anim-ws-slide", `${Math.round((c.speed + 0.2) * 100)}ms`);
    root.setProperty("--glass-blur", `${c.blur}px`);
  });

  const measure = () => {
    if (!viewportRef) return;
    setViewportSize({ w: viewportRef.clientWidth, h: viewportRef.clientHeight });
  };

  onMount(() => {
    initDwindleEngine().then(setEngineBackend);
    measure();
    const ro = new ResizeObserver(measure);
    if (viewportRef) ro.observe(viewportRef);

    const onKey = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const typing = target?.tagName === "INPUT" || target?.tagName === "TEXTAREA";

      if (e.key === "Escape") {
        setRofiOpen(false);
        setLightbox(null);
        return;
      }
      if (e.altKey && e.code === "Space") {
        e.preventDefault();
        setRofiOpen((o) => !o);
        setRofiQuery("");
        return;
      }
      if (e.altKey && e.key === "Enter") {
        e.preventDefault();
        spawnWindow("kitty");
        return;
      }
      if (typing) return;

      if (e.key >= "1" && e.key <= "5") {
        switchWorkspace(Number(e.key));
      } else if (e.key.toLowerCase() === "q" && activeWinId() !== null) {
        closeWindow(activeWinId()!);
      }
    };

    window.addEventListener("keydown", onKey);
    onCleanup(() => {
      ro.disconnect();
      window.removeEventListener("keydown", onKey);
    });
  });

  const switchWorkspace = (ws: number) => {
    if (ws === activeWs()) return;
    setSlideDir(ws > activeWs() ? "left" : "right");
    setActiveWs(ws);
    const wsWins = windows().filter((w) => w.ws === ws && !w.closing);
    setActiveWinId(wsWins[0]?.id ?? null);
    setTimeout(() => setSlideDir(null), Math.round((animCfg().speed + 0.3) * 100));
  };

  const spawnWindow = (kind: AppKind) => {
    const id = nextId++;
    const titles: Record<AppKind, string> = {
      kitty: "m1ke@cachyos:~",
      lab: "hyprland.lua — Animation Lab",
      gallery: "TypeTest — Capturas reales",
    };
    setWindows((prev) => [...prev, { id, ws: activeWs(), kind, title: titles[kind] }]);
    setActiveWinId(id);
    setRofiOpen(false);
  };

  const closeWindow = (id: number) => {
    setWindows((prev) => prev.map((w) => (w.id === id ? { ...w, closing: true } : w)));
    const dur = Math.round(Math.max(120, (animCfg().speed - 0.5) * 100));
    setTimeout(() => {
      setWindows((prev) => prev.filter((w) => w.id !== id));
      if (activeWinId() === id) {
        const rem = windows().filter((w) => w.ws === activeWs() && !w.closing);
        setActiveWinId(rem[rem.length - 1]?.id ?? null);
      }
    }, dur);
  };

  const visibleWindows = createMemo(() => windows().filter((w) => w.ws === activeWs()));
  const occupiedWs = createMemo(() => new Set(windows().filter((w) => !w.closing).map((w) => w.ws)));

  const rects = createMemo(() => {
    const list = visibleWindows();
    const { w, h } = viewportSize();
    return computeDwindle(list.length, w, h, 8, animCfg().gapsIn);
  });

  const filteredRofi = createMemo(() => {
    const q = rofiQuery().trim().toLowerCase();
    if (!q) return ROFI_ENTRIES;
    return ROFI_ENTRIES.filter(
      (i) => i.name.toLowerCase().includes(q) || i.desc.toLowerCase().includes(q),
    );
  });

  return (
    <>
      <section class="desktop-stage" aria-label="Simulador interactivo TypeTest Hyprland">
        <div
          class="wallpaper-layer"
          classList={{ dimmed: rofiOpen() }}
          style={{ "background-image": `url(${wallpaper()})` }}
        />

        <TopBar
          activeWs={activeWs()}
          occupiedWs={occupiedWs()}
          onSelectWs={switchWorkspace}
          onOpenRofi={() => {
            setRofiOpen((o) => !o);
            setRofiQuery("");
          }}
        />

        <div class="workspace-viewport" ref={viewportRef}>
          <div
            class="workspace-track"
            classList={{
              "slide-left": slideDir() === "left",
              "slide-right": slideDir() === "right",
            }}
          >
            <For each={visibleWindows()}>
              {(win, idx) => {
                const rect = () => rects()[idx()] ?? { x: 8, y: 8, w: 600, h: 400 };
                return (
                  <article
                    class="hypr-win"
                    classList={{ active: activeWinId() === win.id, closing: !!win.closing }}
                    style={{
                      left: `${rect().x}px`,
                      top: `${rect().y}px`,
                      width: `${rect().w}px`,
                      height: `${rect().h}px`,
                    }}
                    onMouseDown={() => setActiveWinId(win.id)}
                  >
                    <div class="win-header">
                      <span class="win-title">{win.title}</span>
                      <div class="win-actions">
                        <button
                          class="win-close"
                          title="Cerrar (Q)"
                          onClick={(e) => {
                            e.stopPropagation();
                            closeWindow(win.id);
                          }}
                        >
                          ✕
                        </button>
                      </div>
                    </div>

                    <div class="win-body">
                      <Show when={win.kind === "kitty"}>
                        <KittyWindow onSpawnApp={spawnWindow} engineBackend={engineBackend} />
                      </Show>
                      <Show when={win.kind === "lab"}>
                        <AnimationLab
                          config={animCfg}
                          onChange={(patch) => setAnimCfg((c) => ({ ...c, ...patch }))}
                          engineBackend={engineBackend}
                        />
                      </Show>
                      <Show when={win.kind === "gallery"}>
                        <GalleryWindow
                          onSelectWallpaper={(url) => setWallpaper(url)}
                          onLightbox={(url) => setLightbox(url)}
                        />
                      </Show>
                    </div>
                  </article>
                );
              }}
            </For>
          </div>
        </div>

        <nav class="sim-dock" aria-label="Acciones del simulador">
          <button class="dock-btn primary" onClick={() => spawnWindow("kitty")}>
            + Kitty <kbd>Alt+↵</kbd>
          </button>
          <button class="dock-btn" onClick={() => spawnWindow("lab")}>
            ✦ Animation Lab
          </button>
          <button class="dock-btn" onClick={() => spawnWindow("gallery")}>
            ▣ Capturas
          </button>
          <button
            class="dock-btn"
            onClick={() => {
              setRofiOpen(true);
              setRofiQuery("");
            }}
          >
            ⌕ Rofi <kbd>Alt+Space</kbd>
          </button>
          <a class="dock-btn" href="#showcase" style={{ "text-decoration": "none" }}>
            ↓ Dotfiles
          </a>
        </nav>

        <Show when={rofiOpen()}>
          <div class="rofi-backdrop" onClick={() => setRofiOpen(false)}>
            <div class="rofi-box" onClick={(e) => e.stopPropagation()}>
              <input
                class="rofi-input"
                autofocus
                placeholder="rofi -show drun (kitty, lab, capturas)..."
                value={rofiQuery()}
                onInput={(e) => setRofiQuery(e.currentTarget.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && filteredRofi()[0]) {
                    spawnWindow(filteredRofi()[0].kind);
                  }
                }}
              />
              <div class="rofi-list">
                <For each={filteredRofi()}>
                  {(entry, i) => (
                    <button
                      class="rofi-item"
                      classList={{ selected: i() === 0 }}
                      onClick={() => spawnWindow(entry.kind)}
                    >
                      <span>
                        <strong>{entry.name}</strong> · <small>{entry.desc}</small>
                      </span>
                      <small>{entry.shortcut}</small>
                    </button>
                  )}
                </For>
              </div>
            </div>
          </div>
        </Show>
      </section>

      <main id="showcase" class="showcase">
        <div class="section-head">
          <div>
            <div class="eyebrow">CachyOS · Hyprland 0.57 Lua · TypeTest Shell</div>
            <h2>Liquid Glass a 75 Hz sin compromisos</h2>
            <p>
              Monorepo unificado con configuración declarativa en Lua, shell propia en TypeScript/AGS,
              utilidades e instalador en Rust y esta web interactiva construida con SolidJS, SCSS y
              motor Dwindle compilable a Rust/WASM.
            </p>
          </div>
          <div class="badge-row">
            <span class="tech-badge ok">SolidJS · 0 VDOM</span>
            <span class="tech-badge">TypeScript</span>
            <span class="tech-badge">SCSS + CSS</span>
            <span class="tech-badge">Rust / WASM</span>
          </div>
        </div>

        <div class="shots-grid">
          <figure class="shot-card" onClick={() => setLightbox("/assets/shot-desktop.jpg")}>
            <img src="/assets/shot-desktop.jpg" alt="Escritorio limpio TypeTest sobre lago alpino" loading="lazy" />
            <figcaption>
              <strong>Escritorio · TypeTest 3-Pill Bar</strong>
              <span>1920×1080 @ 74.97 Hz</span>
            </figcaption>
          </figure>

          <figure class="shot-card" onClick={() => setLightbox("/assets/shot-terminal.jpg")}>
            <img src="/assets/shot-terminal.jpg" alt="Terminal Kitty con fastfetch en CachyOS" loading="lazy" />
            <figcaption>
              <strong>Kitty + Fastfetch · Liquid Glass</strong>
              <span>Hyprland 0.57.2 · RTX 3050</span>
            </figcaption>
          </figure>
        </div>

        <div class="stack-grid">
          <div class="stack-card">
            <div class="tag">01 / ANIMACIONES</div>
            <h3>Curva Fluid (0.16, 1, 0.3, 1)</h3>
            <p>
              Calibrada para 75 Hz con <code>windowsMove</code>, <code>popin 88%</code> y{" "}
              <code>new_render_scheduling = true</code> sin stuttering de cursor en NVIDIA.
            </p>
          </div>
          <div class="stack-card">
            <div class="tag">02 / SHELL</div>
            <h3>TypeTest AGS + Liquid Glass</h3>
            <p>
              Barra de tres píldoras flotantes con blur real por namespace, popovers reactivos y
              control de medios, audio y fondos.
            </p>
          </div>
          <div class="stack-card">
            <div class="tag">03 / RUST WORKSPACE</div>
            <h3>Instalador, Mac &amp; Core</h3>
            <p>
              Crates nativos en <code>crates/</code> para despliegue automatizado y motor Dwindle en{" "}
              <code>web/rust-engine</code> listo para <code>wasm32</code>.
            </p>
          </div>
          <div class="stack-card">
            <div class="tag">04 / RENDIMIENTO</div>
            <h3>CachyOS + scx_lavd</h3>
            <p>
              Kernel 7.3.8-cachyos, planificador <code>sched_ext</code> LAVD y blur de 2 pasadas
              para mantener fluidez total con la GPU en reposo.
            </p>
          </div>
        </div>
      </main>

      <Show when={lightbox()}>
        {(url) => (
          <div class="lightbox" onClick={() => setLightbox(null)}>
            <img src={url()} alt="Captura ampliada" />
          </div>
        )}
      </Show>
    </>
  );
}
