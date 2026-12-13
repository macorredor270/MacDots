import { createMemo } from "solid-js";
import { evalBezier } from "../engine/dwindle";

export interface AnimConfig {
  speed: number; // deciseconds (3.0 = 300ms)
  blur: number;  // px
  gapsIn: number;
  x1: number;
  x2: number;
}

export interface AnimationLabProps {
  config: () => AnimConfig;
  onChange: (patch: Partial<AnimConfig>) => void;
  engineBackend: () => "wasm" | "ts";
}

export function AnimationLab(props: AnimationLabProps) {
  const curvePath = createMemo(() => {
    const { x1, x2 } = props.config();
    const pts: string[] = [];
    for (let i = 0; i <= 40; i++) {
      const t = i / 40;
      const y = evalBezier(t, x1, 1.0, x2, 1.0);
      const px = 12 + t * 216;
      const py = 108 - y * 92;
      pts.push(`${i === 0 ? "M" : "L"}${px.toFixed(1)},${py.toFixed(1)}`);
    }
    return pts.join(" ");
  });

  const luaSnippet = createMemo(() => {
    const c = props.config();
    return `hl.curve("fluid", { type = "bezier", points = { { ${c.x1.toFixed(2)}, 1.0 }, { ${c.x2.toFixed(2)}, 1.0 } } })
hl.animation({ leaf = "windowsIn",   enabled = true, speed = ${c.speed.toFixed(1)}, bezier = "fluid", style = "popin 88%" })
hl.animation({ leaf = "windowsMove", enabled = true, speed = ${c.speed.toFixed(1)}, bezier = "fluid" })
hl.animation({ leaf = "workspaces",  enabled = true, speed = ${(c.speed + 0.2).toFixed(1)}, bezier = "fluid", style = "slide" })`;
  });

  return (
    <div class="lab-grid">
      <div class="lab-card">
        <div style={{ display: "flex", "justify-content": "space-between", "align-items": "center" }}>
          <strong style={{ "font-size": "12.5px" }}>Curva Bezier · En vivo</strong>
          <span class="tech-badge ok">
            {props.engineBackend() === "wasm" ? "Rust/WASM" : "TS Engine"}
          </span>
        </div>

        <svg
          viewBox="0 0 240 120"
          style={{
            width: "100%",
            height: "112px",
            background: "rgba(0,0,0,0.28)",
            "border-radius": "8px",
            border: "1px solid rgba(255,255,255,0.07)",
          }}
        >
          <line x1="12" y1="108" x2="228" y2="108" stroke="rgba(255,255,255,0.12)" />
          <line x1="12" y1="16" x2="228" y2="16" stroke="rgba(255,255,255,0.08)" stroke-dasharray="3 3" />
          <path d={curvePath()} fill="none" stroke="#6ea8fe" stroke-width="2.5" stroke-linecap="round" />
        </svg>

        <div>
          <label>
            <span>Velocidad (`speed`)</span>
            <strong>{props.config().speed.toFixed(1)} ({Math.round(props.config().speed * 100)}ms)</strong>
          </label>
          <input
            type="range"
            min="1.0"
            max="5.5"
            step="0.1"
            value={props.config().speed}
            onInput={(e) => props.onChange({ speed: Number(e.currentTarget.value) })}
          />
        </div>

        <div>
          <label>
            <span>Liquid Glass Blur</span>
            <strong>{props.config().blur}px</strong>
          </label>
          <input
            type="range"
            min="4"
            max="30"
            step="1"
            value={props.config().blur}
            onInput={(e) => props.onChange({ blur: Number(e.currentTarget.value) })}
          />
        </div>

        <div>
          <label>
            <span>Gaps internos (`gaps_in`)</span>
            <strong>{props.config().gapsIn}px</strong>
          </label>
          <input
            type="range"
            min="0"
            max="20"
            step="1"
            value={props.config().gapsIn}
            onInput={(e) => props.onChange({ gapsIn: Number(e.currentTarget.value) })}
          />
        </div>
      </div>

      <div class="lab-card">
        <strong style={{ "font-size": "12.5px" }}>hyprland.lua generado</strong>
        <pre class="code-snippet">{luaSnippet()}</pre>
        <div style={{ display: "flex", gap: "8px", "margin-top": "auto" }}>
          <button
            class="dock-btn primary"
            onClick={() => props.onChange({ speed: 3.0, blur: 18, gapsIn: 8, x1: 0.16, x2: 0.3 })}
          >
            Preset Fluid (75Hz)
          </button>
          <button
            class="dock-btn"
            onClick={() => props.onChange({ speed: 1.5, blur: 22, gapsIn: 4, x1: 0.05, x2: 0.1 })}
          >
            Preset Snap
          </button>
        </div>
      </div>
    </div>
  );
}
