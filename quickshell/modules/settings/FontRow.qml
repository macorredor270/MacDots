pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// The font of the clock, each one written with itself.
ColumnLayout {
    id: root

    property bool open
    readonly property string chosen: Macd.settings.lockFont ?? ""
    readonly property var fonts: {
        const wanted = search.text.trim().toLowerCase();
        return Qt.fontFamilies().filter(name => !/emoji|symbol|^\./i.test(name) && name.toLowerCase().includes(wanted));
    }

    Layout.fillWidth: true
    spacing: Metrics.space2

    SettingRow {
        title: I18n.tr("lock.font")

        TextButton {
            text: root.chosen

            onClicked: {
                root.open = !root.open;
                if (root.open)
                    search.focusInput();
            }
        }
    }

    Field {
        id: search

        Layout.fillWidth: true
        placeholder: I18n.tr("lock.font.search")
        visible: root.open

        onAccepted: {
            if (root.fonts.length > 0)
                Macd.set("lockFont", root.fonts[0]);
        }
        onCancelled: root.open = false
    }

    ListView {
        Layout.fillWidth: true
        Layout.preferredHeight: 32 * 6
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        model: root.open ? root.fonts : []
        visible: root.open

        delegate: ListRow {
            required property string modelData

            fontFamily: modelData
            marked: modelData === root.chosen
            text: modelData
            width: ListView.view.width

            onClicked: Macd.set("lockFont", modelData)
        }
    }
}
