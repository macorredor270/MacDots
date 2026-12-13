import { createMemo, createSignal, For, onCleanup } from "solid-js";
import { evalBezier } from "../engine/dwindle";

interface CodeLine {
  tokens: [string, "kw" | "str" | "num" | "cmt" | "fn" | "prop" | "plain"][];
}

interface RepoFile {
  id: string;
  path: string;
  lang: string;
  summary: string;
  lines: CodeLine[];
}

const FILES: RepoFile[] = [
  {
    id: "hypr",
    path: "config/hypr/hyprland.lua",
    lang: "Lua · Hyprland 0.57",
    summary: "Curva fluid calibrada al refresco del panel, windowsMove activo, render scheduling y detección automática de NVIDIA.",
    lines: [
      { tokens: [["-- Curva fluida calibrada al refresco del monitor", "cmt"]] },
      { tokens: [["hl", "prop"], [".", "plain"], ["curve", "fn"], ["(", "plain"], ['"fluid"', "str"], [", { type = ", "plain"], ['"bezier"', "str"], [", points = { { ", "plain"], ["0.16", "num"], [", ", "plain"], ["1.0", "num"], [" }, { ", "plain"], ["0.30", "num"], [", ", "plain"], ["1.0", "num"], [" } } })", "plain"]] },
      { tokens: [["hl", "prop"], [".", "plain"], ["animation", "fn"], ["({ leaf = ", "plain"], ['"windowsIn"', "str"], [",   speed = ", "plain"], ["3.0", "num"], [", bezier = ", "plain"], ['"fluid"', "str"], [", style = ", "plain"], ['"popin 88%"', "str"], [" })", "plain"]] },
      { tokens: [["hl", "prop"], [".", "plain"], ["animation", "fn"], ["({ leaf = ", "plain"], ['"windowsOut"', "str"], [",  speed = ", "plain"], ["2.5", "num"], [", bezier = ", "plain"], ['"fluid"', "str"], [", style = ", "plain"], ['"popin 90%"', "str"], [" })", "plain"]] },
      { tokens: [["hl", "prop"], [".", "plain"], ["animation", "fn"], ["({ leaf = ", "plain"], ['"windowsMove"', "str"], [", speed = ", "plain"], ["3.0", "num"], [", bezier = ", "plain"], ['"fluid"', "str"], [" })", "plain"]] },
      { tokens: [["hl", "prop"], [".", "plain"], ["animation", "fn"], ["({ leaf = ", "plain"], ['"workspaces"', "str"], [",  speed = ", "plain"], ["3.2", "num"], [", bezier = ", "plain"], ['"fluid"', "str"], [", style = ", "plain"], ['"slide"', "str"], [" })", "plain"]] },
      { tokens: [["", "plain"]] },
      { tokens: [["render", "kw"], [" = { direct_scanout = ", "plain"], ["2", "num"], [", new_render_scheduling = ", "plain"], ["true", "kw"], [" }", "plain"]] },
      { tokens: [["cursor", "kw"], [" = { no_hardware_cursors = has_nvidia ", "plain"], ["and", "kw"], [" ", "plain"], ["1", "num"], [" ", "plain"], ["or", "kw"], [" ", "plain"], ["2", "num"], [" }", "plain"]] },
    ],
  },
  {
    id: "css",
    path: "style.css",
    lang: "CSS · GTK4",
    summary: "Una sola fuente de verdad (Geist + Liquid Glass) con fallbacks de reduced-motion y reduced-transparency.",
    lines: [
      { tokens: [[":root", "kw"], [" {", "plain"]] },
      { tokens: [["  --fg-primary", "prop"], [": ", "plain"], ["#ededed", "str"], [";", "plain"]] },
      { tokens: [["  --glass-bar", "prop"], [": ", "plain"], ["rgba(16, 16, 20, 0.92)", "num"], [";", "plain"]] },
      { tokens: [["  --glass-popover", "prop"], [": ", "plain"], ["rgba(16, 16, 20, 0.97)", "num"], [";", "plain"]] },
      { tokens: [["  --glass-lock", "prop"], [": ", "plain"], ["rgba(16, 16, 20, 0.86)", "num"], [";", "plain"]] },
      { tokens: [["  --border-default", "prop"], [": ", "plain"], ["rgba(255, 255, 255, 0.08)", "num"], [";", "plain"]] },
      { tokens: [["  --ease-out", "prop"], [": ", "plain"], ["cubic-bezier(0.22, 1, 0.36, 1)", "fn"], [";", "plain"]] },
      { tokens: [["}", "plain"]] },
    ],
  },
  {
    id: "kitty",
    path: "config/kitty/kitty.conf",
    lang: "Kitty",
    summary: "Terminal acelerada por GPU con JetBrains Mono 11.5pt, opacidad 0.80, sync_to_monitor y paleta Geist Dark.",
    lines: [
      { tokens: [["# Ventana Geist + Liquid Glass", "cmt"]] },
      { tokens: [["font_family", "prop"], ["          ", "plain"], ["JetBrainsMono Nerd Font", "str"]] },
      { tokens: [["font_size", "prop"], ["            ", "plain"], ["11.5", "num"]] },
      { tokens: [["background", "prop"], ["           ", "plain"], ["#0e0e12", "str"]] },
      { tokens: [["background_opacity", "prop"], ["   ", "plain"], ["0.80", "num"]] },
      { tokens: [["sync_to_monitor", "prop"], ["      ", "plain"], ["yes", "kw"]] },
      { tokens: [["cursor_shape", "prop"], ["         ", "plain"], ["beam", "kw"]] },
    ],
  },
  {
    id: "rust",
    path: "Cargo.toml",
    lang: "Rust Workspace",
    summary: "Tres crates nativos con LTO y strip: shell-core (telemetría), instalador (despliegue) y mac (utilidades).",
    lines: [
      { tokens: [["[workspace]", "kw"]] },
      { tokens: [["members", "prop"], [" = [", "plain"], ['"crates/shell-core"', "str"], [", ", "plain"], ['"crates/instalador"', "str"], [", ", "plain"], ['"crates/mac"', "str"], ["]", "plain"]] },
      { tokens: [["resolver", "prop"], [" = ", "plain"], ['"2"', "str"]] },
      { tokens: [["", "plain"]] },
      { tokens: [["[profile.release]", "kw"]] },
      { tokens: [["opt-level", "prop"], [" = ", "plain"], ['"s"', "str"]] },
      { tokens: [["lto", "prop"], [" = ", "plain"], ["true", "kw"]] },
      { tokens: [["strip", "prop"], [" = ", "plain"], ["true", "kw"]] },
    ],
  },
];

