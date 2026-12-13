import GLib from "gi://GLib"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { For, createState } from "ags"
import { execAsync } from "ags/process"
import { PROJECT_DIR, activeModule, closeAllModules } from "../services/state"
import {
  checkRemoteUpdate,
  getLocalHeadSha,
  getRecentChangelog,
  markWelcomeSeen,
  updateStatus,
} from "../services/updater"
import { openSettingsModal } from "../settings/Settings"
import { openFondosModal } from "../fondos/Fondos"
import { openTaskManager } from "../taskmanager/TaskManager"
import { openUpdaterModal } from "../updater/UpdaterModal"
import { MacAscii3D } from "../components/MacAscii3D"

export type WelcomeTab = "bienvenida" | "atajos" | "novedades" | "acerca"

export interface AboutInfo {
  os: string
  kernel: string
  wm: string
  cpu: string
  gpu: string
  mem: string
  commit: string
  repo: string
}

export const [aboutInfo, setAboutInfo] = createState<AboutInfo>({
  os: "Arch Linux",
  kernel: "—",
  wm: "Hyprland",
  cpu: "—",
  gpu: "—",
  mem: "—",
  commit: "—",
  repo: "github.com/macorredor270/MacDots",
})

let aboutLoaded = false

export async function loadAboutInfo(force = false) {
  if (aboutLoaded && !force) return
  aboutLoaded = true
  try {
    const script = [
      `OS=$(. /etc/os-release 2>/dev/null && printf '%s' "$PRETTY_NAME" || uname -s)`,
      `KERN=$(uname -r)`,
      `WM=$(hyprctl version 2>/dev/null | head -n 1 | awk '{print $1" "$2}')`,
      `CPU=$(awk -F': ' '/model name/{print $2; exit}' /proc/cpuinfo | sed 's/ (R)//g; s/ (TM)//g; s/ CPU @.*//')`,
      `GPU=$(lspci 2>/dev/null | grep -iE 'vga|3d|display' | head -n 1 | sed 's/.*: //; s/ (rev .*//')`,
      `MEM=$(awk '/MemTotal/{printf "%.0f GiB", $2/1048576}' /proc/meminfo)`,
      `printf '%s\\n%s\\n%s\\n%s\\n%s\\n%s\\n' "$OS" "$KERN" "$WM" "$CPU" "$GPU" "$MEM"`,
    ].join("; ")
    const [sysOut, sha] = await Promise.all([
      execAsync(["sh", "-c", script]).catch(() => ""),
      getLocalHeadSha(),
    ])
    const lines = sysOut.split("\n")
    setAboutInfo({
      os: lines[0]?.trim() || "Arch Linux",
      kernel: lines[1]?.trim() || "—",
      wm: lines[2]?.trim() || "Hyprland",
      cpu: lines[3]?.trim() || "—",
      gpu: lines[4]?.trim() || "—",
      mem: lines[5]?.trim() || "—",
      commit: sha || "local",
      repo: "github.com/macorredor270/MacDots",
    })
  } catch {}
}

export const [welcomeVisible, setWelcomeVisible] = createState(false)
const [activeTab, setActiveTab] = createState<WelcomeTab>("bienvenida")
const [changelog, setChangelog] = createState<string[]>([])
const [checkingUpd, setCheckingUpd] = createState(false)

let welcomeWin: Astal.Window | null = null

const SHORTCUT_GROUPS: {
  group: string
  items: { keys: string; desc: string }[]
}[] = [
  {
    group: "Escritorio y lanzadores",
    items: [
      { keys: "Super + Space", desc: "Lanzador de aplicaciones (Rofi)" },
      { keys: "Super + Return", desc: "Abrir terminal (Kitty)" },
      { keys: "Super + ,", desc: "Ajustes del sistema" },
      { keys: "Super + W", desc: "Selector de fondos" },
      { keys: "Super + H", desc: "Bienvenida, atajos y novedades" },
      { keys: "Super + L", desc: "Bloquear sesión" },
    ],
  },
  {
    group: "Ventanas y espacios",
    items: [
      { keys: "Super + Q", desc: "Cerrar ventana activa" },
      { keys: "Super + F", desc: "Pantalla completa" },
      { keys: "Super + V", desc: "Alternar ventana flotante" },
      { keys: "Super + 1–0", desc: "Cambiar al escritorio 1–10" },
      { keys: "Super + Shift + 1–0", desc: "Mover ventana al escritorio" },
      { keys: "Print / Super + Shift + S", desc: "Captura de pantalla" },
    ],
  },
]

