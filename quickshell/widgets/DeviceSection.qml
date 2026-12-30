pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme

// Radio with its switch and the list of what it can see.
ColumnLayout {
    id: root

    required property string icon
    required property string title
    required property string status
    required property bool on
    required property var items
    required property Component row
    property bool usable: true
    property bool foldable: true
    property bool expanded
    // In a window: tall rows and the whole list, because the page scrolls.
    property bool roomy
    readonly property bool listing: visible && usable && on && expanded

    signal toggled(on: bool)

    spacing: Metrics.space2

    RowLayout {
        spacing: Metrics.space2 + 2

        Icon {
            name: root.icon
            opacity: root.usable && root.on ? 1 : 0.4
            visible: !root.roomy
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Label {
                Layout.fillWidth: true
                font.weight: root.roomy ? Font.DemiBold : Font.Normal
                text: root.title
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.status
                // The tall list already says it.
                visible: text !== "" && !(root.roomy && root.listing && root.items.length > 0)
                wrapMode: Text.Wrap
            }
        }

        IconButton {
            icon: "chevron-down"
            label: I18n.tr("wifi.refresh")
            rotation: root.expanded ? 180 : 0
            visible: root.foldable && root.on

            onClicked: root.expanded = !root.expanded
        }

        Switch {
            checked: root.on
            label: root.title
            visible: root.usable

            onToggled: on => root.toggled(on)
        }
    }

    ListView {
        Layout.fillWidth: true
        Layout.preferredHeight: root.roomy ? contentHeight : Math.min(contentHeight, 196)
        boundsBehavior: Flickable.StopAtBounds
        clip: !root.roomy
        delegate: root.row
        interactive: !root.roomy
        // Not by its height: layouts give none to what is hidden, and it would never show up.
        visible: root.listing && count > 0

        model: ScriptModel {
            values: root.listing ? root.items : []
        }
    }
}
