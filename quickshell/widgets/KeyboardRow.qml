import QtQuick
import qs.services

SettingRow {
    id: root

    title: I18n.tr("settings.kbLayout")

    Component.onCompleted: Macd.send("get_keyboard_layouts", {})

    Select {
        label: root.title
        options: [
            {
                value: "",
                text: I18n.tr("settings.kbLayout.system")
            },
            ...Macd.layouts.map(({
                    id,
                    name
                }) => ({
                        value: id,
                        text: name,
                        meta: id
                    }))]
        // Without the English that goes along with layouts that have no Latin letters.
        value: (Macd.settings.kbLayout ?? "").replace(/^us,/, "")

        onPicked: value => Macd.set("kbLayout", value)
    }
}
