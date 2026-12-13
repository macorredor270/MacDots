import { createEffect, createSignal, lazy, Match, onCleanup, onMount, Show, Suspense, Switch } from "solid-js";
import Lenis from "lenis";
import { Maximize2, Menu, Monitor, X } from "./components/Icons";
import { BootIntro } from "./components/BootIntro";
import { HomePage, type RouteId } from "./pages/HomePage";
import { ArchPage } from "./pages/ArchPage";
import { KeybindsPage } from "./pages/KeybindsPage";
import { InstallPage } from "./pages/InstallPage";

const DesktopSimulator = lazy(() =>
  import("./components/DesktopSimulator").then((m) => ({ default: m.DesktopSimulator })),
);

function parseHash(): RouteId {
  const h = window.location.hash.replace(/^#\/?/, "").toLowerCase();
  if (h === "arquitectura" || h === "atajos" || h === "instalar") return h;
  return "home";
}

export default function App() {
  const [booting, setBooting] = createSignal(true);
  const [route, setRoute] = createSignal<RouteId>(parseHash());
  const [simOpen, setSimOpen] = createSignal(false);
  const [menuOpen, setMenuOpen] = createSignal(false);
  const [lightbox, setLightbox] = createSignal<string | null>(null);

  const navigate = (next: RouteId) => {
    setRoute(next);
    setMenuOpen(false);
    const hash = next === "home" ? "#/" : `#/${next}`;
    if (window.location.hash !== hash) {
      window.history.pushState(null, "", hash);
    }
    window.scrollTo({ top: 0, behavior: "instant" as ScrollBehavior });
  };

  onMount(() => {
    const onHash = () => setRoute(parseHash());
    window.addEventListener("hashchange", onHash);
    window.addEventListener("popstate", onHash);
    onCleanup(() => {
      window.removeEventListener("hashchange", onHash);
      window.removeEventListener("popstate", onHash);
    });
  });

  // Scroll suave con Lenis sincronizado a los Hz del monitor (solo fuera del simulador)
  createEffect(() => {
    if (simOpen()) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    const lenis = new Lenis({
      duration: 0.85,
      easing: (t) => Math.min(1, 1.001 - Math.pow(2, -10 * t)),
      smoothWheel: true,
    });

    let rafId = 0;
    const raf = (time: number) => {
      lenis.raf(time);
      rafId = requestAnimationFrame(raf);
    };
    rafId = requestAnimationFrame(raf);

    onCleanup(() => {
      cancelAnimationFrame(rafId);
      lenis.destroy();
    });
  });

  const navItems: { id: RouteId; label: string }[] = [
    { id: "home", label: "Inicio" },
    { id: "arquitectura", label: "Arquitectura" },
    { id: "atajos", label: "Atajos" },
    { id: "instalar", label: "Instalar" },
  ];

  return (
    <>
      <Show
        when={!simOpen()}
        fallback={
          <Suspense fallback={<div class="desktop-stage" />}>
            <DesktopSimulator onExit={() => setSimOpen(false)} />
          </Suspense>
        }
      >
        <div class="home">
          <header class="site-header">
            <div class="header-inner">
              <button class="brand" onClick={() => navigate("home")}>
                <img src="/assets/arch.svg" alt="" class="arch-logo-icon" />
                <span>TypeTest</span>
              </button>

              <nav class="desktop-nav">
                {navItems.map((item) => (
                  <button
                    class="nav-item"
                    classList={{ active: route() === item.id }}
                    onClick={() => navigate(item.id)}
                  >
                    {item.label}
                  </button>
                ))}
              </nav>

              <div class="header-actions">
                <button class="btn-primary" onClick={() => setSimOpen(true)}>
                  <Maximize2 size={14} />
                  <span>Simulador</span>
                </button>
                <button
                  class="mobile-menu-btn"
                  aria-label="Menú"
                  onClick={() => setMenuOpen((o) => !o)}
                >
                  <Show when={menuOpen()} fallback={<Menu size={20} />}>
                    <X size={20} />
                  </Show>
                </button>
              </div>
            </div>

            <Show when={menuOpen()}>
              <nav class="mobile-drawer">
                {navItems.map((item) => (
                  <button
                    class="mobile-nav-item"
                    classList={{ active: route() === item.id }}
                    onClick={() => navigate(item.id)}
                  >
                    {item.label}
                  </button>
                ))}
                <button class="btn-primary full" onClick={() => { setMenuOpen(false); setSimOpen(true); }}>
                  <Monitor size={15} />
                  <span>Abrir escritorio en vivo</span>
                </button>
              </nav>
            </Show>
          </header>

          <main class="home-main">
            <Switch>
              <Match when={route() === "home"}>
                <HomePage
                  onNavigate={navigate}
                  onOpenSim={() => setSimOpen(true)}
                  onLightbox={setLightbox}
                />
              </Match>
              <Match when={route() === "arquitectura"}>
                <ArchPage />
              </Match>
              <Match when={route() === "atajos"}>
                <KeybindsPage />
              </Match>
              <Match when={route() === "instalar"}>
                <InstallPage />
              </Match>
            </Switch>
          </main>

          <footer class="site-foot">
            <span>TypeTest Dotfiles</span>
            <span>Hyprland 0.57 · GTK4 · Rust · SolidJS</span>
          </footer>
        </div>
      </Show>

      <Show when={booting()}>
        <BootIntro onDone={() => setBooting(false)} />
      </Show>

      <Show when={lightbox()}>
        {(url) => (
          <div class="lightbox" onClick={() => setLightbox(null)}>
            <img src={url()} alt="Captura ampliada" />
          </div>
        )}
      </Show>
    </>
  );
}
