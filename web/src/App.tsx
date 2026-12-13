import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { TopBar } from "./components/TopBar";
import { KittyWindow } from "./components/KittyWindow";
import { BtopWindow } from "./components/BtopWindow";
import { LockScreen } from "./components/LockScreen";
import { FondosModal } from "./components/FondosModal";
import { computeDwindle, initDwindleEngine } from "./engine/dwindle";
import { createShellTelemetry } from "./services/shellState";

type AppKind = "kitty" | "btop";

interface WinItem {
  id: number;
  ws: number;
  kind: AppKind;
  floating?: boolean;
  fullscreen?: boolean;
  fx?: number;
  fy?: number;
  fw?: number;
  fh?: number;
  closing?: boolean;
}

interface MakoToast {
  id: number;
  title: string;
  body: string;
}

const ROFI_ENTRIES: { kind: AppKind | "fondos" | "lock"; name: string; desc: string; shortcut: string }[] = [
  { kind: "kitty", name: "kitty", desc: "Terminal", shortcut: "Alt+Enter" },
  { kind: "btop", name: "btop++", desc: "Monitor del sistema", shortcut: "btop" },
  { kind: "fondos", name: "Fondos", desc: "Selector de fondos", shortcut: "Ctrl+Alt+W" },
  { kind: "lock", name: "Bloquear", desc: "Pantalla de bloqueo", shortcut: "Alt+L" },
];

