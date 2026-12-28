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

    border.color: Colors.line
    color: Colors.raised
    height: layout.implicitHeight + Metrics.space2 + Metrics.space3
    opacity: Math.max(0.15, 1 - Math.abs(x) / 260)
    radius: Metrics.radiusMenu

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
            // The button of the first line has its own gap.
            topMargin: Metrics.space2
        }

        RowLayout {
            spacing: Metrics.space2

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.note.app
            }

            Label {
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.note.time
            }

            IconButton {
                Layout.rightMargin: -Metrics.space2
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
            font.pixelSize: Typography.small
            maximumLineCount: 2
            text: root.note.body
            visible: root.full && text !== ""
            wrapMode: Text.Wrap
        }
    }
}
