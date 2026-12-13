import { createSignal, Show } from "solid-js";
import { Check, Copy } from "../components/Icons";

export function InstallPage() {
  const [gpu, setGpu] = createSignal<"amd" | "nvidia">("amd");
  const [dryRun, setDryRun] = createSignal(false);
  const [copiedKey, setCopiedKey] = createSignal<string | null>(null);

  const copyText = (key: string, text: string) => {
    navigator.clipboard?.writeText(text).catch(() => {});
    setCopiedKey(key);
    setTimeout(() => setCopiedKey(null), 1600);
  };

  const step1 = `git clone https://github.com/m1ke/TypeTest.git ~/TypeTest
cd ~/TypeTest`;

  const step2 = () =>
    dryRun()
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
    <div class="page-enter">
      <div class="subpage-head">
        <div>
          <div class="hero-meta">04 / INSTALACIÓN</div>
          <h1>Despliegue automatizado</h1>
          <p>El crate <code>instalador</code> detecta tu hardware, respalda tus dotfiles actuales y genera <code>equipo.lua</code> automáticamente.</p>
        </div>
      </div>

      <div class="install-options">
        <div class="opt-group">
          <span class="opt-lbl">Tarjeta gráfica</span>
          <div class="stage-tabs">
            <button class="stage-tab" classList={{ active: gpu() === "amd" }} onClick={() => setGpu("amd")}>AMD / Intel</button>
            <button class="stage-tab" classList={{ active: gpu() === "nvidia" }} onClick={() => setGpu("nvidia")}>NVIDIA</button>
          </div>
        </div>

        <div class="opt-group">
          <span class="opt-lbl">Modo</span>
          <div class="stage-tabs">
            <button class="stage-tab" classList={{ active: !dryRun() }} onClick={() => setDryRun(false)}>Instalación real</button>
            <button class="stage-tab" classList={{ active: dryRun() }} onClick={() => setDryRun(true)}>Simular (--simular)</button>
          </div>
        </div>
      </div>

      <div class="timeline">
        <div class="tl-step">
          <div class="tl-rail"><span class="step-num">01</span><div class="tl-line" /></div>
          <div class="install-card">
            <h3>Clonar el monorepo</h3>
            <p>Requiere Arch Linux o CachyOS con <code>git</code> y <code>rust</code> instalados.</p>
            <div class="install-cmd-box">
              <pre>{step1}</pre>
              <button class="btn-primary" onClick={() => copyText("s1", step1)}>
                <Show when={copiedKey() === "s1"} fallback={<><Copy size={14} /><span>Copiar</span></>}>
                  <Check size={14} /><span>Copiado</span>
                </Show>
              </button>
            </div>
          </div>
        </div>

        <div class="tl-step">
          <div class="tl-rail"><span class="step-num">02</span><div class="tl-line" /></div>
          <div class="install-card">
            <h3>Ejecutar el instalador en Rust</h3>
            <p>
              {dryRun()
                ? "Muestra cada enlace y archivo que se crearía sin modificar nada en disco."
                : "Compila shell-core, instala paquetes base, respalda configuraciones previas y enlaza el entorno."}
            </p>
            <div class="install-cmd-box">
              <pre>{step2()}</pre>
              <button class="btn-primary" onClick={() => copyText("s2", step2())}>
                <Show when={copiedKey() === "s2"} fallback={<><Copy size={14} /><span>Copiar</span></>}>
                  <Check size={14} /><span>Copiado</span>
                </Show>
              </button>
            </div>
            <div class="code-panel" style={{ "margin-top": "4px" }}>
              <div class="code-panel-bar">
                <span>~/.config/hypr/equipo.lua</span>
                <span>{gpu() === "nvidia" ? "Perfil NVIDIA" : "Perfil Mesa"}</span>
              </div>
              <pre class="lua-code"><code>{equipoPreview()}</code></pre>
            </div>
          </div>
        </div>

        <div class="tl-step">
          <div class="tl-rail"><span class="step-num">03</span></div>
          <div class="install-card">
            <h3>Verificación ({gpu() === "nvidia" ? "NVIDIA Wayland" : "Mesa / DRM"})</h3>
            <p>Comprueba que el monitor corre a su frecuencia máxima y sin errores de configuración.</p>
            <div class="install-cmd-box">
              <pre>{step3()}</pre>
              <button class="btn-primary" onClick={() => copyText("s3", step3())}>
                <Show when={copiedKey() === "s3"} fallback={<><Copy size={14} /><span>Copiar</span></>}>
                  <Check size={14} /><span>Copiado</span>
                </Show>
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
