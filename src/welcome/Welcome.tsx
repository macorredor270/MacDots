import GLib from "gi://GLib"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { For, createState } from "ags"
import { launchUpdaterInTerminal } from "../services/settings"
import {
  checkRemoteUpdate,
  getRecentChangelog,
  markWelcomeSeen,
  updateStatus,
} from "../services/updater"
import { openSettingsModal } from "../settings/Settings"
import { openFondosModal } from "../fondos/Fondos"
import { openTaskManager } from "../taskmanager/TaskManager"

type WelcomeTab = "bienvenida" | "atajos" | "novedades"

export const [welcomeVisible, setWelcomeVisible] = createState(false)
const [activeTab, setActiveTab] = createState<WelcomeTab>("bienvenida")
const [changelog, setChangelog] = createState<string[]>([])
const [checkingUpd, setCheckingUpd] = createState(false)

let welcomeWin: Astal.Window | null = null
let heroArea: Gtk.DrawingArea | null = null
let animTimer: number | null = null
let animProgress = 1.0

export function setWelcomeMonitor(monitor: Gdk.Monitor) {
  if (welcomeWin) welcomeWin.gdkmonitor = monitor
}

function startHeroAnimation() {
  if (animTimer !== null) {
    GLib.source_remove(animTimer)
    animTimer = null
  }
  animProgress = 0.0
  animTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 16, () => {
    animProgress = Math.min(1.0, animProgress + 0.025)
    heroArea?.queue_draw()
    if (animProgress >= 1.0) {
      animTimer = null
      return GLib.SOURCE_REMOVE
    }
    return GLib.SOURCE_CONTINUE
  })
}

export function openWelcomeModal(tab: WelcomeTab = "bienvenida") {
  setActiveTab(tab)
  setWelcomeVisible(true)
  startHeroAnimation()
  void getRecentChangelog(12).then(setChangelog)
}

export function closeWelcomeModal() {
  if (animTimer !== null) {
    GLib.source_remove(animTimer)
    animTimer = null
  }
  setWelcomeVisible(false)
  void markWelcomeSeen()
}

export function toggleWelcomeModal() {
  if (welcomeVisible.get()) closeWelcomeModal()
  else openWelcomeModal("atajos")
}

const SHORTCUT_GROUPS: {
  title: string
  items: { keys: string; desc: string }[]
}[] = [
  {
    title: "Escritorio y paneles",
    items: [
      {
        keys: "Super + H",
        desc: "Abrir esta ventana de Bienvenida, Ayuda y Novedades",
      },
      {
        keys: "Super + ,",
        desc: "Abrir Ajustes de MacDots (Hyprland, Barra, Audio, Red, Energía)",
      },
      {
        keys: "Super + D",
        desc: "Lanzador de aplicaciones (Rofi con búsqueda difusa)",
      },
      {
        keys: "Ctrl + Alt + W",
        desc: "Selector de fondos de pantalla (Super + Shift + W aleatorio)",
      },
      {
        keys: "Clic izq. logo Arch",
        desc: "Menú rápido (Administrador de tareas, Ajustes, Ayuda…)",
      },
    ],
  },
  {
    title: "Ventanas y escritorios",
    items: [
      { keys: "Super + Enter", desc: "Abrir terminal Kitty" },
      { keys: "Super + Q", desc: "Cerrar ventana activa" },
      {
        keys: "Super + 1–0",
        desc: "Cambiar de escritorio (añade Shift para mover la ventana)",
      },
      {
        keys: "Super + Clic izq/der",
        desc: "Mover o redimensionar ventana con el ratón",
      },
    ],
  },
  {
    title: "Utilidades, capturas y sesión",
    items: [
      {
        keys: "Super + S / Shift + S",
        desc: "Captura de región / pantalla completa al portapapeles",
      },
      { keys: "Super + V", desc: "Historial del portapapeles" },
      {
        keys: "Super + L",
        desc: "Bloquear pantalla (lockscreen nativo con fallback a hyprlock)",
      },
      { keys: "Ctrl + Alt + ↑ / ↓", desc: "Subir o bajar volumen ±5 %" },
    ],
  },
]

