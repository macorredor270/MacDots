import { tx } from "../../i18n"
// Centro único de avisos: actualizaciones y notificaciones (AstalNotifd). Sin la
// biblioteca las notificaciones las pinta mako y aquí quedan las actualizaciones.
import GLib from "gi://GLib"
import Pango from "gi://Pango"
import app from "ags/gtk4/app"
import { Astal, Gdk, Gtk } from "ags/gtk4"
import { For, createRoot, createState } from "ags"
import {
  launchUpdaterInTerminal,
  userSettings,
} from "../../services/settings"
import { pendingUpdates, refreshPendingUpdates } from "../../services/desktop"
import { checkRemoteUpdate, updateStatus } from "../../services/updater"
import { online, unread } from "../../services/community"
import { openChat } from "../../apps/community/ChatWindow"
import { HOVER_CLOSE_MS, bindMotion } from "../../services/state"

const POPUP_MS = 6000
const MAX_POPUPS = 4
const MAX_HISTORY = 40

export interface Note {
  id: number
  app: string
  summary: string
  body: string
  time: string
  critical: boolean
  actions: { id: string; label: string }[]
}

export const [notifActive, setNotifActive] = createState(false)
export const [history, setHistory] = createState<Note[]>([])
const [popups, setPopups] = createState<Note[]>([])
export const [centerOpen, setCenterOpen] = createState(false)

let notifd: any = null
let popupWin: Astal.Window | null = null
let centerWin: Astal.Window | null = null
const timers = new Map<number, number>()

function toNote(n: any): Note {
  const at = GLib.DateTime.new_from_unix_local(Number(n.time))
  return {
    id: n.id,
    app: n.app_name || tx("Sistema"),
    summary: n.summary || "",
    body: (n.body || "").replace(/<[^>]*>/g, ""),
    time: at?.format("%H:%M") ?? "",
    critical: n.urgency === 2,
    actions: Array.from((n.actions ?? []) as any[])
      .filter((a) => a.id !== "default" && a.label)
      .map((a) => ({ id: a.id, label: a.label })),
  }
}

function refreshHistory() {
  const list = Array.from((notifd?.notifications ?? []) as any[])
  setHistory(
    list
      .map(toNote)
      .sort((a, b) => b.id - a.id)
      .slice(0, MAX_HISTORY),
  )
}

function hidePopup(id: number) {
  const t = timers.get(id)
  if (t) GLib.source_remove(t)
  timers.delete(id)
  setPopups(popups.get().filter((p) => p.id !== id))
  if (popups.get().length === 0) popupWin?.set_visible(false)
}

function showPopup(note: Note) {
  hidePopup(note.id)
  const next = [note, ...popups.get()].slice(0, MAX_POPUPS)
  setPopups(next)
  popupWin?.set_visible(true)
  if (note.critical) return // las críticas se quedan hasta cerrarlas
  timers.set(
    note.id,
    GLib.timeout_add(GLib.PRIORITY_DEFAULT, POPUP_MS, () => {
      timers.delete(note.id)
      hidePopup(note.id)
      return GLib.SOURCE_REMOVE
    }),
  )
}

function dismiss(id: number) {
  hidePopup(id)
  notifd?.get_notification(id)?.dismiss()
}

/** Para la pantalla de bloqueo: descartar una al deslizarla. */
export function dismissNotification(id: number) {
  dismiss(id)
}

export function clearNotifications() {
  for (const n of history.get()) dismiss(n.id)
}

// Como los demás desplegables: al retirar el cursor, se cierra solo. Abierto con
// el teclado y sin pasar el cursor por encima, se queda hasta pulsar Esc.
let closeTimer = 0
function keepCenterOpen() {
  if (closeTimer) GLib.source_remove(closeTimer)
  closeTimer = 0
}
export function hoverCenter(inside: boolean) {
  keepCenterOpen()
  if (inside || !centerOpen.get()) return
  closeTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, HOVER_CLOSE_MS, () => {
    closeTimer = 0
    if (centerOpen.get()) toggleNotifications()
    return GLib.SOURCE_REMOVE
  })
}

export function toggleNotifications() {
  if (!centerWin) return
  keepCenterOpen()
  const open = !centerOpen.get()
  setCenterOpen(open)
  centerWin.set_visible(open)
  if (open) {
    for (const p of popups.get()) hidePopup(p.id)
    refreshHistory()
  }
}

