pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme

// Radio with its switch and, when unfolded, the list of what it can see.
ColumnLayout {
    id: root

    required property string icon
    required property string title
    required property string status
    required property bool on
    required property var items
    required property Component row
    property bool expanded

    signal toggled(on: bool)
    signal scan(on: bool)

    spacing: Metrics.space2

    Component.onDestruction: {
        if (expanded)
            scan(false);
    }
    onExpandedChanged: scan(expanded)
    onOnChanged: {
        if (!on)
            expanded = false;
    }

    RowLayout {
        spacing: Metrics.space2 + 2

        Icon {
            name: root.icon
            opacity: root.on ? 1 : 0.4
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Label {
                text: root.title
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.caption
                text: root.status
                visible: text !== ""
            }
        }

        IconButton {
            icon: "chevron-down"
            label: I18n.tr("wifi.refresh")
            rotation: root.expanded ? 180 : 0
            visible: root.on

            onClicked: root.expanded = !root.expanded
        }

        Switch {
            checked: root.on
            label: root.title

            onToggled: on => root.toggled(on)
        }
    }

    ListView {
        Layout.fillWidth: true
        Layout.preferredHeight: root.expanded ? Math.min(contentHeight, 196) : 0
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        delegate: root.row
        visible: height > 0

        Behavior on Layout.preferredHeight {
            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.easing
            }
        }

        model: ScriptModel {
            values: root.items
        }
    }
}
