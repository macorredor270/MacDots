import { createSignal } from "solid-js";

export interface ShellState {
  active_ws: number;
  occupied_ws: number[];
  ws_windows: Record<string, number>;
  ws_apps: Record<string, string[]>;
  cpu: number;
  temp: number;
  gpu: number;
  mem_pct: number;
  mem_used_gb: number;
  mem_total_gb: number;
  disk_pct: number;
  net_text: string;
  vol: number;
  muted: boolean;
}

/** Perfil de equipo completamente independiente y simulado */
export const SYSTEM_PROFILE = {
  user: "alex",
  host: "arch",
  os: "Arch Linux x86_64",
  kernel: "Linux 6.14.2-arch1-1",
  kernelShort: "6.14.2-arch1",
  packages: "1124 (pacman)",
  shell: "zsh 5.9",
  terminal: "kitty 0.51.1",
  wm: "Hyprland 0.57.2 (Wayland)",
  cpuName: "AMD Ryzen 7 7800X3D (16) @ 5.05 GHz",
  gpuName: "AMD Radeon RX 7900 XT [Discrete]",
  memTotalGb: 62.1,
  diskUsedGb: 142.8,
  diskTotalTb: "1.82 TiB",
  diskPct: 8,
  monitor: "DP-1",
  monitorMode: "2560x1440@165.00Hz",
  monitorModel: "LG Electronics ULTRAGEAR 27GP850",
  trackTitle: "Midnight City",
  trackArtist: "M83",
  trackAlbum: "Hurry Up, We're Dreaming",
};

export const DEFAULT_SHELL_STATE: ShellState = {
  active_ws: 1,
  occupied_ws: [1, 2],
  ws_windows: { "1": 1, "2": 2 },
  ws_apps: { "1": ["kitty"], "2": ["btop", "nvim"] },
  cpu: 6,
  temp: 41,
  gpu: 11,
  mem_pct: 15,
  mem_used_gb: 9.4,
  mem_total_gb: SYSTEM_PROFILE.memTotalGb,
  disk_pct: SYSTEM_PROFILE.diskPct,
  net_text: "42 KB/s",
  vol: 68,
  muted: false,
};

export function createShellTelemetry() {
  const [shell, setShell] = createSignal<ShellState>(DEFAULT_SHELL_STATE);

  const start = () => {
    let phase = 0;
    const timer = setInterval(() => {
      phase += 1;
      setShell((s) => {
        const cpuDelta = Math.round((Math.random() - 0.48) * 5);
        const cpu = Math.max(2, Math.min(28, s.cpu + cpuDelta));
        const targetTemp = 39 + Math.round(cpu * 0.35);
        const temp = s.temp + Math.sign(targetTemp - s.temp);
        const gpu = Math.max(4, Math.min(34, s.gpu + Math.round((Math.random() - 0.5) * 4)));
        const memUsed = Math.max(8.8, Math.min(11.4, Number((s.mem_used_gb + (Math.random() - 0.5) * 0.08).toFixed(2))));
        const memPct = Math.round((memUsed / SYSTEM_PROFILE.memTotalGb) * 100);
        const burst = phase % 5 === 0 ? 90 + Math.random() * 140 : 4 + Math.random() * 38;
        const netText = burst < 1 ? `${Math.round(burst * 1024)} B/s` : `${Math.round(burst)} KB/s`;

        return {
          ...s,
          cpu,
          temp,
          gpu,
          mem_used_gb: memUsed,
          mem_pct: memPct,
          net_text: netText,
        };
      });
    }, 1600);

    return () => clearInterval(timer);
  };

  const stepVolume = (delta: number) => {
    setShell((s) => ({
      ...s,
      muted: false,
      vol: Math.max(0, Math.min(100, s.vol + delta)),
    }));
  };

  const setVolume = (vol: number) => {
    setShell((s) => ({ ...s, muted: false, vol: Math.max(0, Math.min(100, vol)) }));
  };

  const toggleMute = () => {
    setShell((s) => ({ ...s, muted: !s.muted }));
  };

  return { shell, start, stepVolume, setVolume, toggleMute };
}