function Card({ note, onClose }: { note: Note; onClose: () => void }) {
  return (
    <box
      orientation={Gtk.Orientation.VERTICAL}
      cssClasses={note.critical ? ["notif", "critical"] : ["notif"]}
      spacing={4}
    >
      <box spacing={8}>
        <label
          cssClasses={["notif-app"]}
          xalign={0}
          hexpand
          ellipsize={Pango.EllipsizeMode.END}
          label={`${note.app}  ${note.time}`}
        />
        <button cssClasses={["notif-close"]} tooltipText={tx("Cerrar")} onClicked={onClose}>
          <image iconName="window-close-symbolic" pixelSize={12} />
        </button>
      </box>
      <label
        cssClasses={["notif-summary"]}
        xalign={0}
        wrap
        maxWidthChars={40}
        label={note.summary}
      />
      <label
        cssClasses={["notif-body"]}
        xalign={0}
        wrap
        wrapMode={Pango.WrapMode.WORD_CHAR}
        maxWidthChars={40}
        lines={4}
        ellipsize={Pango.EllipsizeMode.END}
        visible={note.body !== ""}
        label={note.body}
      />
      <box spacing={6} visible={note.actions.length > 0}>
        {note.actions.map((a) => (
          <button
            cssClasses={["set-btn"]}
            onClicked={() => {
              notifd?.get_notification(note.id)?.invoke(a.id)
              onClose()
            }}
          >
            <label label={a.label} />
          </button>
        ))}
      </box>
    </box>
  )
}

// Un solo botón para todo: paquetes del sistema y versión de MacDots.
function updateAll() {
  toggleNotifications()
  void launchUpdaterInTerminal().then(() => {
    refreshPendingUpdates()
    return checkRemoteUpdate()
  })
}

function Updates() {
  return (
    <box
      orientation={Gtk.Orientation.VERTICAL}
      cssClasses={["notif"]}
      spacing={6}
      $={(box: Gtk.Box) => {
        const sync = () =>
          box.set_visible(pendingUpdates.get() > 0 || updateStatus.get().available)
        pendingUpdates.subscribe(sync)
        updateStatus.subscribe(sync)
        sync()
      }}
    >
      <label cssClasses={["notif-summary"]} xalign={0} label={tx("Actualizaciones")} />
      <label
        cssClasses={["notif-body"]}
        xalign={0}
        visible={pendingUpdates((n) => n > 0)}
        label={pendingUpdates((n) => tx("{0} paquetes del sistema por actualizar", n))}
      />
      <label
        cssClasses={["notif-body"]}
        xalign={0}
        visible={updateStatus((u) => u.available)}
        label={updateStatus(
          (u) => `MacDots · ${tx("Actualización disponible ({0})", u.remoteSha)}`,
        )}
      />
      <button cssClasses={["set-btn"]} halign={Gtk.Align.START} onClicked={updateAll}>
        <label label={tx("Actualizar ahora")} />
      </button>
    </box>
  )
}

// Directos sin leer (los del canal general no avisan aquí).
export const unreadDirects = unread((u) =>
  Object.entries(u).reduce((sum, [conv, n]) => (conv ? sum + n : sum), 0),
)

function Directs() {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["notif"]} spacing={6} visible={unreadDirects((n) => n > 0)}>
      <label
        cssClasses={["notif-summary"]}
        xalign={0}
        label={unreadDirects((n) => tx("{0} mensajes directos sin leer", n))}
      />
      <button
        cssClasses={["set-btn"]}
        halign={Gtk.Align.START}
        onClicked={() => {
          const conv = Object.keys(unread.get()).find((c) => c !== "")
          toggleNotifications()
          openChat(conv)
        }}
      >
        <label label={tx("Abrir chat")} />
      </button>
    </box>
  )
}

