import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { createStore, produce } from "solid-js/store";
import { TopBar } from "./TopBar";
import { KittyWindow } from "./KittyWindow";
import { BtopWindow } from "./BtopWindow";
import { LockScreen } from "./LockScreen";
import { FondosModal } from "./FondosModal";
import { computeDwindle, initDwindleEngine } from "../engine/dwindle";
import { getBlurredWallpaper } from "../engine/blurCache";
import { createShellTelemetry } from "../services/shellState";

type AppKind = "kitty" | "btop";

interface WinItem {
  id: number;
  ws: number;
  kind: AppKind;
  floating: boolean;
  fullscreen: boolean;
  fx: number;
  fy: number;
  fw: number;
  fh: number;
  closing: boolean;
}

export interface DesktopSimulatorProps {
  onExit: () => void;
}

const ROFI_ENTRIES: { kind: AppKind | "fondos" | "lock"; name: string; desc: string; shortcut: string }[] = [
  { kind: "kitty", name: "kitty", desc: "Terminal", shortcut: "Alt+Enter" },
  { kind: "btop", name: "btop++", desc: "Monitor del sistema", shortcut: "btop" },
  { kind: "fondos", name: "Fondos", desc: "Selector de fondos", shortcut: "Ctrl+Alt+W" },
  { kind: "lock", name: "Bloquear", desc: "Pantalla de bloqueo", shortcut: "Alt+L" },
];

const mkWin = (id: number, ws: number, kind: AppKind): WinItem => ({
  id, ws, kind, floating: false, fullscreen: false, fx: 160, fy: 90, fw: 760, fh: 480, closing: false,
});

