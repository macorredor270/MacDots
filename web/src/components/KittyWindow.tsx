import { createSignal, For } from "solid-js";
import { SYSTEM_PROFILE } from "../services/shellState";

export interface KittyWindowProps {
  onSpawnApp: (app: "kitty" | "btop") => void;
  onAction: (action: "fondos" | "lock" | "close") => void;
}

interface LogEntry {
  text: string;
  cmd?: string;
  tone?: "muted" | "accent" | "green";
}

const HomeIcon = () => (
  <svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M12 3.1 2.8 11h2.7v9.5h5.2v-6h2.6v6h5.2V11h2.7L12 3.1z" />
  </svg>
);

const ClockIcon = () => (
  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <circle cx="12" cy="12" r="9.5" />
    <path d="M12 7v5l3.2 2" />
  </svg>
);

export function KittyWindow(props: KittyWindowProps) {
  let inputRef: HTMLInputElement | undefined;
  const [input, setInput] = createSignal("");
  const [history, setHistory] = createSignal<string[]>([]);
  const [histIdx, setHistIdx] = createSignal(-1);
  const [showFetch, setShowFetch] = createSignal(true);
  const [logs, setLogs] = createSignal<LogEntry[]>([]);

  const nowClock = () =>
    new Date().toLocaleTimeString("es-ES", { hour: "2-digit", minute: "2-digit", hour12: false });

  const runCmd = (raw: string) => {
    const cmd = raw.trim();
    if (!cmd) return;
    setHistory((h) => [cmd, ...h.slice(0, 29)]);
    setHistIdx(-1);

    const next: LogEntry[] = [{ text: cmd, cmd }];
    const lower = cmd.toLowerCase();

    if (lower === "clear") {
      setShowFetch(false);
      setLogs([]);
      return;
    }
    if (lower === "exit") {
      props.onAction("close");
      return;
    }

    switch (lower) {
      case "help":
        next.push(
          { text: "fastfetch · btop · kitty · fondos · lock · ls · uname -a" },
          { text: "hyprctl monitors · hyprctl animations · clear · exit" },
        );
        break;
      case "fastfetch":
      case "neofetch":
        setShowFetch(true);
        break;
      case "uname -a":
        next.push({ text: `Linux ${SYSTEM_PROFILE.host} ${SYSTEM_PROFILE.kernelShort}-1 #1 SMP PREEMPT_DYNAMIC x86_64 GNU/Linux` });
        break;
      case "whoami":
        next.push({ text: SYSTEM_PROFILE.user });
        break;
      case "pwd":
        next.push({ text: `/home/${SYSTEM_PROFILE.user}` });
        break;
      case "ls":
        next.push({ text: "Desktop  Documents  Downloads  Music  Pictures  Projects  .config", tone: "accent" });
        break;
      case "btop":
        props.onSpawnApp("btop");
        break;
      case "kitty":
        props.onSpawnApp("kitty");
        break;
      case "fondos":
        props.onAction("fondos");
        break;
      case "lock":
        props.onAction("lock");
        break;
      case "hyprctl monitors":
        next.push(
          { text: `Monitor ${SYSTEM_PROFILE.monitor} (ID 0):`, tone: "green" },
          { text: `  ${SYSTEM_PROFILE.monitorMode} at 0x0  scale: 1` },
          { text: `  description: ${SYSTEM_PROFILE.monitorModel}` },
          { text: "  vrr: true  directScanout: 2" },
        );
        break;
      case "hyprctl animations":
        next.push(
          { text: "bezier: fluid -> (0.16, 1.00, 0.30, 1.00)", tone: "green" },
          { text: "  windowsIn:   speed 3.00 · popin 88%" },
          { text: "  windowsOut:  speed 2.50 · popin 90%" },
          { text: "  windowsMove: speed 3.00" },
          { text: "  workspaces:  speed 3.20 · slide" },
        );
        break;
      default:
        next.push({ text: `zsh: command not found: ${cmd}`, tone: "muted" });
    }
    setLogs((prev) => [...prev, ...next]);
  };

  return (
    <div class="kitty-body" onClick={() => inputRef?.focus()}>
      {showFetch() && (
        <div class="fastfetch-grid">
          <div class="arch-logo-wrap">
            <svg class="arch-svg" viewBox="0 0 256 256" fill="none">
              <path
                d="M128 16C116 46 105 66 93 88c10 10 22 22 40 35-20-8-34-16-45-25-17 31-36 68-68 128 38-22 68-36 94-41-1-6-2-12-2-18 0-22 11-39 24-39 12 0 21 11 21 27 0 10-2 20-4 30 27 5 55 19 88 41-13-24-24-46-35-66-11-9-23-19-46-31 17 4 29 10 39 16-28-54-42-81-71-130z"
                fill="#52a8ff"
              />
            </svg>
            <span class="arch-tm">TM</span>
          </div>
          <div>
            <div class="ff-host">
              {SYSTEM_PROFILE.user}<span>@</span>{SYSTEM_PROFILE.host}
            </div>
            <div class="ff-row"><span class="k">OS</span><span class="v">{SYSTEM_PROFILE.os}</span></div>
            <div class="ff-row"><span class="k">Kernel</span><span class="v">{SYSTEM_PROFILE.kernel}</span></div>
            <div class="ff-row"><span class="k">Uptime</span><span class="v">3 hours, 40 mins</span></div>
            <div class="ff-row"><span class="k">Packages</span><span class="v">{SYSTEM_PROFILE.packages}</span></div>
            <div class="ff-row"><span class="k">Shell</span><span class="v">{SYSTEM_PROFILE.shell}</span></div>
            <div class="ff-row"><span class="k">Terminal</span><span class="v">{SYSTEM_PROFILE.terminal}</span></div>
            <div class="ff-row"><span class="k">WM</span><span class="v">{SYSTEM_PROFILE.wm}</span></div>
            <div class="ff-row"><span class="k">CPU</span><span class="v">{SYSTEM_PROFILE.cpuName}</span></div>
            <div class="ff-row"><span class="k">GPU</span><span class="v">{SYSTEM_PROFILE.gpuName}</span></div>
            <div class="ff-row">
              <span class="k">Memory</span>
              <span class="v">9.42 GiB / {SYSTEM_PROFILE.memTotalGb.toFixed(2)} GiB (<span class="hi">15%</span>)</span>
            </div>
            <div class="ff-row">
              <span class="k">Disk</span>
              <span class="v">{SYSTEM_PROFILE.diskUsedGb.toFixed(2)} GiB / {SYSTEM_PROFILE.diskTotalTb} (<span class="hi">{SYSTEM_PROFILE.diskPct}%</span>) - btrfs</span>
            </div>
          </div>
        </div>
      )}

      <For each={logs()}>
        {(entry) =>
          entry.cmd ? (
            <div class="term-cmd-echo">
              <span class="prompt-pill"><HomeIcon /> ~</span>
              <span class="prompt-chev">»</span>
              <span class="term-cmd-text">{entry.cmd}</span>
            </div>
          ) : (
            <div class={`term-line ${entry.tone ?? ""}`}>{entry.text}</div>
          )
        }
      </For>

      <form
        class="term-prompt-row"
        onSubmit={(e) => {
          e.preventDefault();
          runCmd(input());
          setInput("");
        }}
      >
        <span class="prompt-pill"><HomeIcon /> ~</span>
        <span class="prompt-chev">»</span>
        <input
          ref={inputRef}
          autofocus
          value={input()}
          onInput={(e) => setInput(e.currentTarget.value)}
          onKeyDown={(e) => {
            if (e.key === "ArrowUp") {
              e.preventDefault();
              const next = Math.min(history().length - 1, histIdx() + 1);
              if (next >= 0 && history()[next] !== undefined) {
                setHistIdx(next);
                setInput(history()[next]);
              }
            } else if (e.key === "ArrowDown") {
              e.preventDefault();
              const next = histIdx() - 1;
              setHistIdx(next);
              setInput(next >= 0 ? history()[next] : "");
            }
          }}
          spellcheck={false}
          autocomplete="off"
        />
        <span class="prompt-clock"><ClockIcon /> {nowClock()}</span>
      </form>
    </div>
  );
}