export default function App() {
  let viewportRef: HTMLDivElement | undefined;
  let nextId = 4;
  let toastId = 1;

  const telemetry = createShellTelemetry();
  const [activeWs, setActiveWs] = createSignal(1);
  const [slideDir, setSlideDir] = createSignal<"left" | "right" | null>(null);
  const [wallpaper, setWallpaper] = createSignal("/assets/wallpaper-lake.png");
  const [rofiOpen, setRofiOpen] = createSignal(false);
  const [rofiQuery, setRofiQuery] = createSignal("");
  const [fondosOpen, setFondosOpen] = createSignal(false);
  const [locked, setLocked] = createSignal(false);
  const [viewportSize, setViewportSize] = createSignal({ w: 1280, h: 720 });
  const [toasts, setToasts] = createSignal<MakoToast[]>([]);
  const [ctxMenu, setCtxMenu] = createSignal<{ x: number; y: number } | null>(null);
  const [draggingId, setDraggingId] = createSignal<number | null>(null);

  const [windows, setWindows] = createSignal<WinItem[]>([
    { id: 1, ws: 1, kind: "kitty" },
    { id: 2, ws: 2, kind: "btop" },
    { id: 3, ws: 2, kind: "kitty" },
  ]);
  const [activeWinId, setActiveWinId] = createSignal<number | null>(1);

  const notify = (title: string, body: string) => {
    const id = toastId++;
    setToasts((prev) => [...prev.slice(-2), { id, title, body }]);
    setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 2200);
  };

  const measure = () => {
    if (!viewportRef) return;
    setViewportSize({ w: viewportRef.clientWidth, h: viewportRef.clientHeight });
  };

  const switchWorkspace = (ws: number) => {
    if (ws === activeWs()) return;
    setSlideDir(ws > activeWs() ? "left" : "right");
    setActiveWs(ws);
    const wsWins = windows().filter((w) => w.ws === ws && !w.closing);
    setActiveWinId(wsWins[0]?.id ?? null);
    setTimeout(() => setSlideDir(null), 330);
  };

  const spawnWindow = (kind: AppKind) => {
    const id = nextId++;
    setWindows((prev) => [...prev, { id, ws: activeWs(), kind }]);
    setActiveWinId(id);
    setRofiOpen(false);
    setCtxMenu(null);
  };

  const closeWindow = (id: number) => {
    setWindows((prev) => prev.map((w) => (w.id === id ? { ...w, closing: true } : w)));
    setTimeout(() => {
      setWindows((prev) => prev.filter((w) => w.id !== id));
      if (activeWinId() === id) {
        const rem = windows().filter((w) => w.ws === activeWs() && !w.closing);
        setActiveWinId(rem[rem.length - 1]?.id ?? null);
      }
    }, 250);
  };

  const toggleFloat = (id: number) => {
    const { w, h } = viewportSize();
    setWindows((prev) =>
      prev.map((win) => {
        if (win.id !== id) return win;
        const nextFloat = !win.floating;
        return {
          ...win,
          floating: nextFloat,
          fullscreen: false,
          fx: win.fx ?? Math.round(w * 0.16),
          fy: win.fy ?? Math.round(h * 0.12),
          fw: win.fw ?? Math.round(w * 0.64),
          fh: win.fh ?? Math.round(h * 0.68),
        };
      }),
    );
  };

  const toggleFullscreen = (id: number) => {
    setWindows((prev) =>
      prev.map((win) => (win.id === id ? { ...win, fullscreen: !win.fullscreen } : win)),
    );
  };

  const startDrag = (win: WinItem, e: MouseEvent) => {
    if (!win.floating && !e.altKey) return;
    if (e.button !== 0) return;
    e.preventDefault();
    if (!win.floating) toggleFloat(win.id);
    setDraggingId(win.id);

    const startX = e.clientX;
    const startY = e.clientY;
    const current = windows().find((w) => w.id === win.id);
    const origX = current?.fx ?? 120;
    const origY = current?.fy ?? 80;

    const onMove = (ev: MouseEvent) => {
      setWindows((prev) =>
        prev.map((item) =>
          item.id === win.id
            ? { ...item, fx: origX + (ev.clientX - startX), fy: Math.max(0, origY + (ev.clientY - startY)) }
            : item,
        ),
      );
    };
    const onUp = () => {
      setDraggingId(null);
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  const startResize = (win: WinItem, e: MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDraggingId(win.id);
    const startX = e.clientX;
    const startY = e.clientY;
    const origW = win.fw ?? 640;
    const origH = win.fh ?? 420;

    const onMove = (ev: MouseEvent) => {
      setWindows((prev) =>
        prev.map((item) =>
          item.id === win.id
            ? {
                ...item,
                fw: Math.max(320, origW + (ev.clientX - startX)),
                fh: Math.max(220, origH + (ev.clientY - startY)),
              }
            : item,
        ),
      );
    };
    const onUp = () => {
      setDraggingId(null);
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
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
    measure();
    const ro = new ResizeObserver(measure);
    if (viewportRef) ro.observe(viewportRef);

    const onKey = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const typing = target?.tagName === "INPUT" || target?.tagName === "TEXTAREA";

      if (e.key === "Escape") {
        setRofiOpen(false);
        setFondosOpen(false);
        setCtxMenu(null);
        return;
      }
      if (locked()) return;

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
      if (e.altKey && e.key.toLowerCase() === "q" && activeWinId() !== null) {
        e.preventDefault();
        closeWindow(activeWinId()!);
        return;
      }
      if (e.altKey && e.key.toLowerCase() === "v" && activeWinId() !== null) {
        e.preventDefault();
        toggleFloat(activeWinId()!);
        return;
      }
      if (e.altKey && e.key.toLowerCase() === "f" && activeWinId() !== null) {
        e.preventDefault();
        toggleFullscreen(activeWinId()!);
        return;
      }
      if (e.altKey && e.key.toLowerCase() === "l") {
        e.preventDefault();
        setLocked(true);
        return;
      }
      if (e.ctrlKey && e.altKey && e.key.toLowerCase() === "w") {
        e.preventDefault();
        setFondosOpen((o) => !o);
        return;
      }
      if (e.altKey && e.shiftKey && e.key >= "1" && e.key <= "5" && activeWinId() !== null) {
        e.preventDefault();
        const dst = Number(e.key);
        const wid = activeWinId()!;
        setWindows((prev) => prev.map((w) => (w.id === wid ? { ...w, ws: dst } : w)));
        return;
      }
      if (typing) return;

      if (e.key >= "1" && e.key <= "5") {
        switchWorkspace(Number(e.key));
      } else if (e.key.toLowerCase() === "q" && activeWinId() !== null) {
        closeWindow(activeWinId()!);
      } else if (e.key.toLowerCase() === "v" && activeWinId() !== null) {
        toggleFloat(activeWinId()!);
      } else if (e.key.toLowerCase() === "f" && activeWinId() !== null) {
        toggleFullscreen(activeWinId()!);
      }
    };

    window.addEventListener("keydown", onKey);
    onCleanup(() => {
      stopTelemetry();
      ro.disconnect();
      window.removeEventListener("keydown", onKey);
    });
  });

  const visibleWindows = createMemo(() => windows().filter((w) => w.ws === activeWs()));
  const tiledWindows = createMemo(() => visibleWindows().filter((w) => !w.floating && !w.fullscreen));
  const occupiedWs = createMemo(() => new Set(windows().filter((w) => !w.closing).map((w) => w.ws)));

  const tiledRects = createMemo(() => {
    const list = tiledWindows();
    const { w, h } = viewportSize();
    const rects = computeDwindle(list.length, w, h, 8, 4);
    const map = new Map<number, { x: number; y: number; w: number; h: number }>();
    list.forEach((win, i) => {
      if (rects[i]) map.set(win.id, rects[i]);
    });
    return map;
  });

  const filteredRofi = createMemo(() => {
    const q = rofiQuery().trim().toLowerCase();
    if (!q) return ROFI_ENTRIES;
    return ROFI_ENTRIES.filter(
      (i) => i.name.toLowerCase().includes(q) || i.desc.toLowerCase().includes(q),
    );
  });

  return (
    <section
      class="desktop-stage"
      onClick={() => setCtxMenu(null)}
      onContextMenu={(e) => {
        e.preventDefault();
        setCtxMenu({
          x: Math.min(e.clientX, window.innerWidth - 235),
          y: Math.min(e.clientY, window.innerHeight - 220),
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
        onOpenRofi={() => {
          setRofiOpen((o) => !o);
          setRofiQuery("");
        }}
        onStepVol={telemetry.stepVolume}
        onSetVol={telemetry.setVolume}
        onToggleMute={telemetry.toggleMute}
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
            {(win) => {
              const rect = () => {
                if (win.fullscreen) {
                  return { x: 0, y: 0, w: viewportSize().w, h: viewportSize().h };
                }
                if (win.floating) {
                  return {
                    x: win.fx ?? 120,
                    y: win.fy ?? 80,
                    w: win.fw ?? 680,
                    h: win.fh ?? 440,
                  };
                }
                return tiledRects().get(win.id) ?? { x: 8, y: 8, w: 600, h: 400 };
              };

              return (
                <article
                  class="hypr-win"
                  classList={{
                    active: activeWinId() === win.id,
                    floating: !!win.floating,
                    fullscreen: !!win.fullscreen,
                    dragging: draggingId() === win.id,
                    closing: !!win.closing,
                  }}
                  style={{
                    left: `${rect().x}px`,
                    top: `${rect().y}px`,
                    width: `${rect().w}px`,
                    height: `${rect().h}px`,
                  }}
                  onMouseEnter={() => setActiveWinId(win.id)}
                  onMouseDown={(e) => {
                    setActiveWinId(win.id);
                    startDrag(win, e);
                  }}
                >
                  <div class="hypr-win-surface">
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
                    <div
                      class="win-resize-handle"
                      onMouseDown={(e) => startResize(win, e)}
                    />
                  </Show>
                </article>
              );
            }}
          </For>
        </div>
      </div>

      <div class="mako-stack">
        <For each={toasts()}>
          {(t) => (
            <div class="mako-toast">
              <strong>{t.title}</strong>
              <span>{t.body}</span>
            </div>
          )}
        </For>
      </div>

      <Show when={ctxMenu()}>
        {(pos) => (
          <div
            class="ctx-menu"
            style={{ left: `${pos().x}px`, top: `${pos().y}px` }}
            onClick={(e) => e.stopPropagation()}
          >
            <button class="ctx-item" onClick={() => spawnWindow("kitty")}>
              <span>kitty</span>
              <kbd>Alt+↵</kbd>
            </button>
            <button class="ctx-item" onClick={() => spawnWindow("btop")}>
              <span>btop++</span>
              <kbd>btop</kbd>
            </button>
            <div class="ctx-sep" />
            <button class="ctx-item" onClick={() => launchRofiEntry("fondos")}>
              <span>Fondos</span>
              <kbd>Ctrl+Alt+W</kbd>
            </button>
            <button
              class="ctx-item"
              onClick={() => {
                setCtxMenu(null);
                setRofiOpen(true);
                setRofiQuery("");
              }}
            >
              <span>rofi</span>
              <kbd>Alt+Space</kbd>
            </button>
            <button class="ctx-item" onClick={() => launchRofiEntry("lock")}>
              <span>Bloquear</span>
              <kbd>Alt+L</kbd>
            </button>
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
              onKeyDown={(e) => {
                if (e.key === "Enter" && filteredRofi()[0]) {
                  launchRofiEntry(filteredRofi()[0].kind);
                }
              }}
            />
            <div class="rofi-list">
              <For each={filteredRofi()}>
                {(entry, i) => (
                  <button
                    class="rofi-item"
                    classList={{ selected: i() === 0 }}
                    onClick={() => launchRofiEntry(entry.kind)}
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

      <Show when={fondosOpen()}>
        <FondosModal
          current={wallpaper}
          onSelect={(url) => {
            setWallpaper(url);
            notify("Fondos", "Fondo actualizado");
          }}
          onClose={() => setFondosOpen(false)}
        />
      </Show>

      <Show when={locked()}>
        <LockScreen shell={telemetry.shell} onUnlock={() => setLocked(false)} />
      </Show>
    </section>
  );
}
