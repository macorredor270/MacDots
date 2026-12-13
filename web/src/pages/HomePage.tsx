import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { Tabs } from "@kobalte/core/tabs";
import gsap from "gsap";
import { Check, Copy, Expand, Monitor, Terminal } from "../components/Icons";
import { CodeBlock } from "../components/CodeBlock";

export type RouteId = "home" | "arquitectura" | "atajos" | "instalar";

export interface HomePageProps {
  onNavigate: (r: RouteId) => void;
  onOpenSim: () => void;
  onLightbox: (src: string) => void;
}

const VIEWS = [
  {
    id: "kitty",
    cat: "terminal" as const,
    label: "Terminal Kitty",
    caption: "kitty 0.51 · JetBrains Mono 11.5pt · borde 45° · blur 2 pasadas",
    src: "/assets/shot-waves-kitty.jpg",
    specs: ["1920×1080", "JetBrains Mono", "Blur 2 passes"],
  },
  {
    id: "waves",
    cat: "desktop" as const,
    label: "Ondas azules",
    caption: "Barra de 3 islas · Apple Page Control · awww-daemon",
    src: "/assets/wallpaper-waves.jpg",
    specs: ["34px barra", "gaps_out 8px", "Geist Dark"],
  },
  {
    id: "lake",
    cat: "desktop" as const,
    label: "Lago alpino",
    caption: "Liquid Glass sobre fotografía · contraste ≥ 4.5:1 · 75 Hz",
    src: "/assets/shot-desktop.jpg",
    specs: ["awww-daemon", "Liquid Glass", "75 Hz"],
  },
  {
    id: "glass",
    cat: "terminal" as const,
    label: "Liquid Glass",
    caption: "Traslucidez #0e0e12 al 80 % con prompt powerline zsh",
    src: "/assets/shot-terminal.jpg",
    specs: ["kitty 0.51", "zsh 5.9", "btrfs"],
  },
];

const QUICK_CMD = "git clone https://github.com/m1ke/macdots.git ~/macdots && cd ~/macdots && cargo run --release -p instalador";

const HERO_SNIPPET = `hl.curve("fluid", { type = "bezier", points = { { 0.16, 1.0 }, { 0.30, 1.0 } } })
hl.animation({ leaf = "windowsMove", enabled = true, speed = 3.0, bezier = "fluid" })
render = { direct_scanout = 2, new_render_scheduling = true }`;

export function HomePage(props: HomePageProps) {
  let rootRef: HTMLDivElement | undefined;
  const [activeTab, setActiveTab] = createSignal("kitty");
  const [cat, setCat] = createSignal("all");
  const [copied, setCopied] = createSignal(false);

  onMount(() => {
    if (!rootRef) return;
    const ctx = gsap.context(() => {
      gsap.fromTo(
        "[data-reveal]",
        { y: 16, opacity: 0 },
        { y: 0, opacity: 1, duration: 0.5, stagger: 0.07, ease: "power3.out", clearProps: "transform" },
      );
    }, rootRef);
    onCleanup(() => ctx.revert());
  });

  const current = createMemo(() => VIEWS.find((v) => v.id === activeTab()) ?? VIEWS[0]);
  const filteredShots = createMemo(() =>
    cat() === "all" ? VIEWS : VIEWS.filter((v) => v.cat === cat()),
  );

  const copy = () => {
    navigator.clipboard?.writeText(QUICK_CMD).catch(() => {});
    setCopied(true);
    setTimeout(() => setCopied(false), 1600);
  };

  return (
    <div ref={rootRef}>
      <section class="hero-block">
        <div class="hero-header" data-reveal>
          <div class="hero-meta">macdots · Arch Linux · Hyprland 0.57 · GTK4 · Rust</div>
          <h1>Un escritorio rápido, limpio y tuyo.</h1>
          <p>
            Configuración completa de Hyprland en Lua, shell propia en GTK4/TypeScript (barra de 3 islas,
            popovers, pantalla de bloqueo y selector de fondos) y herramientas nativas en Rust.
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

        <div class="stage-card" data-reveal>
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
            <Tabs value={activeTab()} onChange={setActiveTab} class="kb-tabs">
              <Tabs.List class="kb-tabs-list">
                <For each={VIEWS}>
                  {(v) => (
                    <Tabs.Trigger value={v.id} class="kb-tab-trigger">
                      {v.label}
                    </Tabs.Trigger>
                  )}
                </For>
                <Tabs.Indicator class="kb-tab-indicator" />
              </Tabs.List>
            </Tabs>
            <span class="stage-caption">{current().caption}</span>
          </div>
        </div>
      </section>

      <section class="block" data-reveal>
        <div class="subpage-head" style={{ "margin-bottom": "24px" }}>
          <div>
            <h2 style={{ "font-size": "clamp(22px, 3vw, 28px)", "font-weight": 600, "letter-spacing": "-0.025em" }}>
              Capturas del entorno
            </h2>
            <p style={{ "margin-top": "6px" }}>Pulsa en cualquier vista para abrirla a resolución nativa.</p>
          </div>
          <Tabs value={cat()} onChange={setCat} class="kb-tabs">
            <Tabs.List class="kb-tabs-list">
              <Tabs.Trigger value="all" class="kb-tab-trigger">Todas</Tabs.Trigger>
              <Tabs.Trigger value="desktop" class="kb-tab-trigger">Escritorio</Tabs.Trigger>
              <Tabs.Trigger value="terminal" class="kb-tab-trigger">Terminal</Tabs.Trigger>
              <Tabs.Indicator class="kb-tab-indicator" />
            </Tabs.List>
          </Tabs>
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

      <section class="block" data-reveal>
        <div class="split-layout">
          <CodeBlock
            title="config/hypr/hyprland.lua"
            lang="lua"
            langLabel="Hyprland 0.57"
            code={HERO_SNIPPET}
          />

          <div class="quick-nav-list">
            <button class="qn-row" onClick={() => props.onNavigate("arquitectura")}>
              <div>
                <strong>Arquitectura y código fuente</strong>
                <span>hyprland.lua · style.css · kitty.conf · Rust workspace</span>
              </div>
              <span class="qn-arrow">→</span>
            </button>
            <button class="qn-row" onClick={() => props.onNavigate("atajos")}>
              <div>
                <strong>Mapa de atajos de teclado</strong>
                <span>21 bindings reales con buscador y filtros</span>
              </div>
              <span class="qn-arrow">→</span>
            </button>
            <button class="qn-row" onClick={() => props.onNavigate("instalar")}>
              <div>
                <strong>Guía de instalación</strong>
                <span>Instalador en Rust con perfil AMD/Intel o NVIDIA</span>
              </div>
              <span class="qn-arrow">→</span>
            </button>
          </div>
        </div>
      </section>
    </div>
  );
}
