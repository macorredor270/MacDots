import { createSignal, For, onCleanup, onMount } from "solid-js";
import { Tabs } from "@kobalte/core/tabs";
import gsap from "gsap";
import { CodeBlock } from "../components/CodeBlock";

interface RepoFile {
  id: string;
  path: string;
  lang: "lua" | "css" | "ini" | "bash";
  langLabel: string;
  summary: string;
  code: string;
}

const FILES: RepoFile[] = [
  {
    id: "hypr",
    path: "config/hypr/hyprland.lua",
    lang: "lua",
    langLabel: "Lua · Hyprland 0.57",
    summary: "Curva fluid calibrada al refresco del panel, windowsMove activo, render scheduling y detección automática de NVIDIA.",
    code: `-- Curva fluida calibrada al refresco del monitor
hl.curve("fluid", { type = "bezier", points = { { 0.16, 1.0 }, { 0.30, 1.0 } } })
hl.animation({ leaf = "windowsIn",   enabled = true, speed = 3.0, bezier = "fluid", style = "popin 88%" })
hl.animation({ leaf = "windowsOut",  enabled = true, speed = 2.5, bezier = "fluid", style = "popin 90%" })
hl.animation({ leaf = "windowsMove", enabled = true, speed = 3.0, bezier = "fluid" })
hl.animation({ leaf = "workspaces",  enabled = true, speed = 3.2, bezier = "fluid", style = "slide" })

render = {
    direct_scanout = 2,
    new_render_scheduling = true,
}

cursor = {
    no_hardware_cursors = has_nvidia and 1 or 2,
}`,
  },
  {
    id: "css",
    path: "style.css",
    lang: "css",
    langLabel: "CSS · GTK4",
    summary: "Una sola fuente de verdad (Geist + Liquid Glass) con fallbacks de reduced-motion y reduced-transparency.",
    code: `:root {
  --fg-primary: #ededed;
  --fg-secondary: #a0a0a0;
  --glass-bar: rgba(16, 16, 20, 0.92);
  --glass-popover: rgba(16, 16, 20, 0.97);
  --glass-lock: rgba(16, 16, 20, 0.86);
  --border-default: rgba(255, 255, 255, 0.08);
  --glass-inset: inset 0 1px 0 rgba(255, 255, 255, 0.06);
  --ease-out: cubic-bezier(0.22, 1, 0.36, 1);
}`,
  },
  {
    id: "kitty",
    path: "config/kitty/kitty.conf",
    lang: "ini",
    langLabel: "Kitty",
    summary: "Terminal acelerada por GPU con JetBrains Mono 11.5pt, opacidad 0.80, sync_to_monitor y paleta Geist Dark.",
    code: `font_family          JetBrainsMono Nerd Font
font_size            11.5
window_padding_width 12
background           #0e0e12
background_opacity   0.80
sync_to_monitor      yes
repaint_delay        8
cursor_shape         beam`,
  },
  {
    id: "rust",
    path: "Cargo.toml",
    lang: "ini",
    langLabel: "Rust Workspace",
    summary: "Tres crates nativos compilados con LTO y strip: shell-core (telemetría), instalador (despliegue) y mac (utilidades).",
    code: `[workspace]
members = ["crates/shell-core", "crates/instalador", "crates/mac"]
resolver = "2"

[profile.release]
opt-level = "s"
lto = true
codegen-units = 1
strip = true`,
  },
];

const MODULES = [
  ["config/hypr/", "Compositor Hyprland 0.57 en Lua, perfil por equipo (equipo.lua), hypridle y reglas Liquid Glass por namespace."],
  ["src/", "Shell en AGS/GTK4: barra de 3 islas, popovers de calendario/MPRIS/sistema/red, LockScreen de 3 columnas y Fondos."],
  ["crates/shell-core", "Daemon en Rust que emite métricas de CPU, temperatura, RAM, disco, volumen y red en JSON por stdout."],
  ["crates/instalador", "Instalador idempotente en Rust con detección de GPU, respaldos automáticos y modo --simular."],
];

export function ArchPage() {
  let rootRef: HTMLDivElement | undefined;
  const [selected, setSelected] = createSignal("hypr");

  onMount(() => {
    if (!rootRef) return;
    const ctx = gsap.context(() => {
      gsap.fromTo(
        "[data-reveal]",
        { y: 14, opacity: 0 },
        { y: 0, opacity: 1, duration: 0.45, stagger: 0.06, ease: "power3.out", clearProps: "transform" },
      );
    }, rootRef);
    onCleanup(() => ctx.revert());
  });

  const file = () => FILES.find((f) => f.id === selected()) ?? FILES[0];

  return (
    <div ref={rootRef}>
      <div class="subpage-head" data-reveal>
        <div>
          <div class="hero-meta">macdots / ARQUITECTURA</div>
          <h1>Código real del repositorio</h1>
          <p>Inspecciona directamente la configuración que gobierna el compositor, la shell GTK4 y los crates en Rust.</p>
        </div>
      </div>

      <div data-reveal>
        <Tabs value={selected()} onChange={setSelected} class="kb-tabs" style={{ "margin-bottom": "16px" }}>
          <Tabs.List class="kb-tabs-list">
            <For each={FILES}>
              {(f) => (
                <Tabs.Trigger value={f.id} class="kb-tab-trigger">
                  {f.path}
                </Tabs.Trigger>
              )}
            </For>
            <Tabs.Indicator class="kb-tab-indicator" />
          </Tabs.List>
        </Tabs>

        <p class="arch-file-desc">{file().summary}</p>
        <CodeBlock title={file().path} lang={file().lang} langLabel={file().langLabel} code={file().code} />
      </div>

      <section class="block" data-reveal>
        <div class="block-head">
          <h2>Estructura del monorepo</h2>
          <p>Cada capa desacoplada y sin dependencias cruzadas.</p>
        </div>
        <div class="spec-table">
          <For each={MODULES}>
            {([path, desc]) => (
              <div class="spec-tr">
                <code>{path}</code>
                <span>{desc}</span>
              </div>
            )}
          </For>
        </div>
      </section>
    </div>
  );
}
