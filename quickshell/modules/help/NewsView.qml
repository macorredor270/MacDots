import QtQuick
import qs.services

// The changes of the last versions, from their commits: "1a2b3c4 · fix(bar): text".
Sheet {
    readonly property var kinds: ({
            feat: "news.new",
            fix: "news.fixed",
            "": "news.other"
        })

    axis: 136
    groups: {
        const changes = (Macd.system?.changes ?? []).map(line => {
            const [, kind, side, text] = line.match(/^\w+ · (?:(\w+)(?:\(([^)]*)\))?!?: )?(.*)$/) ?? [];
            return {
                kind: kinds[kind] ? kind : "",
                side: side ?? "",
                text: (text ?? line).replace(/^./, first => first.toUpperCase())
            };
        });
        return Object.keys(kinds).map(kind => ({
                    title: I18n.tr(kinds[kind]),
                    rows: changes.filter(change => change.kind === kind)
                })).filter(group => group.rows.length > 0);
    }

    Component.onCompleted: Macd.send("get_system", {})
}
