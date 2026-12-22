import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// Slides to either side to dismiss it.
Rectangle {
    id: root

    required property var note
    required property bool full

    signal dismissed

    border.color: "#33ffffff"
    color: "#b3101014"
    height: layout.implicitHeight + Metrics.space3 * 2
    opacity: Math.max(0.15, 1 - Math.abs(x) / 260)
    radius: Metrics.radiusCard

    DragHandler {
        yAxis.enabled: false

        onActiveChanged: {
            if (active)
                return;
            if (Math.abs(root.x) > 110)
                root.dismissed();
            else
                back.restart();
        }
    }

    NumberAnimation {
        id: back

        duration: Motion.normal
        easing.type: Motion.easing
        property: "x"
        target: root
        to: 0
    }

    ColumnLayout {
        id: layout

        spacing: 2

        anchors {
            left: parent.left
            margins: Metrics.space3
            right: parent.right
            top: parent.top
        }

        RowLayout {
            spacing: Metrics.space2

            Label {
                Layout.fillWidth: true
                color: "#b3ffffff"
                font.pixelSize: Typography.caption
                text: root.note.app
            }

            Label {
                color: "#b3ffffff"
                font.pixelSize: Typography.caption
                text: root.note.time
            }

            IconButton {
                icon: "close"
                iconSize: 14
                implicitHeight: 28
                implicitWidth: 28
                label: I18n.tr("lock.notes.dismiss")

                onClicked: root.dismissed()
            }
        }

        Label {
            Layout.fillWidth: true
            font.weight: Font.DemiBold
            text: root.note.title
        }

        Label {
            Layout.fillWidth: true
            color: "#d9ffffff"
            font.pixelSize: Typography.small
            maximumLineCount: 2
            text: root.note.body
            visible: root.full && text !== ""
            wrapMode: Text.Wrap
        }
    }
}
