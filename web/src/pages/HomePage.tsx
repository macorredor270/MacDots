import { createMemo, createSignal, For, Show } from "solid-js";
import { Check, Copy, Expand, Monitor, Terminal } from "../components/Icons";

export type RouteId = "home" | "arquitectura" | "atajos" | "instalar";

export interface HomePageProps {
  onNavigate: (r: RouteId) => void;
  onOpenSim: () => void;
  onLightbox: (src: string) => void;
}

type Category = "all" | "desktop" | "terminal";

const VIEWS = [
  {
    cat: "terminal" as const,
    label: "Terminal Kitty",
    caption: "kitty 0.51 · JetBrains Mono 11.5pt · borde 45° · blur 2 pasadas",
    src: "/assets/shot-waves-kitty.jpg",
    specs: ["1920×1080", "JetBrains Mono", "Blur 2 passes"],
  },
  {
    cat: "desktop" as const,
    label: "Ondas azules",
    caption: "Barra TypeTest 3 islas · Apple Page Control · awww-daemon",
    src: "/assets/wallpaper-waves.jpg",
    specs: ["34px barra", "gaps_out 8px", "Geist Dark"],
  },
  {
    cat: "desktop" as const,
    label: "Lago alpino",
    caption: "Liquid Glass sobre fotografía · contraste ≥ 4.5:1 · 75 Hz",
    src: "/assets/shot-desktop.jpg",
    specs: ["awww-daemon", "Liquid Glass", "75 Hz"],
  },
  {
    cat: "terminal" as const,
    label: "Liquid Glass",
    caption: "Traslucidez #0e0e12 al 80 % con prompt powerline zsh",
    src: "/assets/shot-terminal.jpg",
    specs: ["kitty 0.51", "zsh 5.9", "btrfs"],
  },
];

const QUICK_CMD = "git clone https://github.com/m1ke/TypeTest.git ~/TypeTest && cd ~/TypeTest && cargo run --release -p instalador";