export function setWelcomeMonitor(monitor: Gdk.Monitor) {
  if (welcomeWin) welcomeWin.gdkmonitor = monitor
}

export function openWelcomeModal(initialTab: WelcomeTab = "bienvenida") {
  if (activeModule.get()) closeAllModules()
  setActiveTab(initialTab)
  setWelcomeVisible(true)
  welcomeWin?.present()
  loadAboutInfo().catch(() => {})
  getRecentChangelog(12)
    .then((c) => setChangelog(c))
    .catch(() => {})
  if (initialTab === "novedades") {
    checkRemoteUpdate(true).catch(() => {})
  }
}

export function closeWelcomeModal() {
  setWelcomeVisible(false)
  markWelcomeSeen().catch(() => {})
}

export function toggleWelcomeModal() {
  if (welcomeVisible.get()) closeWelcomeModal()
  else openWelcomeModal("bienvenida")
}

export function Welcome(monitor: Gdk.Monitor) {
  return (
    <window
      name="welcome-modal"
      namespace="typetest-welcome"
      cssClasses={["modal-backdrop"]}
      gdkmonitor={monitor}
      application={app}
      visible={welcomeVisible}
      layer={Astal.Layer.OVERLAY}
      keymode={Astal.Keymode.EXCLUSIVE}
      exclusivity={Astal.Exclusivity.IGNORE}
      anchor={
        Astal.WindowAnchor.TOP |
        Astal.WindowAnchor.BOTTOM |
        Astal.WindowAnchor.LEFT |
        Astal.WindowAnchor.RIGHT
      }
      $={(win: Astal.Window) => {
        welcomeWin = win
        const kc = new Gtk.EventControllerKey()
        kc.connect("key-pressed", (_c, keyval) => {
          if (keyval === Gdk.KEY_Escape) {
            closeWelcomeModal()
            return true
          }
          return false
        })
        win.add_controller(kc)
      }}
    >
      <Gtk.Overlay hexpand vexpand>
        <box
          hexpand
          vexpand
          $={(bg: Gtk.Box) => {
            const click = new Gtk.GestureClick()
            click.connect("released", () => closeWelcomeModal())
            bg.add_controller(click)
          }}
        />

        <box
          $type="overlay"
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
          orientation={Gtk.Orientation.VERTICAL}
          cssClasses={["welcome-window"]}
          widthRequest={900}
          heightRequest={640}
          overflow={Gtk.Overflow.HIDDEN}
        >
          {/* Barra superior tipo terminal/sistema */}
          <centerbox cssClasses={["upd-topbar"]}>
            <box $type="start" spacing={10} valign={Gtk.Align.CENTER}>
              <label cssClasses={["upd-title"]} label="MacDots" />
              <label
                cssClasses={["upd-branch-pill"]}
                label={aboutInfo((a) => `main · ${a.commit}`)}
              />
            </box>
            <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
              <label
                cssClasses={["upd-status-txt"]}
                label={aboutInfo((a) => a.wm)}
              />
              <button
                cssClasses={["set-close-btn"]}
                tooltipText="Cerrar (Esc)"
                onClicked={() => closeWelcomeModal()}
              >
                <label label="×" />
              </button>
            </box>
          </centerbox>

          {/* Hero con logo 3D ASCII real (raycaster analítico) */}
          <box cssClasses={["upd-hero"]} orientation={Gtk.Orientation.VERTICAL}>
            <MacAscii3D
              active={welcomeVisible}
              height={128}
              cols={56}
              rows={20}
              subtitle="MACDOTS · ARCH / CACHYOS + HYPRLAND · CLIC PARA GIRAR"
            />
          </box>

          {/* Navegación por pestañas */}
          <box cssClasses={["welcome-tabs-bar"]}>
            <box cssClasses={["set-segmented"]} homogeneous hexpand>
              {(
                [
                  { id: "bienvenida", lbl: "Bienvenida" },
                  { id: "atajos", lbl: "Atajos" },
                  { id: "novedades", lbl: "Novedades" },
                  { id: "acerca", lbl: "Acerca de" },
                ] as { id: WelcomeTab; lbl: string }[]
              ).map((t) => (
                <button
                  cssClasses={activeTab((cur) =>
                    cur === t.id ? ["set-seg-btn", "active"] : ["set-seg-btn"],
                  )}
                  onClicked={() => setActiveTab(t.id)}
                >
                  <label label={t.lbl} />
                </button>
              ))}
            </box>
          </box>

          {/* Cuerpo scrollable */}
          <Gtk.ScrolledWindow
            hscrollbarPolicy={Gtk.PolicyType.NEVER}
            propagateNaturalWidth={false}
            propagateNaturalHeight={false}
            vexpand
            hexpand
          >
            <box
              orientation={Gtk.Orientation.VERTICAL}
              cssClasses={["welcome-body"]}
              spacing={14}
            >
              {/* ── TAB: BIENVENIDA ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={14}
                visible={activeTab((t) => t === "bienvenida")}
              >
                <box spacing={14} homogeneous>
                  {/* Tarjeta estilo fastfetch / terminal */}
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["wlc-term-card"]}
                    spacing={8}
                  >
                    <label
                      cssClasses={["wlc-term-hdr"]}
                      xalign={0}
                      label={`${GLib.get_user_name()}@macdots — resumen`}
                    />
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      spacing={5}
                      cssClasses={["wlc-kv-list"]}
                    >
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={74}
                          xalign={0}
                          label="SO"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          ellipsize={Pango.EllipsizeMode.END}
                          label={aboutInfo((a) => a.os)}
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={74}
                          xalign={0}
                          label="Kernel"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          ellipsize={Pango.EllipsizeMode.END}
                          label={aboutInfo((a) => a.kernel)}
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={74}
                          xalign={0}
                          label="Compositor"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          ellipsize={Pango.EllipsizeMode.END}
                          label={aboutInfo((a) => a.wm)}
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={74}
                          xalign={0}
                          label="Shell"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          label="AGS v3 · GTK4 · Rust shell-core"
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={74}
                          xalign={0}
                          label="Memoria"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          label={aboutInfo((a) => a.mem)}
                        />
                      </box>
                    </box>
                  </box>

                  {/* Acciones rápidas */}
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["wlc-term-card"]}
                    spacing={8}
                  >
                    <label
                      cssClasses={["wlc-term-hdr"]}
                      xalign={0}
                      label="Accesos directos"
                    />
                    <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                      <button
                        cssClasses={["wlc-action-row"]}
                        onClicked={() => {
                          closeWelcomeModal()
                          openTaskManager()
                        }}
                      >
                        <centerbox hexpand>
                          <label
                            $type="start"
                            cssClasses={["set-row-title"]}
                            label="Administrador de tareas"
                          />
                          <label
                            $type="end"
                            cssClasses={["menu-kbd"]}
                            label="Logo Arch"
                          />
                        </centerbox>
                      </button>
                      <button
                        cssClasses={["wlc-action-row"]}
                        onClicked={() => {
                          closeWelcomeModal()
                          openSettingsModal("escritorio")
                        }}
                      >
                        <centerbox hexpand>
                          <label
                            $type="start"
                            cssClasses={["set-row-title"]}
                            label="Ajustes del sistema"
                          />
                          <label
                            $type="end"
                            cssClasses={["menu-kbd"]}
                            label="Super + ,"
                          />
                        </centerbox>
                      </button>
                      <button
                        cssClasses={["wlc-action-row"]}
                        onClicked={() => {
                          closeWelcomeModal()
                          openFondosModal()
                        }}
                      >
                        <centerbox hexpand>
                          <label
                            $type="start"
                            cssClasses={["set-row-title"]}
                            label="Selector de fondos"
                          />
                          <label
                            $type="end"
                            cssClasses={["menu-kbd"]}
                            label="Super + W"
                          />
                        </centerbox>
                      </button>
                      <button
                        cssClasses={["wlc-action-row"]}
                        onClicked={() => {
                          closeWelcomeModal()
                          openUpdaterModal(false)
                        }}
                      >
                        <centerbox hexpand>
                          <label
                            $type="start"
                            cssClasses={["set-row-title"]}
                            label="Actualizador nativo"
                          />
                          <label
                            $type="end"
                            cssClasses={["menu-kbd"]}
                            label="origin/main"
                          />
                        </centerbox>
                      </button>
                    </box>
                  </box>
                </box>

                <box cssClasses={["wlc-tip-bar"]} spacing={10}>
                  <label cssClasses={["wlc-k"]} label="TIP" />
                  <label
                    cssClasses={["set-row-sub"]}
                    xalign={0}
                    wrap
                    label="Clic izquierdo en el logo de Arch abre el menú rápido; clic derecho lanza Rofi directamente. Pulsa Super + H en cualquier momento para volver aquí."
                  />
                </box>
              </box>

              {/* ── TAB: ATAJOS ── */}
              <box
                spacing={14}
                homogeneous
                visible={activeTab((t) => t === "atajos")}
              >
                {SHORTCUT_GROUPS.map((grp) => (
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["wlc-term-card"]}
                    spacing={8}
                  >
                    <label
                      cssClasses={["wlc-term-hdr"]}
                      xalign={0}
                      label={grp.group}
                    />
                    <box orientation={Gtk.Orientation.VERTICAL} spacing={4}>
                      {grp.items.map((sc) => (
                        <centerbox cssClasses={["wlc-kbd-row"]}>
                          <label
                            $type="start"
                            cssClasses={["set-row-sub"]}
                            xalign={0}
                            label={sc.desc}
                          />
                          <label
                            $type="end"
                            cssClasses={["welcome-kbd"]}
                            label={sc.keys}
                          />
                        </centerbox>
                      ))}
                    </box>
                  </box>
                ))}
              </box>

              {/* ── TAB: NOVEDADES ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "novedades")}
              >
                <box cssClasses={["wlc-term-card"]}>
                  <centerbox hexpand>
                    <box
                      $type="start"
                      orientation={Gtk.Orientation.VERTICAL}
                      spacing={3}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label={updateStatus((u) =>
                          u.available
                            ? `Nueva versión disponible en origin/main (${u.remoteSha})`
                            : "MacDots está actualizado",
                        )}
                      />
                      <label
                        cssClasses={["wlc-k"]}
                        xalign={0}
                        label={updateStatus((u) =>
                          u.checkedAt
                            ? `local ${u.localSha || "—"} · remoto ${u.remoteSha || "—"} · comprobado ${u.checkedAt}`
                            : "Comprobación automática discreta cada 4 h (con jitter)",
                        )}
                      />
                    </box>
                    <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
                      <button
                        cssClasses={["set-btn"]}
                        sensitive={checkingUpd((c) => !c)}
                        onClicked={() => {
                          setCheckingUpd(true)
                          checkRemoteUpdate(true)
                            .finally(() => setCheckingUpd(false))
                            .catch(() => {})
                        }}
                      >
                        <label
                          label={checkingUpd((c) =>
                            c ? "Comprobando..." : "Comprobar",
                          )}
                        />
                      </button>
                      <button
                        cssClasses={["set-btn-primary"]}
                        onClicked={() => {
                          closeWelcomeModal()
                          openUpdaterModal(true)
                        }}
                      >
                        <label label="Abrir actualizador" />
                      </button>
                    </box>
                  </centerbox>
                </box>

                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["wlc-term-card"]}
                  spacing={6}
                >
                  <label
                    cssClasses={["wlc-term-hdr"]}
                    xalign={0}
                    label="git log --oneline -12"
                  />
                  <box orientation={Gtk.Orientation.VERTICAL} spacing={3}>
                    <For each={changelog} id={(l) => l}>
                      {(line: string) => (
                        <label
                          cssClasses={["upd-line", "upd-plain"]}
                          xalign={0}
                          ellipsize={Pango.EllipsizeMode.END}
                          maxWidthChars={96}
                          label={line}
                        />
                      )}
                    </For>
                  </box>
                </box>
              </box>

              {/* ── TAB: ACERCA DE ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "acerca")}
              >
                <box spacing={14} homogeneous>
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["wlc-term-card"]}
                    spacing={8}
                  >
                    <label
                      cssClasses={["wlc-term-hdr"]}
                      xalign={0}
                      label="Proyecto MacDots"
                    />
                    <box orientation={Gtk.Orientation.VERTICAL} spacing={5}>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={82}
                          xalign={0}
                          label="Autor"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          label="macorredor270"
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={82}
                          xalign={0}
                          label="Commit"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          label={aboutInfo((a) => a.commit)}
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={82}
                          xalign={0}
                          label="Repositorio"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          label={aboutInfo((a) => a.repo)}
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={82}
                          xalign={0}
                          label="Ruta local"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          ellipsize={Pango.EllipsizeMode.END}
                          label={PROJECT_DIR}
                        />
                      </box>
                    </box>
                  </box>

                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["wlc-term-card"]}
                    spacing={8}
                  >
                    <label
                      cssClasses={["wlc-term-hdr"]}
                      xalign={0}
                      label="Hardware detectado"
                    />
                    <box orientation={Gtk.Orientation.VERTICAL} spacing={5}>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={64}
                          xalign={0}
                          label="CPU"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          ellipsize={Pango.EllipsizeMode.END}
                          label={aboutInfo((a) => a.cpu)}
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={64}
                          xalign={0}
                          label="GPU"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          ellipsize={Pango.EllipsizeMode.END}
                          label={aboutInfo((a) => a.gpu)}
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={64}
                          xalign={0}
                          label="RAM"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          label={aboutInfo((a) => a.mem)}
                        />
                      </box>
                      <box spacing={10}>
                        <label
                          cssClasses={["wlc-k"]}
                          widthRequest={64}
                          xalign={0}
                          label="Kernel"
                        />
                        <label
                          cssClasses={["wlc-v"]}
                          xalign={0}
                          ellipsize={Pango.EllipsizeMode.END}
                          label={aboutInfo((a) => a.kernel)}
                        />
                      </box>
                    </box>
                  </box>
                </box>

                <centerbox cssClasses={["wlc-tip-bar"]}>
                  <label
                    $type="start"
                    cssClasses={["set-row-sub"]}
                    label="Stack: AGS v3 + GTK4 + TypeScript · Rust (shell-core, instalador, mac) · Hyprland Lua"
                  />
                  <box $type="end" spacing={8}>
                    <button
                      cssClasses={["set-btn"]}
                      onClicked={() => {
                        execAsync([
                          "xdg-open",
                          "https://github.com/macorredor270/MacDots",
                        ]).catch(() => {})
                      }}
                    >
                      <label label="Abrir GitHub" />
                    </button>
                    <button
                      cssClasses={["set-btn-primary"]}
                      onClicked={() => {
                        closeWelcomeModal()
                        openUpdaterModal(false)
                      }}
                    >
                      <label label="Actualizador" />
                    </button>
                  </box>
                </centerbox>
              </box>
            </box>
          </Gtk.ScrolledWindow>
        </box>
      </Gtk.Overlay>
    </window>
  )
}
