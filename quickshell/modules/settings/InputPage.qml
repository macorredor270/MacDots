pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    // Without the English that goes along with layouts that have no Latin letters.
    readonly property string chosen: (Macd.settings.kbLayout ?? "").replace(/^us,/, "")
    readonly property var layouts: {
        const wanted = search.text.toLowerCase();
        const system = {
            id: "",
            name: I18n.tr("settings.kbLayout.system")
        };
        return [system, ...Macd.layouts].filter(layout => `${layout.name} ${layout.id}`.toLowerCase().includes(wanted));
    }

    title: I18n.tr("settings.input")

    Component.onCompleted: Macd.send("get_keyboard_layouts", {})

    Group {
        title: I18n.tr("settings.kbLayout")

        Field {
            id: search

            Layout.fillWidth: true
            placeholder: I18n.tr("settings.kbLayout.search")

            onCancelled: Windows.close()
        }

        ListView {
            Layout.fillWidth: true
            Layout.preferredHeight: 192
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            model: root.layouts

            delegate: ListRow {
                required property var modelData

                marked: modelData.id === root.chosen
                meta: modelData.id
                text: modelData.name
                width: ListView.view.width

                onClicked: Macd.set("kbLayout", modelData.id)
            }
        }
    }

    Group {
        SliderRow {
            format: value => value.toFixed(2)
            from: -1
            key: "mouseSens"
            step: 0.05
            to: 1
        }

        ToggleRow {
            key: "naturalScroll"
        }
    }
}