export function Welcome(monitor: Gdk.Monitor) {
  return (
    <window
      name="typetest-welcome"
      namespace="typetest-welcome"
      cssClasses={["TransparentWindow"]}
      gdkmonitor={monitor}
      exclusivity={Astal.Exclusivity.IGNORE}
      layer={Astal.Layer.OVERLAY}
      anchor={
        Astal.WindowAnchor.TOP |
        Astal.WindowAnchor.BOTTOM |
        Astal.WindowAnchor.LEFT |
        Astal.WindowAnchor.RIGHT
      }
      keymode={Astal.Keymode.ON_DEMAND}
      visible={welcomeVisible}
      $={(self: Astal.Window) => {
        welcomeWin = self
        app.add_window(self)
        self.connect("destroy", () => {
          if (animTimer !== null) {
            GLib.source_remove(animTimer)
            animTimer = null
          }
          if (welcomeWin === self) welcomeWin = null
        })
      }}
    >
      <Gtk.EventControllerKey
        onKeyPressed={(_, keyval) => {
          if (keyval === Gdk.KEY_Escape) closeWelcomeModal()
        }}
      />
      <Gtk.Overlay hexpand vexpand>
        <button
          cssClasses={["backdrop"]}
          hexpand
          vexpand
          onClicked={() => closeWelcomeModal()}
        />

        <box
          $type="overlay"
          orientation={Gtk.Orientation.VERTICAL}
          cssClasses={["welcome-card"]}
          widthRequest={860}
          heightRequest={600}
          overflow={Gtk.Overflow.HIDDEN}
          halign={Gtk.Align.CENTER}
          valign={Gtk.Align.CENTER}
          spacing={14}
        >
          {/* Cabecera animada MAC (Cairo 60 fps estilo 3D metálico) */}
          <box
            orientation={Gtk.Orientation.VERTICAL}
            cssClasses={["welcome-hero"]}
          >
            <centerbox>
              <label
                $type="start"
                cssClasses={["set-val-pill"]}
                label={updateStatus((u) =>
                  u.localSha ? `MacDots · ${u.localSha}` : "MacDots v4.0",
                )}
              />
              <button
                $type="end"
                cssClasses={["set-close-btn"]}
                tooltipText="Cerrar (Esc)"
                onClicked={() => closeWelcomeModal()}
              >
                <label label="×" />
              </button>
            </centerbox>

            <Gtk.DrawingArea
              heightRequest={96}
              hexpand
              $={(area: Gtk.DrawingArea) => {
                heroArea = area
                area.set_draw_func((_a, cr, w, h) => {
                  const t = animProgress
                  const eased = 1 - Math.pow(1 - t, 3)
                  const angle = (1 - eased) * Math.PI * 2
                  const scaleX = Math.max(0.08, Math.abs(Math.cos(angle)))
                  const edgeShift = Math.sin(angle) * 8

                  cr.save()
                  cr.translate(w / 2, h / 2 + 12)
                  cr.selectFontFace("Inter", 0, 1)
                  cr.setFontSize(54)
                  const ext = cr.textExtents("MAC")
                  const tx = -(ext.width / 2 + (ext.xBearing || 0))

                  // Canto 3D extruido al girar
                  if (Math.abs(edgeShift) > 0.4) {
                    cr.save()
                    cr.scale(scaleX, 1)
                    cr.setSourceRGBA(0.45, 0.45, 0.5, 0.45)
                    cr.moveTo(tx + edgeShift, 8)
                    cr.showText("MAC")
                    cr.restore()
                  }

                  // Cara frontal metálica con brillo Lambertiano
                  cr.save()
                  cr.scale(scaleX, 1)
                  const lum = 0.55 + 0.42 * scaleX
                  cr.setSourceRGBA(lum, lum, lum, 0.98)
                  cr.moveTo(tx, 8)
                  cr.showText("MAC")
                  cr.restore()

                  // Subtítulo nítido al asentarse
                  cr.setFontSize(11.5)
                  cr.selectFontFace("JetBrainsMono Nerd Font", 0, 0)
                  const sub = "MACDOTS · ARCH / CACHYOS + HYPRLAND"
                  const sext = cr.textExtents(sub)
                  cr.setSourceRGBA(0.62, 0.62, 0.66, eased)
                  cr.moveTo(-(sext.width / 2 + (sext.xBearing || 0)), 34)
                  cr.showText(sub)
                  cr.restore()
                })
              }}
            />

            {/* Navegación segmentada */}
            <box cssClasses={["set-segmented"]} homogeneous>
              {(
                [
                  { id: "bienvenida", lbl: "Bienvenida" },
                  { id: "atajos", lbl: "Atajos de teclado" },
                  { id: "novedades", lbl: "Novedades y actualizaciones" },
                ] as { id: WelcomeTab; lbl: string }[]
              ).map((t) => (
                <button
                  cssClasses={activeTab((cur) =>
                    cur === t.id ? ["set-seg", "active"] : ["set-seg"],
                  )}
                  onClicked={() => setActiveTab(t.id)}
                >
                  <label label={t.lbl} />
                </button>
              ))}
            </box>
          </box>

          {/* Contenido con scroll */}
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
              {/* ── 1. BIENVENIDA ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "bienvenida")}
              >
                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={4}
                  >
                    <label
                      cssClasses={["set-row-title"]}
                      xalign={0}
                      label="Tu escritorio minimalista listo para trabajar"
                    />
                    <label
                      cssClasses={["set-row-desc"]}
                      xalign={0}
                      wrap
                      label="MacDots combina Hyprland, una shell nativa en AGS v3 + GTK4 y un backend en Rust (~10 MB RAM). Todo lo que cambies en Ajustes se aplica y guarda en tiempo real."
                    />
                  </box>
                  <box
                    orientation={Gtk.Orientation.VERTICAL}
                    cssClasses={["set-row"]}
                    spacing={4}
                  >
                    <label
                      cssClasses={["set-row-title"]}
                      xalign={0}
                      label="Menú rápido en el logo de Arch"
                    />
                    <label
                      cssClasses={["set-row-desc"]}
                      xalign={0}
                      wrap
                      label="Haz clic izquierdo en el icono de Arch (arriba a la izquierda) para abrir el Administrador de tareas, Aplicaciones, Ajustes, Fondos o esta guía."
                    />
                  </box>
                </box>

                <box spacing={10} homogeneous>
                  <button
                    cssClasses={["set-power-card"]}
                    onClicked={() => {
                      closeWelcomeModal()
                      openTaskManager()
                    }}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      valign={Gtk.Align.CENTER}
                      spacing={2}
                    >
                      <label
                        cssClasses={["set-power-title"]}
                        label="Administrador de tareas"
                      />
                      <label
                        cssClasses={["set-power-sub"]}
                        label="CPU, RAM y procesos"
                      />
                    </box>
                  </button>
                  <button
                    cssClasses={["set-power-card"]}
                    onClicked={() => {
                      closeWelcomeModal()
                      openSettingsModal()
                    }}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      valign={Gtk.Align.CENTER}
                      spacing={2}
                    >
                      <label
                        cssClasses={["set-power-title"]}
                        label="Ajustes (Super + ,)"
                      />
                      <label
                        cssClasses={["set-power-sub"]}
                        label="Hyprland, Barra y Audio"
                      />
                    </box>
                  </button>
                  <button
                    cssClasses={["set-power-card"]}
                    onClicked={() => {
                      closeWelcomeModal()
                      openFondosModal()
                    }}
                  >
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      valign={Gtk.Align.CENTER}
                      spacing={2}
                    >
                      <label
                        cssClasses={["set-power-title"]}
                        label="Fondos (Ctrl+Alt+W)"
                      />
                      <label
                        cssClasses={["set-power-sub"]}
                        label="Galería 16:10 y blur"
                      />
                    </box>
                  </button>
                </box>
              </box>

              {/* ── 2. ATAJOS ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={14}
                visible={activeTab((t) => t === "atajos")}
              >
                {SHORTCUT_GROUPS.map((g) => (
                  <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
                    <label
                      cssClasses={["set-sub-lbl"]}
                      xalign={0}
                      label={g.title}
                    />
                    <box
                      orientation={Gtk.Orientation.VERTICAL}
                      cssClasses={["set-group"]}
                    >
                      {g.items.map((it) => (
                        <centerbox cssClasses={["set-info-row"]}>
                          <label
                            $type="start"
                            cssClasses={["set-row-title"]}
                            label={it.desc}
                          />
                          <label
                            $type="end"
                            cssClasses={["set-val-pill"]}
                            label={it.keys}
                          />
                        </centerbox>
                      ))}
                    </box>
                  </box>
                ))}
              </box>

              {/* ── 3. NOVEDADES Y ACTUALIZACIONES ── */}
              <box
                orientation={Gtk.Orientation.VERTICAL}
                spacing={12}
                visible={activeTab((t) => t === "novedades")}
              >
                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <centerbox cssClasses={["set-row"]}>
                    <box
                      $type="start"
                      orientation={Gtk.Orientation.VERTICAL}
                      spacing={2}
                    >
                      <label
                        cssClasses={["set-row-title"]}
                        xalign={0}
                        label={updateStatus((u) =>
                          u.available
                            ? `Actualización disponible (${u.remoteSha})`
                            : "MacDots está actualizado",
                        )}
                      />
                      <label
                        cssClasses={["set-row-desc"]}
                        xalign={0}
                        label={updateStatus((u) =>
                          u.checkedAt
                            ? `Última comprobación a las ${u.checkedAt} · revisión ${u.localSha}`
                            : "El comprobador verifica cambios automáticamente cada 4 horas",
                        )}
                      />
                    </box>
                    <box $type="end" spacing={8} valign={Gtk.Align.CENTER}>
                      <button
                        cssClasses={["set-btn"]}
                        sensitive={checkingUpd((c) => !c)}
                        onClicked={() => {
                          setCheckingUpd(true)
                          void checkRemoteUpdate(true).finally(() =>
                            setCheckingUpd(false),
                          )
                        }}
                      >
                        <label
                          label={checkingUpd((c) =>
                            c ? "Comprobando..." : "Comprobar ahora",
                          )}
                        />
                      </button>
                      <button
                        cssClasses={["set-btn", "primary"]}
                        onClicked={() => {
                          closeWelcomeModal()
                          launchUpdaterInTerminal()
                        }}
                      >
                        <label label="Actualizar" />
                      </button>
                    </box>
                  </centerbox>
                </box>

                <label
                  cssClasses={["set-sub-lbl"]}
                  xalign={0}
                  label="Cambios recientes"
                />
                <box
                  orientation={Gtk.Orientation.VERTICAL}
                  cssClasses={["set-group"]}
                >
                  <For each={changelog}>
                    {(line: string) => (
                      <box cssClasses={["set-info-row"]}>
                        <label
                          cssClasses={["set-mono-val"]}
                          xalign={0}
                          ellipsize={Pango.EllipsizeMode.END}
                          maxWidthChars={84}
                          label={line}
                        />
                      </box>
                    )}
                  </For>
                </box>
              </box>
            </box>
          </Gtk.ScrolledWindow>
        </box>
      </Gtk.Overlay>
    </window>
  )
}
