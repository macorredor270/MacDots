pragma ComponentBehavior: Bound
import QtQuick
import qs.services
import qs.theme
import qs.widgets

// A part of the update and what went wrong in it.
Column {
    id: root

    required property var modelData
    readonly property bool running: modelData.state === "running"
    readonly property var marks: ({
            running: ["•", Colors.text],
            done: ["✓", Colors.textMuted],
            warning: ["!", Colors.warning],
            failed: ["✗", Colors.critical]
        })

    bottomPadding: Metrics.space2

    Item {
        height: 20
        width: root.width

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: root.marks[root.modelData.state][1]
            font.weight: Font.DemiBold
            horizontalAlignment: Text.AlignHCenter
            text: root.marks[root.modelData.state][0]
            width: Metrics.icon
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: root.modelData.state === "done" ? Colors.textMuted : Colors.text
            text: root.modelData.title || I18n.tr("updates.downloading")
            width: root.width - x
            x: Metrics.space6
        }
    }

    Repeater {
        model: root.modelData.notes

        Label {
            required property var modelData

            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: modelData.text
            width: root.width - x
            wrapMode: Text.Wrap
            x: Metrics.space6
        }
    }

    Label {
        color: Colors.textMuted
        font.pixelSize: Typography.small
        text: Updates.progress?.activity ?? ""
        visible: root.running && text !== ""
        width: root.width - x
        x: Metrics.space6
    }
}