function buildWindows(monitor: Gdk.Monitor) {
  const anchor = Astal.WindowAnchor.TOP | Astal.WindowAnchor.RIGHT

  ;<window
    name="typetest-notif-popups"
    namespace="typetest-notif"
    cssClasses={["TransparentWindow"]}
    gdkmonitor={monitor}
    layer={Astal.Layer.OVERLAY}
    anchor={anchor}
    visible={false}
    $={(self: Astal.Window) => {
      popupWin = self
      app.add_window(self)
    }}
  >
    <box
      orientation={Gtk.Orientation.VERTICAL}
      cssClasses={["notif-stack"]}
      spacing={8}
    >
      <For each={popups}>
        {(note: Note) => <Card note={note} onClose={() => dismiss(note.id)} />}
      </For>
    </box>
  </window>

  ;<window
    name="typetest-notif-center"
    namespace="typetest-notif"
    cssClasses={["TransparentWindow"]}
    gdkmonitor={monitor}
    layer={Astal.Layer.OVERLAY}
    anchor={anchor}
    // Pegado a la barra como los demás desplegables: sin franja muerta.
    exclusivity={Astal.Exclusivity.IGNORE}
    marginTop={44}
    keymode={Astal.Keymode.ON_DEMAND}
    visible={false}
    $={(self: Astal.Window) => {
      centerWin = self
      app.add_window(self)
    }}
  >
    <Gtk.EventControllerKey
      onKeyPressed={(_c, key) => {
        if (key === Gdk.KEY_Escape) toggleNotifications()
        return false
      }}
    />
    {/* El margen transparente también cuenta: el cursor llega desde la campana */}
    <box cssClasses={["notif-pad"]}>
      <Gtk.EventControllerMotion
        $={(ctrl: Gtk.EventControllerMotion) => bindMotion(ctrl, hoverCenter)}
      />
      <box
        orientation={Gtk.Orientation.VERTICAL}
        cssClasses={["notif-center"]}
        spacing={10}
      >
        <box spacing={8}>
          <label
            cssClasses={["notif-title"]}
            xalign={0}
            hexpand
            label={tx("Notificaciones")}
          />
          <button
            cssClasses={["set-btn"]}
            sensitive={history((h) => h.length > 0)}
            onClicked={clearNotifications}
          >
            <label label={tx("Borrar todo")} />
          </button>
        </box>
        <label
          cssClasses={["chat-online"]}
          xalign={0}
          visible={online((o) => o.length > 0)}
          label={online((o) => tx("{0} usando MacDots ahora", o.length))}
        />
        <Directs />
        <Updates />
        <label
          cssClasses={["notif-empty"]}
          label={tx("No hay nada pendiente")}
          $={(label: Gtk.Label) => {
            const sync = () =>
              label.set_visible(
                history.get().length === 0 &&
                  pendingUpdates.get() === 0 &&
                  !updateStatus.get().available,
              )
            history.subscribe(sync)
            pendingUpdates.subscribe(sync)
            updateStatus.subscribe(sync)
            sync()
          }}
        />
        <Gtk.ScrolledWindow
          hscrollbarPolicy={Gtk.PolicyType.NEVER}
          propagateNaturalHeight
          maxContentHeight={520}
          visible={history((h) => h.length > 0)}
        >
          <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
            <For each={history}>
              {(note: Note) => (
                <Card note={note} onClose={() => dismiss(note.id)} />
              )}
            </For>
          </box>
        </Gtk.ScrolledWindow>
      </box>
    </box>
  </window>
}

export async function initNotifications() {
  const monitor = app.get_monitors()[0]
  if (!monitor) return
  createRoot(() => buildWindows(monitor))
  let lib: any
  try {
    lib = (await import("gi://AstalNotifd" as string)).default
  } catch {
    return // sin biblioteca: mako
  }
  try {
    notifd = lib.get_default()
    // El historial lo decide la persona, no la caducidad que pida cada app.
    notifd.ignore_timeout = true
    notifd.dont_disturb = userSettings.get().dnd
    userSettings.subscribe(() => {
      notifd.dont_disturb = userSettings.get().dnd
    })
    notifd.connect("notified", (_n: unknown, id: number) => {
      const raw = notifd.get_notification(id)
      if (!raw) return
      const note = toNote(raw)
      refreshHistory()
      if (centerOpen.get()) return
      if (!userSettings.get().dnd || note.critical) showPopup(note)
    })
    notifd.connect("resolved", (_n: unknown, id: number) => {
      hidePopup(id)
      refreshHistory()
    })
    refreshHistory()
    setNotifActive(true)
  } catch (e) {
    console.error("[typetest] notificaciones:", String(e))
  }
}