export function DesktopSimulator(props: DesktopSimulatorProps) {
  let viewportRef: HTMLDivElement | undefined;
  let nextId = 4;

  const telemetry = createShellTelemetry();
  const [activeWs, setActiveWs] = createSignal(1);
  const [slideDir, setSlideDir] = createSignal<"left" | "right" | null>(null);
  const [wallpaper, setWallpaper] = createSignal("/assets/wallpaper-waves.jpg");
  const [blurredWall, setBlurredWall] = createSignal("/assets/wallpaper-waves.jpg");

  const applyWallpaper = (url: string) => {
    setWallpaper(url);
    getBlurredWallpaper(url).then(setBlurredWall);
  };
  const [rofiOpen, setRofiOpen] = createSignal(false);
  const [rofiQuery, setRofiQuery] = createSignal("");
  const [fondosOpen, setFondosOpen] = createSignal(false);
  const [locked, setLocked] = createSignal(false);
  const [vp, setVp] = createSignal({ w: window.innerWidth, h: window.innerHeight - 42 });
  const [ctxMenu, setCtxMenu] = createSignal<{ x: number; y: number } | null>(null);
  const [draggingId, setDraggingId] = createSignal<number | null>(null);

  // Store con referencias estables: mover/redimensionar NO re-monta el DOM
  const [wins, setWins] = createStore<WinItem[]>([
    mkWin(1, 1, "kitty"),
    mkWin(2, 2, "btop"),
    mkWin(3, 2, "kitty"),
  ]);
  const [activeWinId, setActiveWinId] = createSignal<number | null>(1);

  const idx = (id: number) => wins.findIndex((w) => w.id === id);

  const measure = () => {
    if (viewportRef) setVp({ w: viewportRef.clientWidth, h: viewportRef.clientHeight });
  };

  const switchWorkspace = (ws: number) => {
    if (ws === activeWs()) return;
    setSlideDir(ws > activeWs() ? "left" : "right");
    setActiveWs(ws);
    const first = wins.find((w) => w.ws === ws && !w.closing);
    setActiveWinId(first?.id ?? null);
    setTimeout(() => setSlideDir(null), 290);
  };

  const spawnWindow = (kind: AppKind) => {
    const id = nextId++;
    setWins(wins.length, mkWin(id, activeWs(), kind));
    setActiveWinId(id);
    setRofiOpen(false);
    setCtxMenu(null);
  };

  const closeWindow = (id: number) => {
    const i = idx(id);
    if (i < 0) return;
    setWins(i, "closing", true);
    setTimeout(() => {
      setWins((list) => list.filter((w) => w.id !== id));
      if (activeWinId() === id) {
        const rem = wins.filter((w) => w.ws === activeWs() && !w.closing);
        setActiveWinId(rem[rem.length - 1]?.id ?? null);
      }
    }, 200);
  };

  const toggleFloat = (id: number) => {
    const i = idx(id);
    if (i < 0) return;
    const { w, h } = vp();
    setWins(i, produce((win) => {
      win.floating = !win.floating;
      win.fullscreen = false;
      if (win.floating) {
        win.fw = Math.round(w * 0.6);
        win.fh = Math.round(h * 0.66);
        win.fx = Math.round((w - win.fw) / 2);
        win.fy = Math.round((h - win.fh) / 2);
      }
    }));
  };

  const toggleFullscreen = (id: number) => {
    const i = idx(id);
    if (i >= 0) setWins(i, "fullscreen", (f) => !f);
  };

  /** Arrastre a la frecuencia nativa del monitor: 1 escritura por frame vía rAF */
  const trackPointer = (
    e: PointerEvent,
    onFrame: (dx: number, dy: number) => void,
    id: number,
  ) => {
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture?.(e.pointerId);
    setDraggingId(id);
    const sx = e.clientX;
    const sy = e.clientY;
    let lx = sx;
    let ly = sy;
    let raf = 0;

    const move = (ev: PointerEvent) => {
      lx = ev.clientX;
      ly = ev.clientY;
      if (!raf) {
        raf = requestAnimationFrame(() => {
          raf = 0;
          onFrame(lx - sx, ly - sy);
        });
      }
    };
    const up = () => {
      if (raf) cancelAnimationFrame(raf);
      onFrame(lx - sx, ly - sy);
      setDraggingId(null);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  const startDrag = (win: WinItem, e: PointerEvent) => {
    if (e.button !== 0) return;
    if (!win.floating && !e.altKey && !e.metaKey) return;
    e.preventDefault();
    if (!win.floating) toggleFloat(win.id);
    const i = idx(win.id);
    const ox = wins[i].fx;
    const oy = wins[i].fy;
    trackPointer(e, (dx, dy) => {
      const j = idx(win.id);
      if (j < 0) return;
      setWins(j, produce((w) => {
        w.fx = ox + dx;
        w.fy = Math.max(0, oy + dy);
      }));
    }, win.id);
  };

  const startResize = (win: WinItem, e: PointerEvent) => {
    e.preventDefault();
    e.stopPropagation();
    const ow = win.fw;
    const oh = win.fh;
    trackPointer(e, (dx, dy) => {
      const j = idx(win.id);
      if (j < 0) return;
      setWins(j, produce((w) => {
        w.fw = Math.max(320, ow + dx);
        w.fh = Math.max(220, oh + dy);
      }));
    }, win.id);
  };

  const launchRofiEntry = (kind: AppKind | "fondos" | "lock") => {
    setRofiOpen(false);
    setCtxMenu(null);
    if (kind === "fondos") setFondosOpen(true);
    else if (kind === "lock") setLocked(true);
    else spawnWindow(kind);
  };

  onMount(() => {
    const stopTelemetry = telemetry.start();
    initDwindleEngine();
    getBlurredWallpaper(wallpaper()).then(setBlurredWall);
    measure();
    const ro = new ResizeObserver(measure);
    if (viewportRef) ro.observe(viewportRef);
    document.body.style.overflow = "hidden";

    const onKey = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement | null;
      const typing = t?.tagName === "INPUT" || t?.tagName === "TEXTAREA";

      if (e.key === "Escape") {
        if (rofiOpen() || fondosOpen() || ctxMenu()) {
          setRofiOpen(false);
          setFondosOpen(false);
          setCtxMenu(null);
        } else if (!locked()) {
          props.onExit();
        }
        return;
      }
      if (locked()) return;

      const mod = e.altKey || e.metaKey;
      const k = e.key.toLowerCase();
      const aw = activeWinId();

      if (mod && e.code === "Space") { e.preventDefault(); setRofiOpen((o) => !o); setRofiQuery(""); return; }
      if (mod && e.key === "Enter") { e.preventDefault(); spawnWindow("kitty"); return; }
      if (mod && k === "q" && aw !== null) { e.preventDefault(); closeWindow(aw); return; }
      if (mod && k === "v" && aw !== null) { e.preventDefault(); toggleFloat(aw); return; }
      if (mod && k === "f" && aw !== null) { e.preventDefault(); toggleFullscreen(aw); return; }
      if (mod && k === "l") { e.preventDefault(); setLocked(true); return; }
      if (e.ctrlKey && e.altKey && k === "w") { e.preventDefault(); setFondosOpen((o) => !o); return; }
      if (mod && e.shiftKey && /^Digit[1-5]$/.test(e.code) && aw !== null) {
        e.preventDefault();
        const i = idx(aw);
        if (i >= 0) setWins(i, "ws", Number(e.code.slice(5)));
        return;
      }
      if (mod && /^Digit[1-5]$/.test(e.code)) { e.preventDefault(); switchWorkspace(Number(e.code.slice(5))); return; }
      if (typing) return;
      if (/^[1-5]$/.test(e.key)) switchWorkspace(Number(e.key));
    };

    window.addEventListener("keydown", onKey);
    onCleanup(() => {
      stopTelemetry();
      ro.disconnect();
      window.removeEventListener("keydown", onKey);
      document.body.style.overflow = "";
    });
  });

  const occupiedWs = createMemo(() => new Set(wins.filter((w) => !w.closing).map((w) => w.ws)));

  const tiledRects = createMemo(() => {
    const list = wins.filter((w) => w.ws === activeWs() && !w.floating && !w.fullscreen && !w.closing);
    const { w, h } = vp();
    const rects = computeDwindle(list.length, w, h, 8, 4);
    const map = new Map<number, { x: number; y: number; w: number; h: number }>();
    list.forEach((win, i) => rects[i] && map.set(win.id, rects[i]));
    return map;
  });

  const filteredRofi = createMemo(() => {
    const q = rofiQuery().trim().toLowerCase();
    if (!q) return ROFI_ENTRIES;
    return ROFI_ENTRIES.filter((i) => i.name.toLowerCase().includes(q) || i.desc.toLowerCase().includes(q));
  });

  return (
    <section
      class="desktop-stage"
      onClick={() => setCtxMenu(null)}
      onContextMenu={(e) => {
        e.preventDefault();
        setCtxMenu({
          x: Math.min(e.clientX, window.innerWidth - 230),
          y: Math.min(e.clientY, window.innerHeight - 240),
        });
      }}
    >
      <div
        class="wallpaper-layer"
        classList={{ dimmed: rofiOpen() || fondosOpen() }}
        style={{ "background-image": `url(${wallpaper()})` }}
      />

      <TopBar
        shell={telemetry.shell}
        activeWs={activeWs()}
        occupiedWs={occupiedWs()}
        hidden={locked()}
        onSelectWs={switchWorkspace}
        onOpenRofi={() => { setRofiOpen((o) => !o); setRofiQuery(""); }}
        onStepVol={telemetry.stepVolume}
        onSetVol={telemetry.setVolume}
        onToggleMute={telemetry.toggleMute}
      />

      <div class="workspace-viewport" ref={viewportRef}>
        <div
          class="workspace-track"
          classList={{ "slide-left": slideDir() === "left", "slide-right": slideDir() === "right" }}
        >
          <For each={wins}>
            {(win) => {
              const rect = () => {
                if (win.fullscreen) return { x: 0, y: 0, w: vp().w, h: vp().h };
                if (win.floating) return { x: win.fx, y: win.fy, w: win.fw, h: win.fh };
                return tiledRects().get(win.id) ?? { x: 8, y: 8, w: 600, h: 400 };
              };
              return (
                <Show when={win.ws === activeWs()}>
                  <article
                    class="hypr-win"
                    classList={{
                      active: activeWinId() === win.id,
                      floating: win.floating,
                      fullscreen: win.fullscreen,
                      dragging: draggingId() === win.id,
                      closing: win.closing,
                    }}
                    style={{
                      transform: `translate3d(${rect().x}px, ${rect().y}px, 0)`,
                      width: `${rect().w}px`,
                      height: `${rect().h}px`,
                    }}
                    onPointerEnter={() => draggingId() === null && setActiveWinId(win.id)}
                    onPointerDown={(e) => { setActiveWinId(win.id); startDrag(win, e); }}
                  >
                    <div
                      class="hypr-win-surface"
                      style={{
                        "background-image": `linear-gradient(rgba(14, 14, 18, 0.78), rgba(14, 14, 18, 0.78)), url(${blurredWall()})`,
                        "background-size": `100% 100%, ${vp().w}px ${vp().h + 42}px`,
                        "background-position": `0 0, ${-rect().x - 2}px ${-rect().y - 44}px`,
                      }}
                    >
                      <div class="win-body">
                        <Show when={win.kind === "kitty"}>
                          <KittyWindow
                            onSpawnApp={spawnWindow}
                            onAction={(a) => {
                              if (a === "fondos") setFondosOpen(true);
                              else if (a === "lock") setLocked(true);
                              else closeWindow(win.id);
                            }}
                          />
                        </Show>
                        <Show when={win.kind === "btop"}>
                          <BtopWindow shell={telemetry.shell} />
                        </Show>
                      </div>
                    </div>
                    <Show when={win.floating && !win.fullscreen}>
                      <div class="win-resize-handle" onPointerDown={(e) => startResize(win, e)} />
                    </Show>
                  </article>
                </Show>
              );
            }}
          </For>
        </div>
      </div>

      <Show when={ctxMenu()}>
        {(pos) => (
          <div class="ctx-menu" style={{ left: `${pos().x}px`, top: `${pos().y}px` }} onClick={(e) => e.stopPropagation()}>
            <button class="ctx-item" onClick={() => spawnWindow("kitty")}><span>kitty</span><kbd>Alt+↵</kbd></button>
            <button class="ctx-item" onClick={() => spawnWindow("btop")}><span>btop++</span><kbd>btop</kbd></button>
            <div class="ctx-sep" />
            <button class="ctx-item" onClick={() => launchRofiEntry("fondos")}><span>Fondos</span><kbd>Ctrl+Alt+W</kbd></button>
            <button class="ctx-item" onClick={() => { setCtxMenu(null); setRofiOpen(true); setRofiQuery(""); }}>
              <span>rofi</span><kbd>Alt+Space</kbd>
            </button>
            <button class="ctx-item" onClick={() => launchRofiEntry("lock")}><span>Bloquear</span><kbd>Alt+L</kbd></button>
            <div class="ctx-sep" />
            <button class="ctx-item" onClick={() => props.onExit()}><span>Salir</span><kbd>Esc</kbd></button>
          </div>
        )}
      </Show>

      <Show when={rofiOpen()}>
        <div class="rofi-backdrop" onClick={() => setRofiOpen(false)}>
          <div class="rofi-box" onClick={(e) => e.stopPropagation()}>
            <input
              class="rofi-input"
              autofocus
              placeholder="Buscar..."
              value={rofiQuery()}
              onInput={(e) => setRofiQuery(e.currentTarget.value)}
              onKeyDown={(e) => { if (e.key === "Enter" && filteredRofi()[0]) launchRofiEntry(filteredRofi()[0].kind); }}
            />
            <div class="rofi-list">
              <For each={filteredRofi()}>
                {(entry, i) => (
                  <button class="rofi-item" classList={{ selected: i() === 0 }} onClick={() => launchRofiEntry(entry.kind)}>
                    <span><strong>{entry.name}</strong> · <small>{entry.desc}</small></span>
                    <small>{entry.shortcut}</small>
                  </button>
                )}
              </For>
            </div>
          </div>
        </div>
      </Show>

      <Show when={fondosOpen()}>
        <FondosModal current={wallpaper} onSelect={applyWallpaper} onClose={() => setFondosOpen(false)} />
      </Show>

      <Show when={locked()}>
        <LockScreen
          shell={telemetry.shell}
          backdropUrl={blurredWall}
          onToggleMute={telemetry.toggleMute}
          onUnlock={() => setLocked(false)}
        />
      </Show>
    </section>
  );
}
