import { createSignal, onCleanup, onMount, Show } from "solid-js";
import { SYSTEM_PROFILE, type ShellState } from "../services/shellState";

export interface LockScreenProps {
  shell: () => ShellState;
  backdropUrl: () => string;
  onToggleMute: () => void;
  onUnlock: () => void;
}

type PowerAction = "suspend" | "reboot" | "poweroff";

export function LockScreen(props: LockScreenProps) {
  const [pass, setPass] = createSignal("");
  const [showPass, setShowPass] = createSignal(false);
  const [playing, setPlaying] = createSignal(true);
  const [armedPower, setArmedPower] = createSignal<PowerAction | null>(null);
  const [now, setNow] = createSignal(new Date());

  onMount(() => {
    const t = setInterval(() => setNow(new Date()), 1000);
    onCleanup(() => clearInterval(t));
  });

  const timeStr = () =>
    now().toLocaleTimeString("es-ES", { hour: "2-digit", minute: "2-digit", hour12: false });

  const fullDate = () =>
    now().toLocaleDateString("es-ES", {
      weekday: "long",
      day: "numeric",
      month: "long",
    });

  return (
    <div
      class="lock-window"
      role="dialog"
      style={{ "background-image": `url(${props.backdropUrl()})` }}
    >
      <div class="lock-live-glass">
        <div class="lock-stage">
          {/* COLUMNA IZQUIERDA (300px): Arch Linux + Multimedia */}
          <div class="lock-col">
            <div class="lock-card">
              <div class="lock-card-head">
                <span class="lock-head-start">
                  <img src="/assets/arch.svg" alt="" class="lock-arch-icon" width="14" height="14" />
                  <span class="lock-section-tag">Arch Linux</span>
                </span>
                <span class="lock-user-sub">{SYSTEM_PROFILE.user}@{SYSTEM_PROFILE.host}</span>
              </div>
              <div class="lock-sep" />
              <div class="lock-kv-list">
                <div class="lock-kv-row">
                  <span class="lock-kv-key">WM</span>
                  <span class="lock-kv-val">Hyprland</span>
                </div>
                <div class="lock-kv-row">
                  <span class="lock-kv-key">Kernel</span>
                  <span class="lock-kv-val">{SYSTEM_PROFILE.kernelShort.split("-")[0]}</span>
                </div>
                <div class="lock-kv-row">
                  <span class="lock-kv-key">Tiempo activo</span>
                  <span class="lock-kv-val">3h 40m</span>
                </div>
              </div>
            </div>

            <div class="lock-card">
              <div class="lock-card-head">
                <span class="lock-section-tag">Firefox</span>
                <span class="lock-user-sub">{playing() ? "Reproduciendo" : "En pausa"}</span>
              </div>
              <div class="lock-media-body">
                <div class="media-art" style={{ width: "50px", height: "50px" }}>
                  <div class="media-art-inner" />
                </div>
                <div class="lock-media-meta">
                  <div class="media-title">{SYSTEM_PROFILE.trackTitle}</div>
                  <div class="media-sub">{SYSTEM_PROFILE.trackArtist}</div>
                </div>
              </div>
              <div class="thin-bar-track">
                <div class="thin-bar-fill" style={{ width: "36%" }} />
              </div>
              <div class="media-controls">
                <button class="media-icon-btn" type="button">⏮</button>
                <button
                  class="media-play-btn lock-media-play"
                  type="button"
                  onClick={() => setPlaying((p) => !p)}
                >
                  {playing() ? "❚❚" : "▶"}
                </button>
                <button class="media-icon-btn" type="button">⏭</button>
              </div>
            </div>
          </div>

          {/* COLUMNA CENTRAL: Reloj 160px + Tarjeta de acceso (400px) */}
          <div class="lock-center-col">
            <div class="lock-clock-block">
              <div class="win-lock-time">{timeStr()}</div>
              <div class="win-lock-date">{fullDate()}</div>
            </div>

            <form
              class="lock-card lock-auth-card"
              onSubmit={(e) => {
                e.preventDefault();
                props.onUnlock();
              }}
            >
              <div class="lock-user-row">
                <div class="arch-avatar">
                  <img src="/assets/arch.svg" alt="" class="lock-arch-icon" width="18" height="18" />
                </div>
                <div class="lock-user-text">
                  <div class="win-lock-user">{SYSTEM_PROFILE.user}</div>
                  <div class="lock-user-sub">Sesión bloqueada</div>
                </div>
              </div>

              <div class="lock-sep" />

              <div class="win-pass-box">
                <input
                  class="win-pass-entry"
                  type={showPass() ? "text" : "password"}
                  autofocus
                  placeholder="Contraseña"
                  value={pass()}
                  onInput={(e) => setPass(e.currentTarget.value)}
                />
                <Show when={pass().length > 0}>
                  <button
                    type="button"
                    class="win-eye-btn"
                    onClick={() => setShowPass((v) => !v)}
                  >
                    {showPass() ? "◡" : "◉"}
                  </button>
                </Show>
                <button type="submit" class="win-submit-btn" aria-label="Desbloquear">
                  →
                </button>
              </div>
            </form>
          </div>

          {/* COLUMNA DERECHA (300px): Sistema + Audio y energía */}
          <div class="lock-col">
            <div class="lock-card">
              <div class="lock-card-head">
                <span class="lock-section-tag">Sistema</span>
                <span class="lock-user-sub mono">{props.shell().temp}°C</span>
              </div>
              <div class="lock-res-list">
                <div class="res-row">
                  <div class="res-head">
                    <span class="lock-res-lbl">CPU</span>
                    <span class="lock-res-val">{props.shell().cpu}%</span>
                  </div>
                  <div class="thin-bar-track">
                    <div class="thin-bar-fill" style={{ width: `${props.shell().cpu}%` }} />
                  </div>
                </div>
                <div class="res-row">
                  <div class="res-head">
                    <span class="lock-res-lbl">Memoria</span>
                    <span class="lock-res-val">
                      {props.shell().mem_used_gb.toFixed(1)} / {props.shell().mem_total_gb.toFixed(0)} GB
                    </span>
                  </div>
                  <div class="thin-bar-track">
                    <div class="thin-bar-fill" style={{ width: `${props.shell().mem_pct}%` }} />
                  </div>
                </div>
                <div class="res-row" style={{ "margin-bottom": 0 }}>
                  <div class="res-head">
                    <span class="lock-res-lbl">Disco</span>
                    <span class="lock-res-val">{props.shell().disk_pct}%</span>
                  </div>
                  <div class="thin-bar-track">
                    <div class="thin-bar-fill" style={{ width: `${props.shell().disk_pct}%` }} />
                  </div>
                </div>
              </div>
            </div>

            <div class="lock-card">
              <div class="lock-card-head">
                <span class="lock-section-tag">Audio y energía</span>
              </div>

              <div class="lock-pwr-row">
                <button
                  type="button"
                  class="lock-pwr-tile"
                  classList={{ armed: armedPower() === "suspend" }}
                  onClick={() => setArmedPower((p) => (p === "suspend" ? null : "suspend"))}
                >
                  <svg class="lock-pwr-svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
                  </svg>
                  <span class="lock-pwr-lbl">Suspender</span>
                </button>
                <button
                  type="button"
                  class="lock-pwr-tile"
                  classList={{ armed: armedPower() === "reboot" }}
                  onClick={() => setArmedPower((p) => (p === "reboot" ? null : "reboot"))}
                >
                  <svg class="lock-pwr-svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M21 12a9 9 0 1 1-2.64-6.36" />
                    <path d="M21 3v6h-6" />
                  </svg>
                  <span class="lock-pwr-lbl">Reiniciar</span>
                </button>
                <button
                  type="button"
                  class="lock-pwr-tile"
                  classList={{ armed: armedPower() === "poweroff" }}
                  onClick={() => setArmedPower((p) => (p === "poweroff" ? null : "poweroff"))}
                >
                  <svg class="lock-pwr-svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M12 2v10" />
                    <path d="M18.36 6.64a9 9 0 1 1-12.73 0" />
                  </svg>
                  <span class="lock-pwr-lbl">Apagar</span>
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
