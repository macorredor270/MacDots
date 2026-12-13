import { createSignal, For, Show } from "solid-js";
import { DesktopSimulator } from "./components/DesktopSimulator";

const SPECS = [
  ["Compositor", "Hyprland 0.57 en Lua con curva fluid (0.16, 1.0, 0.30, 1.0), windowsMove activo y new_render_scheduling.", "config/hypr/hyprland.lua"],
  ["Shell", "Barra de 3 islas flotantes, calendario, MPRIS, sistema, audio/red, pantalla de bloqueo y selector de fondos en GTK4.", "src/{bar,popovers,lockscreen,fondos}"],
  ["Workspace Rust", "Telemetría en shell-core, instalador idempotente con respaldos automáticos y CLI mac.", "crates/{shell-core,instalador,mac}"],
  ["Entorno", "kitty acelerada por GPU, rofi, mako, awww-daemon para fondos y scripts de capturas.", "config/{kitty,rofi,zsh}"],
];

const KEYBINDS = [
  ["SUPER + Return", "Abrir kitty"],
  ["SUPER + D / Alt+Space", "Lanzador rofi"],
  ["SUPER + Q", "Cerrar ventana"],
  ["SUPER + V / F", "Flotante / Pantalla completa"],
  ["SUPER + 1..0", "Cambiar workspace (slide)"],
  ["SUPER + L", "Bloquear sesión"],
  ["Ctrl + Alt + W", "Selector de fondos"],
  ["Ctrl + Alt + S / K", "Captura región / completa"],
];

const INSTALL_CMD = `git clone https://github.com/m1ke/TypeTest.git ~/TypeTest
cd ~/TypeTest
cargo run --release -p instalador`;

export default function App() {
  const [simOpen, setSimOpen] = createSignal(false);
  const [lightbox, setLightbox] = createSignal<string | null>(null);
  const [copied, setCopied] = createSignal(false);

  const copyInstall = () => {
    navigator.clipboard?.writeText(INSTALL_CMD).catch(() => {});
    setCopied(true);
    setTimeout(() => setCopied(false), 1600);
  };

  return (
    <Show when={!simOpen()} fallback={<DesktopSimulator onExit={() => setSimOpen(false)} />}>
      <div class="page">
        <header class="topbar-nav">
          <a class="nav-brand" href="#">
            <img src="/assets/arch.svg" alt="" class="arch-logo-icon" />
            <span>TypeTest</span>
          </a>

          <div class="nav-right">
            <a href="#capturas">Capturas</a>
            <a href="#sistema">Sistema</a>
            <a href="#atajos">Atajos</a>
            <a href="#instalar">Instalar</a>
            <button class="btn-solid" onClick={() => setSimOpen(true)}>
              Probar escritorio
            </button>
          </div>
        </header>

        <section class="hero-cover">
          <div class="hero-bg" />

          <div class="hero-top">
            <span class="hero-kicker">ARCH LINUX · HYPRLAND 0.57 · GTK4 · RUST</span>
            <span class="hero-kicker">LIQUID GLASS / GEIST</span>
          </div>

          <div class="hero-bottom">
            <h1 class="hero-title">
              TypeTest
              <br />
              Dotfiles.
            </h1>

            <div class="hero-side">
              <p>
                Entorno completo sobre Hyprland en Lua con shell propia en GTK4/TypeScript,
                animaciones calibradas a la frecuencia del monitor y herramientas nativas en Rust.
              </p>
              <div class="hero-actions">
                <button class="btn-solid" onClick={() => setSimOpen(true)}>
                  Abrir escritorio en vivo
                </button>
                <a class="btn-ghost" href="#instalar" style={{ "text-decoration": "none" }}>
                  Instalar
                </a>
              </div>
            </div>
          </div>
        </section>

        <section id="capturas" class="ed-section">
          <div class="ed-lead">
            <div class="ed-label">01 / Capturas</div>
            <div class="gallery-mosaic">
              <div class="gallery-col">
                <figure class="ed-shot" onClick={() => setLightbox("/assets/shot-waves-kitty.jpg")}>
                  <img src="/assets/shot-waves-kitty.jpg" alt="Kitty con fastfetch sobre ondas azules" />
                  <figcaption>
                    <strong>Kitty + Fastfetch</strong>
                    <span>Hyprland 0.57 · Borde 45°</span>
                  </figcaption>
                </figure>
                <figure class="ed-shot" onClick={() => setLightbox("/assets/shot-desktop.jpg")}>
                  <img src="/assets/shot-desktop.jpg" alt="Escritorio limpio lago alpino" loading="lazy" />
                  <figcaption>
                    <strong>Escritorio · Lago alpino</strong>
                    <span>Barra 3 islas · awww</span>
                  </figcaption>
                </figure>
              </div>

              <div class="gallery-col">
                <figure class="ed-shot" onClick={() => setLightbox("/assets/wallpaper-waves.jpg")}>
                  <img src="/assets/wallpaper-waves.jpg" alt="Fondo ondas azules" loading="lazy" />
                  <figcaption>
                    <strong>Ondas azules</strong>
                    <span>1920×1080</span>
                  </figcaption>
                </figure>
                <figure class="ed-shot" onClick={() => setLightbox("/assets/shot-terminal.jpg")}>
                  <img src="/assets/shot-terminal.jpg" alt="Terminal traslúcida" loading="lazy" />
                  <figcaption>
                    <strong>Liquid Glass</strong>
                    <span>Blur 2 pasadas</span>
                  </figcaption>
                </figure>
              </div>
            </div>
          </div>
        </section>

        <section id="sistema" class="ed-section">
          <div class="ed-lead">
            <div class="ed-label">02 / Sistema</div>
            <div class="spec-list">
              <For each={SPECS}>
                {([k, v, code]) => (
                  <div class="spec-row">
                    <div class="spec-k">{k}</div>
                    <div class="spec-v">{v}</div>
                    <div class="spec-code">{code}</div>
                  </div>
                )}
              </For>
            </div>
          </div>
        </section>

        <section id="atajos" class="ed-section">
          <div class="ed-lead">
            <div class="ed-label">03 / Atajos</div>
            <div class="spec-list">
              <For each={KEYBINDS}>
                {([combo, desc]) => (
                  <div class="spec-row">
                    <div class="spec-code" style={{ color: "var(--fg-primary)" }}>{combo}</div>
                    <div class="spec-v">{desc}</div>
                    <div class="spec-code">hyprland.lua</div>
                  </div>
                )}
              </For>
            </div>
          </div>
        </section>

        <section id="instalar" class="ed-section">
          <div class="ed-lead">
            <div class="ed-label">04 / Instalar</div>
            <div class="install-line">
              <pre>{INSTALL_CMD}</pre>
              <button class="btn-solid" onClick={copyInstall}>
                {copied() ? "Copiado" : "Copiar"}
              </button>
            </div>
          </div>
        </section>

        <footer class="ed-footer">
          <span>TypeTest</span>
          <span>Hyprland · GTK4 · Rust · SolidJS</span>
        </footer>
      </div>

      <Show when={lightbox()}>
        {(url) => (
          <div class="lightbox" onClick={() => setLightbox(null)}>
            <img src={url()} alt="Captura ampliada" />
          </div>
        )}
      </Show>
    </Show>
  );
}
