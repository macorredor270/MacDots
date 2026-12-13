import { createSignal, onCleanup, onMount } from "solid-js";
import { SYSTEM_PROFILE, type ShellState } from "../services/shellState";

export interface LockScreenProps {
  shell: () => ShellState;
  onUnlock: () => void;
}

export function LockScreen(props: LockScreenProps) {
  const [pass, setPass] = createSignal("");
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
    <div class="lock-overlay" role="dialog">
      <div class="lock-clock-wrap">
        <div class="lock-time">{timeStr()}</div>
        <div class="lock-date">{fullDate()}</div>
      </div>

      <div class="lock-grid">
        <div class="lock-card">
          <div class="pop-header">
            <h4>{SYSTEM_PROFILE.user}@{SYSTEM_PROFILE.host}</h4>
            <span class="pop-badge">{SYSTEM_PROFILE.kernelShort}</span>
          </div>
          <div class="res-row">
            <div class="res-head">
              <span class="metric-lbl">CPU</span>
              <strong class="metric-val">{props.shell().cpu}%</strong>
            </div>
            <div class="thin-bar-track">
              <div class="thin-bar-fill" style={{ width: `${props.shell().cpu}%` }} />
            </div>
          </div>
          <div class="res-row" style={{ "margin-bottom": 0 }}>
            <div class="res-head">
              <span class="metric-lbl">RAM</span>
              <strong class="metric-val">{props.shell().mem_pct}%</strong>
            </div>
            <div class="thin-bar-track">
              <div class="thin-bar-fill" style={{ width: `${props.shell().mem_pct}%` }} />
            </div>
          </div>
        </div>

        <div class="lock-card" style={{ display: "flex", "flex-direction": "column", "justify-content": "space-between" }}>
          <div class="pop-header">
            <h4>Reproduciendo</h4>
            <span class="pop-badge">MPRIS</span>
          </div>
          <div>
            <div style={{ "font-weight": 600, "font-size": "15px" }}>{SYSTEM_PROFILE.trackTitle}</div>
            <div style={{ color: "var(--fg-secondary)", "font-size": "12.5px", "margin-top": "2px" }}>
              {SYSTEM_PROFILE.trackArtist}
            </div>
          </div>
        </div>
      </div>

      <form
        class="lock-auth-box"
        onSubmit={(e) => {
          e.preventDefault();
          props.onUnlock();
        }}
      >
        <input
          type="password"
          autofocus
          placeholder="Contraseña"
          value={pass()}
          onInput={(e) => setPass(e.currentTarget.value)}
        />
        <button type="submit" class="unlock-btn">
          Entrar
        </button>
      </form>
    </div>
  );
}
