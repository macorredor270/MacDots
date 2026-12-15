// Apartado «Comunidad» de Ajustes: interruptor, normas, perfil y acceso al chat.
// Misma estructura que el resto de páginas: cabecera, secciones con título y tarjetas.
import { Gtk } from "ags/gtk4"
import { Accessor } from "ags"
import { tx } from "../../i18n"
import { updateSettings, userSettings } from "../../services/settings"
import { online } from "../../services/community"
import { openChat } from "../community/ChatWindow"
import { ServiceBanner } from "../community/common"
import { ALL, isMuted, mutes, setMuted } from "../community/notify"

function Row(props: { title: string; desc: string; active: Accessor<boolean>; onToggle: (v: boolean) => void; visible?: Accessor<boolean> }) {
  return (
    <box spacing={12} cssClasses={["set-row"]} visible={props.visible ?? true}>
      <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand valign={Gtk.Align.CENTER}>
        <label cssClasses={["set-row-title"]} xalign={0} label={props.title} />
        <label cssClasses={["set-row-desc"]} xalign={0} wrap label={props.desc} />
      </box>
      <Gtk.Switch
        valign={Gtk.Align.CENTER}
        cssClasses={["set-gtk-switch"]}
        active={props.active}
        $={(sw: Gtk.Switch) => {
          sw.connect("state-set", (_s, state: boolean) => {
            if (state !== props.active.get()) props.onToggle(state)
            return true
          })
        }}
      />
    </box>
  )
}

export function CommunityPage({ visible, onLeave }: { visible: Accessor<boolean>; onLeave: () => void }) {
  const enabled = userSettings((s) => s.community)
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={16} visible={visible}>
      <centerbox cssClasses={["set-page-head"]}>
        <box $type="start" orientation={Gtk.Orientation.VERTICAL} spacing={3}>
          <label cssClasses={["set-page-title-plain"]} xalign={0} label={tx("Comunidad")} />
          <label cssClasses={["set-page-sub"]} xalign={0} label={tx("Chat general entre quienes usan MacDots")} />
        </box>
        <button
          $type="end"
          valign={Gtk.Align.CENTER}
          cssClasses={["set-btn", "primary"]}
          visible={enabled}
          onClicked={() => {
            // Ajustes es una capa por encima de todo: se aparta para ver el chat.
            onLeave()
            openChat()
          }}
        >
          <label label={tx("Abrir chat")} />
        </button>
      </centerbox>

      <ServiceBanner />

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Chat")} />
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
          <Row
            title={tx("Aparecer conectado y usar el chat")}
            desc={tx("Apagado no se envía nada. Encendido, se envían tu apodo, tu foto y lo que escribas.")}
            active={enabled}
            onToggle={(v) => updateSettings({ community: v })}
          />
          <Row
            title={tx("Avisos de mensajes nuevos")}
            desc={tx("Una notificación cuando alguien escribe en el chat")}
            visible={enabled}
            active={mutes((all) => !isMuted(all, ALL))}
            onToggle={(state) => {
              // Encender vuelve a avisar también de lo silenciado suelto.
              if (state) Object.keys(mutes.get()).forEach((conv) => setMuted(conv, null))
              else setMuted(ALL, 0)
            }}
          />
          <box cssClasses={["set-row"]} visible={enabled}>
            <label cssClasses={["set-row-title"]} xalign={0} hexpand label={tx("Personas conectadas ahora")} />
            <label cssClasses={["set-val-pill"]} valign={Gtk.Align.CENTER} label={online((o) => String(o.length))} />
          </box>
        </box>
      </box>

      <box orientation={Gtk.Orientation.VERTICAL} spacing={6}>
        <label cssClasses={["set-sub-lbl"]} xalign={0} label={tx("Normas")} />
        <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["set-group"]}>
          <box cssClasses={["set-row"]} orientation={Gtk.Orientation.VERTICAL} spacing={6}>
            <label
              cssClasses={["set-row-desc"]}
              xalign={0}
              wrap
              label={tx("Al activarlo aceptas las normas: nada ilegal, sin acoso ni spam. Las denuncias borran mensajes y se puede vetar.")}
            />
            <label
              cssClasses={["set-row-desc"]}
              xalign={0}
              wrap
              label={tx("Todo el mundo puede leer lo que escribas. No compartas datos personales.")}
            />
          </box>
        </box>
      </box>
    </box>
  )
}
