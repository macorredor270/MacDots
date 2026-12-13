import { createSignal, onCleanup, onMount } from "solid-js";
import { Tabs } from "@kobalte/core/tabs";
import gsap from "gsap";
import { CodeBlock } from "../components/CodeBlock";

export function InstallPage() {
  let rootRef: HTMLDivElement | undefined;
  const [gpu, setGpu] = createSignal("amd");
  const [mode, setMode] = createSignal("real");

  onMount(() => {
    if (!rootRef) return;
    const ctx = gsap.context(() => {
      gsap.fromTo(
        "[data-reveal]",
        { y: 14, opacity: 0 },
        { y: 0, opacity: 1, duration: 0.45, stagger: 0.07, ease: "power3.out", clearProps: "transform" },
      );
    }, rootRef);
    onCleanup(() => ctx.revert());
  });

  const step1 = `git clone https://github.com/m1ke/macdots.git ~/macdots
cd ~/macdots`;

  const step2 = () =>
    mode() === "sim"
      ? `cargo run --release -p instalador -- --simular`
      : `cargo run --release -p instalador`;

  const equipoPreview = () =>
    gpu() === "nvidia"
      ? `-- Generado automáticamente para NVIDIA Wayland
hl.monitor({ output = "DP-1", mode = "preferred", position = "auto", scale = 1 })
-- En hyprland.lua se activan automáticamente:
-- LIBVA_DRIVER_NAME=nvidia · GBM_BACKEND=nvidia-drm · no_hardware_cursors = 1`
      : `-- Generado automáticamente para AMD / Intel (Mesa DRM)
hl.monitor({ output = "DP-1", mode = "preferred", position = "auto", scale = 1 })
-- Sin variables propietarias · Direct Scanout + VRR nativo`;

  const step3 = () =>
    gpu() === "nvidia"
      ? `cat /sys/module/nvidia_drm/parameters/modeset   # debe devolver Y
hyprctl reload && hyprctl configerrors`
      : `hyprctl monitors
hyprctl reload && hyprctl configerrors`;

  return (
    <div ref={rootRef}>
      <div class="subpage-head" data-reveal>
        <div>
          <div class="hero-meta">macdots / INSTALACIÓN</div>
          <h1>Despliegue automatizado</h1>
          <p>El crate <code>instalador</code> detecta tu hardware, respalda tus dotfiles actuales y genera <code>equipo.lua</code> automáticamente.</p>
        </div>
      </div>

      <div class="install-options" data-reveal>
        <div class="opt-group">
          <span class="opt-lbl">Tarjeta gráfica</span>
          <Tabs value={gpu()} onChange={setGpu} class="kb-tabs">
            <Tabs.List class="kb-tabs-list">
              <Tabs.Trigger value="amd" class="kb-tab-trigger">AMD / Intel</Tabs.Trigger>
              <Tabs.Trigger value="nvidia" class="kb-tab-trigger">NVIDIA</Tabs.Trigger>
              <Tabs.Indicator class="kb-tab-indicator" />
            </Tabs.List>
          </Tabs>
        </div>

        <div class="opt-group">
          <span class="opt-lbl">Modo</span>
          <Tabs value={mode()} onChange={setMode} class="kb-tabs">
            <Tabs.List class="kb-tabs-list">
              <Tabs.Trigger value="real" class="kb-tab-trigger">Instalación real</Tabs.Trigger>
              <Tabs.Trigger value="sim" class="kb-tab-trigger">Simular (--simular)</Tabs.Trigger>
              <Tabs.Indicator class="kb-tab-indicator" />
            </Tabs.List>
          </Tabs>
        </div>
      </div>

      <div class="timeline" data-reveal>
        <div class="tl-step">
          <div class="tl-rail"><span class="step-num">01</span><div class="tl-line" /></div>
          <div class="tl-content">
            <h3>Clonar macdots</h3>
            <p>Requiere Arch Linux o CachyOS con <code>git</code> y <code>rust</code> instalados.</p>
            <CodeBlock title="Terminal" lang="bash" code={step1} />
          </div>
        </div>

        <div class="tl-step">
          <div class="tl-rail"><span class="step-num">02</span><div class="tl-line" /></div>
          <div class="tl-content">
            <h3>Ejecutar el instalador en Rust</h3>
            <p>
              {mode() === "sim"
                ? "Muestra cada enlace y archivo que se crearía sin modificar nada en disco."
                : "Compila shell-core, instala paquetes base, respalda configuraciones previas y enlaza el entorno."}
            </p>
            <CodeBlock title="Terminal" lang="bash" code={step2()} />
            <CodeBlock
              title="~/.config/hypr/equipo.lua"
              lang="lua"
              langLabel={gpu() === "nvidia" ? "NVIDIA" : "Mesa"}
              code={equipoPreview()}
            />
          </div>
        </div>

        <div class="tl-step">
          <div class="tl-rail"><span class="step-num">03</span></div>
          <div class="tl-content">
            <h3>Verificación ({gpu() === "nvidia" ? "NVIDIA Wayland" : "Mesa / DRM"})</h3>
            <p>Comprueba que el monitor corre a su frecuencia máxima y sin errores de configuración.</p>
            <CodeBlock title="Terminal" lang="bash" code={step3()} />
          </div>
        </div>
      </div>
    </div>
  );
}
