import { createSignal, For } from "solid-js";

export interface KittyWindowProps {
  onSpawnApp: (app: "kitty" | "lab" | "gallery") => void;
  engineBackend: () => "wasm" | "ts";
}

interface LogEntry {
  text: string;
  tone?: "muted" | "accent" | "green";
}

export function KittyWindow(props: KittyWindowProps) {
  const [input, setInput] = createSignal("");
  const [showFetch, setShowFetch] = createSignal(true);
  const [logs, setLogs] = createSignal<LogEntry[]>([
    { text: "Escribe 'help' para probar comandos (fastfetch, hyprctl, open lab, open gallery, clear).", tone: "muted" },
  ]);

  const runCmd = (raw: string) => {
    const cmd = raw.trim();
    if (!cmd) return;
    const next: LogEntry[] = [{ text: `~ » ${cmd}`, tone: "accent" }];

    switch (cmd.toLowerCase()) {
      case "help":
        next.push(
          { text: "Comandos disponibles:", tone: "green" },
          { text: "  fastfetch          Muestra info del sistema CachyOS" },
          { text: "  hyprctl animations Muestra las curvas y velocidades fluidas" },
          { text: "  open lab           Abre el laboratorio interactivo de animaciones" },
          { text: "  open gallery       Abre la galería de capturas reales" },
          { text: "  open kitty         Divide el layout Dwindle con otra terminal" },
          { text: "  clear              Limpia la terminal" },
        );
        break;
      case "clear":
        setShowFetch(false);
        setLogs([]);
        return;
      case "fastfetch":
      case "neofetch":
        setShowFetch(true);
        next.push({ text: "fastfetch renderizado arriba.", tone: "green" });
        break;
      case "hyprctl animations":
      case "hyprctl":
        next.push(
          { text: "bezier: fluid -> (0.16, 1.00, 0.30, 1.00)", tone: "green" },
          { text: "  windowsIn:   speed 3.00 · popin 88%" },
          { text: "  windowsOut:  speed 2.50 · popin 90%" },
          { text: "  windowsMove: speed 3.00 · enabled" },
          { text: "  workspaces:  speed 3.20 · slide" },
          { text: `  layout-core: ${props.engineBackend() === "wasm" ? "Rust/WASM" : "TypeScript (Rust-ready)"}` },
        );
        break;
      case "open lab":
        props.onSpawnApp("lab");
        next.push({ text: "Abriendo Animation Lab en layout Dwindle...", tone: "green" });
        break;
      case "open gallery":
        props.onSpawnApp("gallery");
        next.push({ text: "Abriendo galería de capturas reales...", tone: "green" });
        break;
      case "open kitty":
        props.onSpawnApp("kitty");
        next.push({ text: "Nueva ventana kitty añadida.", tone: "green" });
        break;
      default:
        next.push({ text: `zsh: command not found: ${cmd} (prueba 'help')`, tone: "muted" });
    }
    setLogs((prev) => [...prev, ...next]);
  };

  return (
    <div class="kitty-body">
      {showFetch() && (
        <div class="fastfetch-grid">
          <svg class="arch-svg" viewBox="0 0 256 256" fill="none">
            <path
              d="M128 16C116 46 105 66 93 88c10 10 22 22 40 35-20-8-34-16-45-25-17 31-36 68-68 128 38-22 68-36 94-41-1-6-2-12-2-18 0-22 11-39 24-39 12 0 21 11 21 27 0 10-2 20-4 30 27 5 55 19 88 41-13-24-24-46-35-66-11-9-23-19-46-31 17 4 29 10 39 16-28-54-42-81-71-130z"
              fill="#6ea8fe"
            />
          </svg>
          <div>
            <div class="ff-host">
              m1ke<span>@</span>cachyos
            </div>
            <div class="ff-row"><span class="k">OS</span><span class="v">CachyOS x86_64</span></div>
            <div class="ff-row"><span class="k">Kernel</span><span class="v">Linux 7.3.8-1-cachyos</span></div>
            <div class="ff-row"><span class="k">Packages</span><span class="v">858 (pacman)</span></div>
            <div class="ff-row"><span class="k">Shell</span><span class="v">zsh 5.9.2</span></div>
            <div class="ff-row"><span class="k">Terminal</span><span class="v">kitty 0.51.1</span></div>
            <div class="ff-row"><span class="k">WM</span><span class="v">Hyprland 0.57.2 (Wayland)</span></div>
            <div class="ff-row"><span class="k">CPU</span><span class="v">AMD Ryzen 5 5600 (12) @ 4.47 GHz</span></div>
            <div class="ff-row"><span class="k">GPU</span><span class="v">NVIDIA GeForce RTX 3050 [Discrete]</span></div>
            <div class="ff-row"><span class="k">Memory</span><span class="v">8.04 GiB / 31.24 GiB (<span class="hi">26%</span>)</span></div>
            <div class="ff-row"><span class="k">Disk</span><span class="v">28.92 GiB / 810.51 GiB (<span class="hi">4%</span>) - btrfs</span></div>
          </div>
        </div>
      )}

      <For each={logs()}>
        {(entry) => <div class={`term-line ${entry.tone ?? ""}`}>{entry.text}</div>}
      </For>

      <form
        class="term-prompt-row"
        onSubmit={(e) => {
          e.preventDefault();
          runCmd(input());
          setInput("");
        }}
      >
        <span class="prompt-pill">⌂ ~</span>
        <span class="prompt-chev">»</span>
        <input
          value={input()}
          onInput={(e) => setInput(e.currentTarget.value)}
          placeholder="escribe 'help' o 'hyprctl animations'..."
          spellcheck={false}
          autocomplete="off"
        />
        <span class="prompt-clock">01:25</span>
      </form>
    </div>
  );
}
