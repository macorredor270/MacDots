import QtQuick
import qs.services

// The changes of the last versions, from their commits: "1a2b3c4 · fix(bar): text".
Sheet {
    id: root

    property string filter

    readonly property var kinds: ({
            feat: "news.new",
            fix: "news.fixed",
            "": "news.other"
        })

    empty: I18n.has("news.none") ? I18n.tr("news.none") : I18n.tr("shortcuts.none")
    headerSubtitle: [Macd.system?.compositor, Macd.system?.kernel, Macd.system?.commit ? `#${Macd.system.commit}` : ""].filter(Boolean).join("  ·  ")
    headerTitle: Macd.system?.os ? `MacDots · ${Macd.system.os}` : ""
    groups: {
        const wanted = filter.toLowerCase().trim();
        const changes = (Macd.system?.changes ?? []).map(line => {
            const [, kind, side, text] = line.match(/^\w+ · (?:(\w+)(?:\(([^)]*)\))?!?: )?(.*)$/) ?? [];
            return {
                kind: kind && Object.hasOwn(kinds, kind) ? kind : "",
                side: side ?? "",
                text: (text ?? line).replace(/^./, first => first.toUpperCase())
            };
        }).filter(change => !/^Merge\b/i.test(change.text) && (wanted === "" || `${change.side} ${change.text}`.toLowerCase().includes(wanted)));
        return Object.keys(kinds).map(kind => ({
                    title: I18n.tr(kinds[kind]),
                    rows: changes.filter(change => change.kind === kind)
                })).filter(group => group.rows.length > 0);
    }

    Component.onCompleted: Macd.send("get_system", {})
    onFilterChanged: contentY = 0
}
