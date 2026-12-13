import { createEffect, createMemo, createSignal, For } from "solid-js";
import { SYSTEM_PROFILE, type ShellState } from "../services/shellState";

export interface BtopWindowProps {
  shell: () => ShellState;
}

export function BtopWindow(props: BtopWindowProps) {
  const [samples, setSamples] = createSignal<number[]>([6, 8, 5, 9, 11, 7, 6, 8, 5, 7, 9, 6, 8, 7, 6, 5]);

  createEffect(() => {
    const cpu = props.shell().cpu;
    setSamples((prev) => [...prev.slice(-27), cpu]);
  });

  const sparkline = createMemo(() => {
    const arr = samples();
    if (arr.length < 2) return "";
    return arr
      .map((v, i) => {
        const x = (i / (arr.length - 1)) * 300;
        const y = 62 - Math.min(100, v) * 0.56;
        return `${i === 0 ? "M" : "L"}${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(" ");
  });

  const procs = () => [
    { pid: 1412, cmd: "Hyprland", cpu: `${Math.max(0.6, props.shell().cpu * 0.28).toFixed(1)}%`, mem: "198 MiB" },
    { pid: 1580, cmd: "ags", cpu: "0.8%", mem: "164 MiB" },
    { pid: 1604, cmd: "pipewire", cpu: "0.4%", mem: "42 MiB" },
    { pid: 1629, cmd: "awww-daemon", cpu: "0.0%", mem: "4 MiB" },
    { pid: 2140, cmd: "kitty", cpu: "0.5%", mem: "148 MiB" },
    { pid: 2894, cmd: "firefox", cpu: `${Math.max(1.4, props.shell().cpu * 0.42).toFixed(1)}%`, mem: "1.6 GiB" },
  ];

  return (
    <div class="btop-grid">
      <div class="btop-box">
        <div class="btop-title">
          <span>CPU · {SYSTEM_PROFILE.cpuName}</span>
          <span>{props.shell().cpu}% · {props.shell().temp}°C</span>
        </div>
        <svg viewBox="0 0 300 66" style={{ width: "100%", height: "66px", display: "block" }}>
          <path d={sparkline()} fill="none" stroke="#6ea8fe" stroke-width="2" stroke-linecap="round" />
        </svg>
        <div class="res-row" style={{ "margin-top": "8px", "margin-bottom": 0 }}>
          <div class="res-head">
            <span class="metric-lbl">
              RAM · {props.shell().mem_used_gb.toFixed(1)} / {props.shell().mem_total_gb.toFixed(0)} GiB
            </span>
            <strong class="metric-val">{props.shell().mem_pct}%</strong>
          </div>
          <div class="thin-bar-track">
            <div class="thin-bar-fill" style={{ width: `${props.shell().mem_pct}%` }} />
          </div>
        </div>
      </div>

      <div class="btop-box">
        <div class="btop-title">
          <span>Procesos</span>
          <span>Net: {props.shell().net_text}</span>
        </div>
        <div class="btop-procs">
          <div class="proc-row head">
            <span>PID</span>
            <span>PROGRAMA</span>
            <span class="p-cpu">CPU</span>
            <span class="p-mem">MEM</span>
          </div>
          <For each={procs()}>
            {(p) => (
              <div class="proc-row">
                <span>{p.pid}</span>
                <span class="p-cmd">{p.cmd}</span>
                <span class="p-cpu">{p.cpu}</span>
                <span class="p-mem">{p.mem}</span>
              </div>
            )}
          </For>
        </div>
      </div>
    </div>
  );
}
