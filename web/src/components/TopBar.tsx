import { createMemo, createSignal, onCleanup, onMount, Show, For } from "solid-js";
import { SYSTEM_PROFILE, type ShellState } from "../services/shellState";

export interface TopBarProps {
  shell: () => ShellState;
  activeWs: number;
  occupiedWs: Set<number>;
  hidden?: boolean;
  onSelectWs: (ws: number) => void;
  onOpenRofi: () => void;
  onStepVol: (delta: number) => void;
  onSetVol: (vol: number) => void;
  onToggleMute: () => void;
}

type ModuleId = "media" | "clock" | "system" | "io" | null;

const FULL_MONTHS = [
  "Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio",
  "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre",
];
const WEEKDAYS = ["L", "M", "X", "J", "V", "S", "D"];

interface CalendarCell {
  day: string;
  isToday: boolean;
  isWeekend: boolean;
  isAdjacent: boolean;
}

function buildCalendarData(monthOffset: number) {
  const now = new Date();
  const target = new Date(now.getFullYear(), now.getMonth() + monthOffset, 1);
  const year = target.getFullYear();
  const month = target.getMonth();
  const isCurrentMonth = year === now.getFullYear() && month === now.getMonth();
  const today = now.getDate();
  const firstDay = target.getDay();
  const offset = firstDay === 0 ? 6 : firstDay - 1;
  const prevMonthDays = new Date(year, month, 0).getDate();
  const daysInMonth = new Date(year, month + 1, 0).getDate();
  const cells: CalendarCell[] = [];

  for (let i = offset - 1; i >= 0; i--) {
    const col = cells.length % 7;
    cells.push({ day: String(prevMonthDays - i), isToday: false, isWeekend: col >= 5, isAdjacent: true });
  }
  for (let d = 1; d <= daysInMonth; d++) {
    const col = cells.length % 7;
    cells.push({ day: String(d), isToday: isCurrentMonth && d === today, isWeekend: col >= 5, isAdjacent: false });
  }
  let nextDay = 1;
  while (cells.length % 7 !== 0) {
    const col = cells.length % 7;
    cells.push({ day: String(nextDay++), isToday: false, isWeekend: col >= 5, isAdjacent: true });
  }
  return {
    header: `${FULL_MONTHS[month]} ${year}`,
    cells,
  };
}

const TRACKS = [
  { title: SYSTEM_PROFILE.trackTitle, artist: SYSTEM_PROFILE.trackArtist, album: SYSTEM_PROFILE.trackAlbum, dur: 243 },
  { title: "Resonance", artist: "HOME", album: "Odyssey", dur: 212 },
  { title: "Nightcall", artist: "Kavinsky", album: "OutRun", dur: 258 },
];