export function ArchPage() {
  const [selected, setSelected] = createSignal(0);
  const [curveMode, setCurveMode] = createSignal<"fluid" | "snap">("fluid");
  const [progress, setProgress] = createSignal(1);
  const [splitOpen, setSplitOpen] = createSignal(true);
  let raf = 0;

  onCleanup(() => cancelAnimationFrame(raf));

  const file = () => FILES[selected()];

  const params = () =>
    curveMode() === "fluid"
      ? { x1: 0.16, y1: 1.0, x2: 0.3, y2: 1.0, ms: 320, label: "fluid · 300ms" }
      : { x1: 0.05, y1: 0.9, x2: 0.1, y2: 1.0, ms: 150, label: "snap · 150ms" };

  // Coordenadas del gráfico SVG (viewBox 0 0 420 210)
  const gx = (t: number) => 36 + t * 356;
  const gy = (y: number) => 176 - y * 144;

  const curvePath = createMemo(() => {
    const p = params();
    const pts: string[] = [];
    for (let i = 0; i <= 48; i++) {
      const t = i / 48;
      const y = evalBezier(t, p.x1, p.y1, p.x2, p.y2);
      pts.push(`${i === 0 ? "M" : "L"}${gx(t).toFixed(1)},${gy(y).toFixed(1)}`);
    }
    return pts.join(" ");
  });

  const areaPath = createMemo(() => `${curvePath()} L${gx(1)},${gy(0)} L${gx(0)},${gy(0)} Z`);

  const playheadY = createMemo(() => {
    const p = params();
    return evalBezier(progress(), p.x1, p.y1, p.x2, p.y2);
  });

  const runPreview = () => {
    cancelAnimationFrame(raf);
    setSplitOpen((s) => !s);
    const dur = params().ms;
    const start = performance.now();
    const step = (now: number) => {
      const t = Math.min(1, (now - start) / dur);
      setProgress(t);
      if (t < 1) raf = requestAnimationFrame(step);
    };
    setProgress(0);
    raf = requestAnimationFrame(step);
  };

  return (
    <div class="page-enter">
      <div class="subpage-head">
        <div>
          <div class="hero-meta">02 / ARQUITECTURA</div>
          <h1>Código real del monorepo</h1>
          <p>Inspecciona los archivos que gobiernan Hyprland, la shell GTK4 y las utilidades en Rust.</p>
        </div>
      </div>

      <div class="explorer-layout">
        <div class="explorer-list">
          <For each={FILES}>
            {(f, i) => (
              <button
                class="explorer-item"
                classList={{ active: selected() === i() }}
                onClick={() => setSelected(i())}
              >
                <strong>{f.path}</strong>
                <span>{f.lang}</span>
              </button>
            )}
          </For>
        </div>

        <div class="code-panel">
          <div class="code-panel-bar">
            <span>{file().path}</span>
            <span>{file().lang}</span>
          </div>
          <p class="code-summary">{file().summary}</p>
          <pre class="lua-code numbered">
            <For each={file().lines}>
              {(line, idx) => (
                <div class="code-ln">
                  <span class="ln-num">{idx() + 1}</span>
                  <span>
                    <For each={line.tokens}>
                      {([txt, cls]) => <span class={`tok-${cls}`}>{txt}</span>}
                    </For>
                  </span>
                </div>
              )}
            </For>
          </pre>
        </div>
      </div>

      <section class="block">
        <div class="block-head">
          <h2>Estudio de animaciones Hyprland</h2>
          <p>Compara cómo se comporta el layout Dwindle real con la curva <code>fluid</code> frente a la antigua <code>snap</code>.</p>
        </div>

        <div class="studio-grid">
          {/* Izquierda: Gráfica Bezier con ejes, tangentes y playhead en vivo */}
          <div class="studio-card">
            <div class="studio-bar">
              <div class="stage-tabs">
                <button
                  class="stage-tab"
                  classList={{ active: curveMode() === "fluid" }}
                  onClick={() => { setCurveMode("fluid"); runPreview(); }}
                >
                  fluid · 300ms
                </button>
                <button
                  class="stage-tab"
                  classList={{ active: curveMode() === "snap" }}
                  onClick={() => { setCurveMode("snap"); runPreview(); }}
                >
                  snap · 150ms
                </button>
              </div>
              <button class="btn-primary" onClick={runPreview}>Simular split</button>
            </div>

            <svg viewBox="0 0 420 210" class="studio-svg">
              <defs>
                <linearGradient id="curveFill" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stop-color="#52a8ff" stop-opacity="0.28" />
                  <stop offset="100%" stop-color="#52a8ff" stop-opacity="0.0" />
                </linearGradient>
              </defs>

              {/* Rejilla de coordenadas */}
              <For each={[0, 0.25, 0.5, 0.75, 1]}>
                {(v) => (
                  <>
                    <line x1={gx(0)} y1={gy(v)} x2={gx(1)} y2={gy(v)} stroke="rgba(255,255,255,0.06)" />
                    <line x1={gx(v)} y1={gy(0)} x2={gx(v)} y2={gy(1)} stroke="rgba(255,255,255,0.05)" />
                  </>
                )}
              </For>

              {/* Líneas tangentes a los puntos de control P1 y P2 */}
              <line x1={gx(0)} y1={gy(0)} x2={gx(params().x1)} y2={gy(params().y1)} stroke="rgba(82,168,255,0.45)" stroke-dasharray="3 3" />
              <line x1={gx(1)} y1={gy(1)} x2={gx(params().x2)} y2={gy(params().y2)} stroke="rgba(82,168,255,0.45)" stroke-dasharray="3 3" />
              <circle cx={gx(params().x1)} cy={gy(params().y1)} r="4" fill="#52a8ff" />
              <circle cx={gx(params().x2)} cy={gy(params().y2)} r="4" fill="#52a8ff" />

              {/* Área y curva */}
              <path d={areaPath()} fill="url(#curveFill)" />
              <path d={curvePath()} fill="none" stroke="#ededed" stroke-width="2.5" stroke-linecap="round" />

              {/* Playhead en vivo */}
              <circle cx={gx(progress())} cy={gy(playheadY())} r="5.5" fill="#52a8ff" stroke="#ffffff" stroke-width="2" />

              {/* Etiquetas de ejes */}
              <text x="10" y="36" fill="#666" font-size="10" font-family="JetBrains Mono">100%</text>
              <text x="16" y="180" fill="#666" font-size="10" font-family="JetBrains Mono">0%</text>
              <text x="36" y="198" fill="#666" font-size="10" font-family="JetBrains Mono">0ms</text>
              <text x="356" y="198" fill="#666" font-size="10" font-family="JetBrains Mono">{params().ms}ms</text>
            </svg>
          </div>

          {/* Derecha: Mini-Hyprland real animando windowsMove + popin 88% */}
          <div class="studio-card">
            <div class="studio-bar">
              <span class="studio-lbl">Vista previa Dwindle ({params().label})</span>
              <span class="studio-lbl">{splitOpen() ? "2 ventanas" : "1 ventana"}</span>
            </div>

            <div class="mini-hypr">
              <div class="mini-bar">
                <span class="mini-pill" style={{ width: "68px" }} />
                <span class="mini-pill" style={{ width: "44px" }} />
                <span class="mini-pill" style={{ width: "60px" }} />
              </div>

              <div class="mini-canvas">
                <div
                  class="mini-win primary"
                  style={{
                    width: splitOpen() ? "calc(50% - 4px)" : "100%",
                    transition: `width ${params().ms}ms cubic-bezier(${params().x1}, ${params().y1}, ${params().x2}, ${params().y2})`,
                  }}
                >
                  <div class="mini-win-inner">
                    <span class="mini-tag">kitty</span>
                    <div class="mini-lines">
                      <span style={{ width: "62%" }} />
                      <span style={{ width: "44%" }} />
                      <span style={{ width: "52%" }} />
                    </div>
                  </div>
                </div>

                <div
                  class="mini-win secondary"
                  style={{
                    opacity: splitOpen() ? 1 : 0,
                    transform: splitOpen() ? "scale(1)" : "scale(0.88)",
                    transition: `transform ${params().ms}ms cubic-bezier(${params().x1}, ${params().y1}, ${params().x2}, ${params().y2}), opacity ${params().ms}ms ease-out`,
                  }}
                >
                  <div class="mini-win-inner">
                    <span class="mini-tag">btop++</span>
                    <div class="mini-lines">
                      <span style={{ width: "78%" }} />
                      <span style={{ width: "35%" }} />
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>
    </div>
  );
}