export function HomePage(props: HomePageProps) {
  const [activeView, setActiveView] = createSignal(0);
  const [cat, setCat] = createSignal<Category>("all");
  const [copied, setCopied] = createSignal(false);

  const current = () => VIEWS[activeView()];
  const filteredShots = createMemo(() =>
    cat() === "all" ? VIEWS : VIEWS.filter((v) => v.cat === cat()),
  );

  const copy = () => {
    navigator.clipboard?.writeText(QUICK_CMD).catch(() => {});
    setCopied(true);
    setTimeout(() => setCopied(false), 1600);
  };

  return (
    <div class="page-enter">
      <section class="hero-block">
        <div class="hero-header">
          <div class="hero-meta">Arch Linux · Hyprland 0.57 · GTK4 · Rust</div>
          <h1>Un escritorio rápido, limpio y tuyo.</h1>
          <p>
            Monorepo completo sobre Hyprland en Lua con shell propia en GTK4/TypeScript (barra de 3 islas,
            popovers, bloqueo y fondos) y herramientas nativas en Rust.
          </p>

          <div class="hero-cta-row">
            <button class="btn-primary lg" onClick={props.onOpenSim}>
              <Monitor size={16} />
              <span>Abrir escritorio en vivo</span>
            </button>
            <button class="cmd-pill" onClick={copy} title="Copiar comando completo">
              <Terminal size={14} />
              <code>cargo run --release -p instalador</code>
              <Show when={copied()} fallback={<Copy size={14} />}>
                <Check size={14} />
              </Show>
            </button>
          </div>
        </div>

        <div class="stage-card">
          <div class="stage-viewport" onClick={() => props.onLightbox(current().src)}>
            <img src={current().src} alt={current().label} />
            <button
              class="stage-zoom"
              type="button"
              aria-label="Ampliar"
              onClick={(e) => {
                e.stopPropagation();
                props.onLightbox(current().src);
              }}
            >
              <Expand size={15} />
            </button>
          </div>
          <div class="stage-footer">
            <div class="stage-tabs" role="tablist">
              <For each={VIEWS}>
                {(v, i) => (
                  <button
                    class="stage-tab"
                    classList={{ active: activeView() === i() }}
                    onClick={() => setActiveView(i())}
                  >
                    {v.label}
                  </button>
                )}
              </For>
            </div>
            <span class="stage-caption">{current().caption}</span>
          </div>
        </div>
      </section>

      {/* Galería unificada en la homepage */}
      <section class="block">
        <div class="subpage-head" style={{ "margin-bottom": "24px" }}>
          <div>
            <h2 style={{ "font-size": "clamp(22px, 3vw, 28px)", "font-weight": 600, "letter-spacing": "-0.025em" }}>
              Capturas del entorno
            </h2>
            <p style={{ "margin-top": "6px" }}>Pulsa en cualquier vista para ampliarla a resolución nativa.</p>
          </div>
          <div class="stage-tabs">
            <button class="stage-tab" classList={{ active: cat() === "all" }} onClick={() => setCat("all")}>Todas</button>
            <button class="stage-tab" classList={{ active: cat() === "desktop" }} onClick={() => setCat("desktop")}>Escritorio</button>
            <button class="stage-tab" classList={{ active: cat() === "terminal" }} onClick={() => setCat("terminal")}>Terminal</button>
          </div>
        </div>

        <div class="gallery-full-grid">
          <For each={filteredShots()}>
            {(item) => (
              <article class="gal-card">
                <div class="gal-img-wrap" onClick={() => props.onLightbox(item.src)}>
                  <img src={item.src} alt={item.label} loading="lazy" />
                  <button class="stage-zoom" type="button" aria-label="Ampliar">
                    <Expand size={15} />
                  </button>
                </div>
                <div class="gal-body">
                  <h3>{item.label}</h3>
                  <p>{item.caption}</p>
                  <div class="gal-tags">
                    <For each={item.specs}>{(t) => <span>{t}</span>}</For>
                  </div>
                </div>
              </article>
            )}
          </For>
        </div>
      </section>

      {/* Accesos directos a las 3 páginas técnicas */}
      <section class="block">
        <div class="bento-grid">
          <button class="bento-card span-2" onClick={() => props.onNavigate("arquitectura")}>
            <div class="bento-top">
              <span class="bento-kicker">HYPRLAND 0.57 LUA</span>
              <span class="route-link">Explorar código →</span>
            </div>
            <h3>Arquitectura y Estudio de animaciones</h3>
            <p>Inspecciona el código real del monorepo y prueba en vivo la curva Bezier sobre ventanas Dwindle.</p>
            <div class="bento-code-preview">
              <span><i class="tok-prop">hl</i>.<i class="tok-fn">curve</i>(<i class="tok-str">"fluid"</i>, &#123; <i class="tok-num">0.16</i>, <i class="tok-num">1.0</i>, <i class="tok-num">0.30</i>, <i class="tok-num">1.0</i> &#125;)</span>
              <span><i class="tok-kw">render</i> = &#123; direct_scanout = <i class="tok-num">2</i>, new_render_scheduling = <i class="tok-kw">true</i> &#125;</span>
            </div>
          </button>

          <button class="bento-card" onClick={() => props.onNavigate("atajos")}>
            <div class="bento-top">
              <span class="bento-kicker">21 ATAJOS</span>
              <span class="route-link">Ver mapa →</span>
            </div>
            <h3>Control por teclado</h3>
            <p>Buscador instantáneo y filtros por ventanas, workspaces, audio y capturas.</p>
            <div class="bento-keys">
              <kbd class="keycap">SUPER</kbd><span>+</span><kbd class="keycap">↵</kbd>
              <kbd class="keycap">SUPER</kbd><span>+</span><kbd class="keycap">V</kbd>
            </div>
          </button>

          <button class="bento-card span-3" onClick={() => props.onNavigate("instalar")}>
            <div class="bento-top">
              <span class="bento-kicker">RUST INSTALLER</span>
              <span class="route-link">Ir a instalación →</span>
            </div>
            <h3>Despliegue automático con respaldos</h3>
            <p>Detecta tu GPU (AMD/Intel o NVIDIA), genera <code>equipo.lua</code>, compila <code>shell-core</code> y enlaza todo en un solo paso.</p>
            <div class="bento-code-preview">
              <span><i class="tok-cmt">$</i> <i class="tok-fn">cargo</i> run --release -p <i class="tok-str">instalador</i></span>
              <span><i class="tok-str">✓</i> respaldos creados · <i class="tok-str">✓</i> equipo.lua generado · <i class="tok-str">✓</i> hyprctl reload ok</span>
            </div>
          </button>
        </div>
      </section>
    </div>
  );
}