export function TopBar(props: TopBarProps) {
  const [activeMod, setActiveMod] = createSignal<ModuleId>(null);
  const [monthOffset, setMonthOffset] = createSignal(0);
  const [playing, setPlaying] = createSignal(true);
  const [shuffle, setShuffle] = createSignal(false);
  const [loop, setLoop] = createSignal(false);
  const [mediaVol, setMediaVol] = createSignal(64);
  const [trackIdx, setTrackIdx] = createSignal(0);
  const [trackPos, setTrackPos] = createSignal(74);
  const [wifiOn, setWifiOn] = createSignal(true);
  const [btOn, setBtOn] = createSignal(true);
  const [now, setNow] = createSignal(new Date());

  onMount(() => {
    const t = setInterval(() => {
      setNow(new Date());
      if (playing()) {
        setTrackPos((p) => (p + 1) % TRACKS[trackIdx()].dur);
      }
    }, 1000);
    onCleanup(() => clearInterval(t));
  });

  const toggle = (id: ModuleId) => {
    setActiveMod((cur) => {
      const next = cur === id ? null : id;
      if (next === "clock") setMonthOffset(0);
      return next;
    });
  };

  const track = () => TRACKS[trackIdx()];
  const cal = createMemo(() => buildCalendarData(monthOffset()));

  const fmtTime = (sec: number) => `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, "0")}`;

  const timeStr = () =>
    now().toLocaleTimeString("es-ES", { hour: "2-digit", minute: "2-digit", hour12: false });

  const dateStr = () =>
    now()
      .toLocaleDateString("es-ES", { weekday: "short", day: "numeric", month: "short" })
      .replace(/\./g, "");

  return (
    <>
      <header class="bar-wrap" classList={{ "bar-hidden": !!props.hidden }}>
        {/* 1. ISLA IZQUIERDA */}
        <div class="bar-island bar-start">
          <button
            class="logo-btn"
            onClick={() => {
              setActiveMod(null);
              props.onOpenRofi();
            }}
          >
            <img src="/assets/arch.svg" alt="" class="arch-logo-icon" />
          </button>

          <div
            class="ws-list"
            role="tablist"
            onWheel={(e) => {
              e.preventDefault();
              const next = e.deltaY < 0
                ? Math.max(1, props.activeWs - 1)
                : Math.min(5, props.activeWs + 1);
              props.onSelectWs(next);
            }}
          >
            <For each={[1, 2, 3, 4, 5]}>
              {(ws) => (
                <button class="ws-btn" onClick={() => props.onSelectWs(ws)}>
                  <span
                    class="ws-dot"
                    classList={{
                      active: props.activeWs === ws,
                      occupied: props.occupiedWs.has(ws) && props.activeWs !== ws,
                    }}
                  />
                </button>
              )}
            </For>
          </div>

          <span class="bar-vsep" />

          <button
            class="bar-pill"
            classList={{ active: activeMod() === "media" }}
            onClick={() => toggle("media")}
            onAuxClick={(e) => {
              if (e.button === 1) setPlaying((p) => !p);
            }}
          >
            <img
              src="/assets/icons/music.svg"
              alt=""
              class="stat-icon"
              classList={{ "dim-icon": !playing() }}
            />
            <span class="media-bar-title" classList={{ paused: !playing() }}>
              {track().title}
            </span>
            <span class="media-bar-artist">{track().artist}</span>
          </button>
        </div>

        {/* 2. ISLA CENTRAL */}
        <div class="bar-island bar-island-center">
          <button
            class="bar-pill"
            classList={{ active: activeMod() === "clock" }}
            onClick={() => toggle("clock")}
          >
            <span class="clock-time">{timeStr()}</span>
            <span class="clock-date">{dateStr()}</span>
          </button>
        </div>

        {/* 3. ISLA DERECHA */}
        <div class="bar-island bar-end">
          <button
            class="bar-pill metrics-pill"
            classList={{ active: activeMod() === "system" }}
            onClick={() => toggle("system")}
          >
            <span class="bar-metric">
              <img src="/assets/icons/cpu.svg" alt="" class="stat-icon" />
              <span
                class="stat-val"
                classList={{
                  crit: props.shell().cpu >= 95,
                  warn: props.shell().cpu >= 80 && props.shell().cpu < 95,
                }}
              >
                {props.shell().cpu}%
              </span>
            </span>

            <span class="bar-metric">
              <img src="/assets/icons/temp.svg" alt="" class="stat-icon" />
              <span
                class="stat-val"
                classList={{
                  crit: props.shell().temp >= 85,
                  warn: props.shell().temp >= 75 && props.shell().temp < 85,
                }}
              >
                {props.shell().temp}°
              </span>
            </span>

            <span class="bar-metric">
              <img src="/assets/icons/mem.svg" alt="" class="stat-icon" />
              <span
                class="stat-val"
                classList={{
                  crit: props.shell().mem_pct >= 92,
                  warn: props.shell().mem_pct >= 80 && props.shell().mem_pct < 92,
                }}
              >
                {props.shell().mem_pct}%
              </span>
            </span>
          </button>

          <button
            class="bar-pill metrics-pill"
            classList={{ active: activeMod() === "io" }}
            onClick={() => toggle("io")}
            onAuxClick={(e) => {
              if (e.button === 1) props.onToggleMute();
            }}
            onWheel={(e) => {
              e.preventDefault();
              props.onStepVol(e.deltaY < 0 ? 5 : -5);
            }}
          >
            <span class="bar-metric">
              <img
                src="/assets/icons/vol.svg"
                alt=""
                class="stat-icon"
                classList={{ "dim-icon": props.shell().muted }}
              />
              <span class="stat-val vol" classList={{ muted: props.shell().muted }}>
                {props.shell().muted ? "mute" : `${props.shell().vol}%`}
              </span>
            </span>

            <span class="bar-metric">
              <img
                src="/assets/icons/wifi.svg"
                alt=""
                class="stat-icon"
                classList={{ "dim-icon": !wifiOn() }}
              />
              <span class="stat-val net">{wifiOn() ? props.shell().net_text : "off"}</span>
            </span>
          </button>
        </div>
      </header>

      {/* POPOVER MEDIA — 1:1 con captura real de TypeTest */}
      <Show when={activeMod() === "media"}>
        <div class="dropdown-card pop-pos-left media-card">
          <div class="media-head">
            <div class="media-art">
              <div class="media-art-inner" />
            </div>
            <div class="media-meta">
              <div class="media-top-row">
                <span class="media-player-name">Firefox</span>
                <span class="media-live">
                  <span class="media-live-dot" /> {playing() ? "En vivo" : "Pausa"}
                </span>
              </div>
              <div class="media-title">{track().title}</div>
              <div class="media-sub">{track().artist}</div>
              <div class="media-album">{track().album}</div>
            </div>
          </div>

          <div class="media-seek">
            <input
              type="range"
              min="0"
              max={track().dur}
              value={trackPos()}
              onInput={(e) => setTrackPos(Number(e.currentTarget.value))}
            />
            <div class="media-times">
              <span>{fmtTime(trackPos())}</span>
              <span>{fmtTime(track().dur)}</span>
            </div>
          </div>

          <div class="media-controls">
            <button
              class="media-icon-btn"
              classList={{ active: shuffle() }}
              onClick={() => setShuffle((s) => !s)}
              title="Aleatorio"
            >
              ⇄
            </button>
            <button
              class="media-icon-btn"
              onClick={() => {
                setTrackIdx((i) => (i + TRACKS.length - 1) % TRACKS.length);
                setTrackPos(0);
              }}
              title="Anterior"
            >
              ⏮
            </button>
            <button class="media-play-btn" onClick={() => setPlaying((p) => !p)} title="Reproducir / Pausar">
              {playing() ? "❚❚" : "▶"}
            </button>
            <button
              class="media-icon-btn"
              onClick={() => {
                setTrackIdx((i) => (i + 1) % TRACKS.length);
                setTrackPos(0);
              }}
              title="Siguiente"
            >
              ⏭
            </button>
            <button
              class="media-icon-btn"
              classList={{ active: loop() }}
              onClick={() => setLoop((l) => !l)}
              title="Repetir"
            >
              ↻
            </button>
          </div>

          <div class="io-slider-row">
            <img src="/assets/icons/vol.svg" alt="" class="stat-icon" />
            <input
              type="range"
              min="0"
              max="100"
              value={mediaVol()}
              onInput={(e) => setMediaVol(Number(e.currentTarget.value))}
            />
            <span class="metric-val" style={{ "min-width": "34px", "text-align": "right", "font-size": "11.5px" }}>
              {mediaVol()}%
            </span>
          </div>
        </div>
      </Show>

      {/* POPOVER CALENDARIO — 1:1 con Popovers.tsx & style.css (300px) */}
      <Show when={activeMod() === "clock"}>
        <div class="dropdown-card pop-pos-center clock-card">
          <div class="cal-top">
            <span class="cal-month">{cal().header}</span>
            <div class="cal-actions">
              <Show when={monthOffset() !== 0}>
                <button class="cal-today-btn" onClick={() => setMonthOffset(0)}>
                  Hoy
                </button>
              </Show>
              <button class="cal-nav-btn" onClick={() => setMonthOffset((m) => m - 1)}>‹</button>
              <button class="cal-nav-btn" onClick={() => setMonthOffset((m) => m + 1)}>›</button>
            </div>
          </div>

          <div class="h-sep" />

          <div class="cal-grid">
            <For each={WEEKDAYS}>
              {(d, i) => (
                <div class="cal-header" classList={{ weekend: i() >= 5 }}>
                  {d}
                </div>
              )}
            </For>
            <For each={cal().cells}>
              {(cell) => (
                <div
                  class="cal-day"
                  classList={{
                    today: cell.isToday,
                    weekend: cell.isWeekend && !cell.isToday,
                    adjacent: cell.isAdjacent,
                  }}
                >
                  {cell.day}
                </div>
              )}
            </For>
          </div>
        </div>
      </Show>

      {/* POPOVER SISTEMA — 1:1 con style.css (.sys-card 320px) */}
      <Show when={activeMod() === "system"}>
        <div class="dropdown-card pop-pos-right sys-card">
          <div class="popover-heading">Sistema</div>
          <div class="h-sep" />
          <div class="sys-rows">
            <div class="res-row">
              <div class="res-head">
                <span class="metric-lbl">CPU</span>
                <strong class="metric-val">{props.shell().cpu}% · {props.shell().temp}°C</strong>
              </div>
              <div class="thin-bar-track">
                <div class="thin-bar-fill" style={{ width: `${props.shell().cpu}%` }} />
              </div>
            </div>

            <div class="res-row">
              <div class="res-head">
                <span class="metric-lbl">GPU</span>
                <strong class="metric-val">{props.shell().gpu}%</strong>
              </div>
              <div class="thin-bar-track">
                <div class="thin-bar-fill" style={{ width: `${props.shell().gpu}%` }} />
              </div>
            </div>

            <div class="res-row">
              <div class="res-head">
                <span class="metric-lbl">Memoria</span>
                <strong class="metric-val">
                  {props.shell().mem_used_gb.toFixed(1)} / {props.shell().mem_total_gb.toFixed(0)} GB
                </strong>
              </div>
              <div class="thin-bar-track">
                <div class="thin-bar-fill" style={{ width: `${props.shell().mem_pct}%` }} />
              </div>
            </div>

            <div class="res-row" style={{ "margin-bottom": 0 }}>
              <div class="res-head">
                <span class="metric-lbl">Disco</span>
                <strong class="metric-val">{props.shell().disk_pct}%</strong>
              </div>
              <div class="thin-bar-track">
                <div class="thin-bar-fill" style={{ width: `${props.shell().disk_pct}%` }} />
              </div>
            </div>
          </div>
        </div>
      </Show>

      {/* POPOVER IO (Audio + Wi-Fi + Bluetooth) — 1:1 TypeTest */}
      <Show when={activeMod() === "io"}>
        <div class="dropdown-card pop-pos-right sys-card">
          <div class="cal-top">
            <span class="popover-heading">Audio</span>
            <button class="cal-today-btn" onClick={props.onToggleMute}>
              {props.shell().muted ? "Activar" : "Silenciar"}
            </button>
          </div>
          <div class="io-slider-row">
            <img src="/assets/icons/vol.svg" alt="" class="stat-icon" />
            <input
              type="range"
              min="0"
              max="100"
              value={props.shell().vol}
              onInput={(e) => props.onSetVol(Number(e.currentTarget.value))}
            />
            <span class="metric-val" style={{ "min-width": "38px", "text-align": "right" }}>
              {props.shell().muted ? "mute" : `${props.shell().vol}%`}
            </span>
          </div>

          <div class="h-sep" />

          <div class="io-toggle-row">
            <div>
              <div class="metric-lbl" style={{ color: "var(--fg-primary)" }}>Wi-Fi</div>
              <div class="io-sub">{wifiOn() ? "Studio-5G · conectado" : "Desactivado"}</div>
            </div>
            <button class="tt-switch" classList={{ on: wifiOn() }} onClick={() => setWifiOn((w) => !w)}>
              <span class="tt-switch-knob" />
            </button>
          </div>

          <div class="io-toggle-row">
            <div>
              <div class="metric-lbl" style={{ color: "var(--fg-primary)" }}>Bluetooth</div>
              <div class="io-sub">{btOn() ? "Sony WH-1000XM5" : "Desactivado"}</div>
            </div>
            <button class="tt-switch" classList={{ on: btOn() }} onClick={() => setBtOn((b) => !b)}>
              <span class="tt-switch-knob" />
            </button>
          </div>
        </div>
      </Show>
    </>
  );
}
