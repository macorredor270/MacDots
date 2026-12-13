// Apartado «Comunidad» de Ajustes: interruptor, normas, perfil y acceso al chat.
import { Gtk } from "ags/gtk4"
import { Accessor } from "ags"
import { tx } from "../i18n"
import { updateSettings, userSettings } from "../services/settings"
import { online } from "../services/community"
import { openChat } from "../community/ChatWindow"
import { ALL, isMuted, mutes, setMuted } from "../community/notify"

export function CommunityPage({ visible, onLeave }: { visible: Accessor<boolean>; onLeave: () => void }) {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={12} visible={visible}>
      <box orientation={Gtk.Orientation.VERTICAL} spacing={3}>
        <label cssClasses={["set-page-title-plain"]} xalign={0} label={tx("Comunidad")} />
        <label cssClasses={["set-page-sub"]} xalign={0} label={tx("Chat general entre quienes usan MacDots")} />
      </box>

      <box spacing={12} cssClasses={["set-row"]}>
        <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand>
          <label cssClasses={["set-row-title"]} xalign={0} label={tx("Aparecer conectado y usar el chat")} />
          <label
            cssClasses={["set-row-desc"]}
            xalign={0}
            wrap
            label={tx("Apagado no se envía nada. Encendido, se envían tu apodo, tu foto y lo que escribas.")}
          />
        </box>
        <Gtk.Switch
          valign={Gtk.Align.CENTER}
          cssClasses={["set-gtk-switch"]}
          active={userSettings((s) => s.community)}
          $={(sw: Gtk.Switch) => {
            sw.connect("state-set", (_s, state: boolean) => {
              if (state !== userSettings.get().community) updateSettings({ community: state })
              return true
            })
          }}
        />
      </box>

      <box spacing={12} cssClasses={["set-row"]} visible={userSettings((s) => s.community)}>
        <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand>
          <label cssClasses={["set-row-title"]} xalign={0} label={tx("Avisos de mensajes nuevos")} />
          <label cssClasses={["set-row-desc"]} xalign={0} wrap label={tx("Una notificación cuando alguien escribe en el chat")} />
        </box>
        <Gtk.Switch
          valign={Gtk.Align.CENTER}
          cssClasses={["set-gtk-switch"]}
          active={mutes((all) => !isMuted(all, ALL))}
          $={(sw: Gtk.Switch) => {
            sw.connect("state-set", (_s, state: boolean) => {
              if (state === isMuted(mutes.get(), ALL)) {
                // Encender vuelve a avisar también de lo silenciado suelto.
                if (state) Object.keys(mutes.get()).forEach((conv) => setMuted(conv, null))
                else setMuted(ALL, 0)
              }
              return true
            })
          }}
        />
      </box>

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

      <box spacing={12} visible={userSettings((s) => s.community)}>
        <button
          cssClasses={["set-btn", "primary"]}
          onClicked={() => {
            // Ajustes es una capa por encima de todo: se aparta para ver el chat.
            onLeave()
            openChat()
          }}
        >
          <label label={tx("Abrir chat")} />
        </button>
        <label cssClasses={["chat-online"]} label={online((o) => tx("{0} usando MacDots ahora", o.length))} />
      </box>
    </box>
  )
}
