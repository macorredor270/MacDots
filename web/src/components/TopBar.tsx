import { createSignal, onCleanup, onMount, Show, For } from "solid-js";

export interface TopBarProps {
  activeWs: number;
  occupiedWs: Set<number>;
  onSelectWs: (ws: number) => void;
  onOpenRofi: () => void;
}

type PopoverId = "media" | "clock" | "system" | null;

export function TopBar(props: TopBarProps) {
  const [popover, setPopover] = createSignal<PopoverId>(null);
  const [playing, setPlaying] = createSignal(true);
  const [volume, setVolume] = createSignal(82);
  const [now, setNow] = createSignal(new Date());
  const [cpu, setCpu] = createSignal(3);
  const [net, setNet] = createSignal(15);

  onMount(() => {
    const t = setInterval(() => {
      setNow(new Date());
      setCpu((prev) => Math.max(0, Math.min(18, prev + Math.round((Math.random() - 0.5) * 4))));
      setNet(Math.max(2, Math.round(8 + Math.random() * 24)));
    }, 1500);
    onCleanup(() => clearInterval(t));
  });

  const toggle = (id: PopoverId) => setPopover((cur) => (cur === id ? null : id));

  const timeStr = () =>
    now().toLocaleTimeString("es-ES", { hour: "2-digit", minute: "2-digit", hour12: false });

  const dateStr = () =>
    now()
      .toLocaleDateString("es-ES", { weekday: "short", day: "numeric", month: "short" })
      .replace(/\./g, "");

  return (
    <>
      <header class="tt-bar">
        <div class="tt-left">
          <div class="tt-pill">
            <button
              class="arch-btn"
              title="Lanzador Rofi (Alt+Space)"
              onClick={() => {
                setPopover(null);
                props.onOpenRofi();
              }}
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor">
                <path d="M12 2C10.9 4.8 9.9 6.7 8.8 8.7c.9.9 2 1.9 3.6 3.1-1.8-.8-3.1-1.5-4.1-2.3C6.8 12.2 5 15.5 2 21c3.4-2 6.1-3.2 8.5-3.6-.1-.5-.2-1-.2-1.6 0-2 1-3.5 2.2-3.5 1.1 0 1.9 1 1.9 2.4 0 .9-.2 1.8-.4 2.7 2.4.5 5 1.7 8 3.6-1.2-2.2-2.2-4.2-3.2-6-1-.8-2.1-1.7-4.2-2.8 1.5.4 2.6.9 3.5 1.4C15.5 8.7 14.2 6.2 12 2z" />
              </svg>
            </button>

            <span class="bar-sep" />

            <div class="ws-dots" role="tablist" aria-label="Workspaces">
              <For each={[1, 2, 3, 4, 5]}>
                {(ws) => (
                  <button
                    class="ws-dot"
                    classList={{
                      active: props.activeWs === ws,
                      occupied: props.occupiedWs.has(ws) && props.activeWs !== ws,
                    }}
                    title={`Workspace ${ws} (tecla ${ws})`}
                    onClick={() => props.onSelectWs(ws)}
                  />
                )}
              </For>
            </div>

            <span class="bar-sep" />

            <button class="media-btn" onClick={() => toggle("media")}>
              <span>{playing() ? "♫" : "❚❚"}</span>
              <strong>CHIHIRO</strong>
              <span class="media-artist">Billie Eilish</span>
            </button>
          </div>
        </div>

        <div class="tt-center">
          <button class="tt-pill clock-btn" onClick={() => toggle("clock")}>
            <span class="clock-time">{timeStr()}</span>
            <span class="clock-date">{dateStr()}</span>
          </button>
        </div>

        <div class="tt-right">
          <div class="tt-pill sys-metrics">
            <button class="metric" onClick={() => toggle("system")} title="CPU Ryzen 5 5600">
              <span class="ico">⚙</span>
              <span>{cpu()}%</span>
            </button>
            <button class="metric" onClick={() => toggle("system")} title="GPU RTX 3050">
              <span class="ico">🌡</span>
              <span>27°</span>
            </button>
            <button class="metric" onClick={() => toggle("system")} title="Memoria 31.24 GiB">
              <span class="ico">▦</span>
              <span>26%</span>
            </button>
            <button class="metric" onClick={() => toggle("system")} title="Audio PipeWire">
              <span class="ico">🔊</span>
              <span>{volume()}%</span>
            </button>
            <button class="metric" onClick={() => toggle("system")} title="Red">
              <span class="ico">📶</span>
              <span>{net()} KB/s</span>
            </button>
          </div>
        </div>
      </header>

      <Show when={popover() === "media"}>
        <div class="tt-popover align-left">
          <h4>Reproductor · MPRIS</h4>
          <div style={{ display: "flex", "justify-content": "space-between", "align-items": "center", gap: "12px" }}>
            <div>
              <div style={{ "font-weight": 600, "font-size": "14px" }}>CHIHIRO</div>
              <div style={{ color: "var(--text-muted)", "font-size": "12px" }}>Billie Eilish · HIT ME HARD AND SOFT</div>
            </div>
            <button
              class="dock-btn primary"
              onClick={() => setPlaying((p) => !p)}
            >
              {playing() ? "Pausar" : "Reproducir"}
            </button>
          </div>
        </div>
      </Show>

      <Show when={popover() === "clock"}>
        <div class="tt-popover align-center">
          <h4>Calendario · TypeTest</h4>
          <div style={{ "font-size": "24px", "font-weight": 700, "font-variant-numeric": "tabular-nums" }}>
            {timeStr()}
          </div>
          <div style={{ color: "var(--text-muted)", "font-size": "12.5px", "margin-top": "4px" }}>
            {now().toLocaleDateString("es-ES", {
              weekday: "long",
              day: "numeric",
              month: "long",
              year: "numeric",
            })}
          </div>
        </div>
      </Show>

      <Show when={popover() === "system"}>
        <div class="tt-popover align-right">
          <h4>Sistema · CachyOS</h4>
          <div class="lab-card" style={{ background: "transparent", border: "none", padding: 0 }}>
            <div>
              <label>
                <span>Volumen PipeWire</span>
                <strong>{volume()}%</strong>
              </label>
              <input
                type="range"
                min="0"
                max="100"
                value={volume()}
                onInput={(e) => setVolume(Number(e.currentTarget.value))}
              />
            </div>
            <div style={{ "font-size": "11.5px", color: "var(--text-muted)", display: "grid", gap: "4px" }}>
              <div>CPU: AMD Ryzen 5 5600 · scx_lavd</div>
              <div>GPU: RTX 3050 6GB · 74.97 Hz</div>
              <div>WM: Hyprland 0.57.2 (Lua)</div>
            </div>
          </div>
        </div>
      </Show>
    </>
  );
}
