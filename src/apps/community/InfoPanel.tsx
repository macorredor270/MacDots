// Panel derecho: quién está en línea o el perfil de alguien.
import { Gtk } from "ags/gtk4"
import { For, With, createComputed } from "ags"
import { tx } from "../../i18n"
import { updateSettings, userSettings } from "../../services/settings"
import { block, blocked, hasAge, me, online, openConversation, people } from "../../services/community"
import { Avatar, displayName, panel, setPanel } from "./common"
import { pickAvatar } from "./AvatarCrop"
import { Person } from "./Sidebar"

function Members() {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
      <label cssClasses={["tg-section"]} xalign={0} label={online((o) => tx("En línea — {0}", o.length))} />
      <Gtk.ScrolledWindow vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
        <box orientation={Gtk.Orientation.VERTICAL} spacing={2} valign={Gtk.Align.START}>
          <For each={online}>{(uid: string) => <Person uid={uid} />}</For>
        </box>
      </Gtk.ScrolledWindow>
    </box>
  )
}

function Profile({ uid }: { uid: string }) {
  const mine = uid === me.get()?.uid
  return (
    <box orientation={Gtk.Orientation.VERTICAL} spacing={12}>
      {mine ? (
        <button cssClasses={["tg-plain", "tg-avatar-btn"]} halign={Gtk.Align.CENTER} tooltipText={tx("Cambiar foto")} onClicked={() => pickAvatar()}>
          <Avatar uid={uid} size={88} />
        </button>
      ) : (
        <Avatar uid={uid} size={88} />
      )}
      <label cssClasses={["tg-title"]} label={displayName(uid)} />
      <label cssClasses={["tg-online"]} label={online((o) => (o.includes(uid) ? tx("en línea") : tx("desconectado")))} />
      {mine ? (
        <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
          <entry
            cssClasses={["tg-field"]}
            maxLength={16}
            placeholderText={tx("Tu apodo")}
            $={(e: Gtk.Entry) => {
              e.set_text(userSettings.get().nick)
              e.connect("notify::text", () => updateSettings({ nick: e.text }))
            }}
          />
          <entry
            cssClasses={["tg-field"]}
            maxLength={80}
            placeholderText={tx("Tu frase")}
            $={(e: Gtk.Entry) => {
              e.set_text(userSettings.get().frase)
              e.connect("notify::text", () => updateSettings({ frase: e.text }))
            }}
          />
          <button cssClasses={["tg-action"]} onClicked={() => pickAvatar()}>
            <label label={tx("Cambiar foto")} />
          </button>
        </box>
      ) : (
        <box orientation={Gtk.Orientation.VERTICAL} spacing={8}>
          <label
            cssClasses={["tg-preview"]}
            wrap
            maxWidthChars={24}
            justify={Gtk.Justification.CENTER}
            label={people((all) => all[uid]?.frase ?? "")}
          />
          <label
            cssClasses={["tg-meta"]}
            visible={people((all) => !!all[uid]?.publica)}
            label={people((all) => tx("Clave: {0}", all[uid]?.publica.slice(-8) ?? ""))}
          />
          <button
            cssClasses={["tg-action", "primary"]}
            sensitive={hasAge()}
            onClicked={() => {
              openConversation(uid)
              setPanel(null)
            }}
          >
            <label label={tx("Mensaje")} />
          </button>
          <button cssClasses={["tg-action"]} onClicked={() => void block(uid, !blocked.get().includes(uid))}>
            <label label={blocked((b) => (b.includes(uid) ? tx("Desbloquear") : tx("Bloquear")))} />
          </button>
        </box>
      )}
    </box>
  )
}

export function InfoPanel() {
  return (
    <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-info"]} widthRequest={256} visible={panel((p) => p !== null)}>
      <button cssClasses={["tg-icon"]} halign={Gtk.Align.END} tooltipText={tx("Cerrar")} onClicked={() => setPanel(null)}>
        <image iconName="window-close-symbolic" />
      </button>
      <box orientation={Gtk.Orientation.VERTICAL} vexpand>
        <With value={panel}>
          {(uid) => (uid === null ? <box visible={false} /> : uid ? <Profile uid={uid} /> : <Members />)}
        </With>
      </box>
    </box>
  )
}
