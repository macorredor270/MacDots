// Columna izquierda: buscador, conversaciones, gente en línea y tu perfil.
import Pango from "gi://Pango"
import { Gtk } from "ags/gtk4"
import { For, With, createComputed } from "ags"
import { tx } from "../../i18n"
import { userSettings } from "../../services/settings"
import { conversationOf, me, messages, online, openConversation, people, unread } from "../../services/community"
import { Avatar, GeneralBadge, conversation, displayName, nickName, query, setPanel, setQuery, stamp } from "./common"

function Conversation({ uid }: { uid: string }) {
  const last = createComputed([messages, me], (all, self) =>
    self ? [...all].reverse().find((m) => conversationOf(m, self.uid) === uid) : undefined,
  )
  return (
    <button
      cssClasses={conversation((c) => (c === uid ? ["tg-conv", "active"] : ["tg-conv"]))}
      onClicked={() => openConversation(uid)}
    >
      <box spacing={10}>
        {uid ? <Avatar uid={uid} size={36} /> : <GeneralBadge size={36} />}
        <box orientation={Gtk.Orientation.VERTICAL} spacing={2} hexpand valign={Gtk.Align.CENTER}>
          <box spacing={6}>
            <label
              cssClasses={["tg-name"]}
              xalign={0}
              hexpand
              ellipsize={Pango.EllipsizeMode.END}
              label={uid ? nickName(uid) : "general"}
            />
            <label cssClasses={["tg-time"]} label={last((m) => (m ? stamp(m.t, "%H:%M") : ""))} />
          </box>
          <box spacing={6}>
            <label
              cssClasses={["tg-preview"]}
              xalign={0}
              hexpand
              ellipsize={Pango.EllipsizeMode.END}
              maxWidthChars={22}
              label={last((m) => {
                if (!m) return tx("Aún no hay mensajes")
                const body = m.text || m.file?.name || ""
                return uid ? body : `${people.get()[m.from]?.apodo ?? "anon"}: ${body}`
              })}
            />
            <label
              cssClasses={["chat-badge"]}
              valign={Gtk.Align.CENTER}
              visible={unread((u) => !!u[uid])}
              label={unread((u) => String(u[uid] ?? ""))}
            />
          </box>
        </box>
      </box>
    </button>
  )
}

// El punto verde sobre el avatar dice que está; no hace falta escribirlo.
export function Person({ uid }: { uid: string }) {
  return (
    <button
      cssClasses={["tg-conv"]}
      visible={createComputed([query, people], (q, all) => !q || (all[uid]?.apodo ?? "anon").toLowerCase().includes(q))}
      onClicked={() => setPanel(uid)}
    >
      <box spacing={10}>
        <Gtk.Overlay>
          <Avatar uid={uid} size={28} />
          <box
            $type="overlay"
            cssClasses={online((o) => (o.includes(uid) ? ["tg-dot", "on"] : ["tg-dot"]))}
            halign={Gtk.Align.END}
            valign={Gtk.Align.END}
          />
        </Gtk.Overlay>
        <label cssClasses={["tg-person"]} xalign={0} ellipsize={Pango.EllipsizeMode.END} maxWidthChars={20} label={displayName(uid)} />
      </box>
    </button>
  )
}

export function Sidebar() {
  // Primero el general; los directos, del más reciente al más antiguo.
  const chats = createComputed([messages, conversation, me, query, people], (all, conv, self, q, names) => {
    if (!self) return [""]
    const ids: string[] = []
    for (const m of [...all].reverse()) {
      const id = conversationOf(m, self.uid)
      if (id && !ids.includes(id)) ids.push(id)
    }
    if (conv && !ids.includes(conv)) ids.unshift(conv)
    return ["", ...ids].filter((id) => !q || (id ? (names[id]?.apodo ?? "anon") : "general").toLowerCase().includes(q))
  })
  // Gente conectada con la que aún no has hablado.
  const others = createComputed([online, chats, me], (on, ids, self) => on.filter((u) => u !== self?.uid && !ids.includes(u)))

  return (
    <box orientation={Gtk.Orientation.VERTICAL} cssClasses={["tg-side"]} widthRequest={272} hexpand={false}>
      <box cssClasses={["tg-bar"]}>
        <entry
          cssClasses={["tg-search"]}
          hexpand
          valign={Gtk.Align.CENTER}
          primaryIconName="system-search-symbolic"
          placeholderText={tx("Buscar")}
          $={(e: Gtk.Entry) => e.connect("notify::text", () => setQuery(e.text.trim().toLowerCase()))}
        />
      </box>
      <Gtk.ScrolledWindow vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
        <box orientation={Gtk.Orientation.VERTICAL} spacing={2} cssClasses={["tg-list"]} valign={Gtk.Align.START}>
          <box orientation={Gtk.Orientation.VERTICAL} spacing={2}>
            <For each={chats}>{(uid: string) => <Conversation uid={uid} />}</For>
          </box>
          <label
            cssClasses={["tg-section"]}
            xalign={0}
            visible={others((o) => o.length > 0)}
            label={others((o) => tx("En línea — {0}", o.length))}
          />
          <box orientation={Gtk.Orientation.VERTICAL} spacing={2}>
            <For each={others}>{(uid: string) => <Person uid={uid} />}</For>
          </box>
        </box>
      </Gtk.ScrolledWindow>
      <box>
        <With value={me}>
          {(self) =>
            self && (
              <button cssClasses={["tg-self"]} hexpand onClicked={() => setPanel(self.uid)}>
                <box spacing={10}>
                  <Avatar uid={self.uid} size={30} />
                  <label
                    cssClasses={userSettings((s) => (s.nick.trim() ? ["tg-name"] : ["tg-name", "tg-todo"]))}
                    xalign={0}
                    hexpand
                    ellipsize={Pango.EllipsizeMode.END}
                    label={createComputed([userSettings, people], (s) => (s.nick.trim() ? `${s.nick.trim()}#${self.uid.slice(0, 4)}` : tx("Elige tu apodo")))}
                  />
                  <image iconName="document-edit-symbolic" />
                </box>
              </button>
            )
          }
        </With>
      </box>
    </box>
  )
}
