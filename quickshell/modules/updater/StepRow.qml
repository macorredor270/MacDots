pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// A part of the update and what went wrong in it.
ColumnLayout {
    id: root

    required property var modelData
    readonly property var levels: ({
            running: Colors.accent,
            done: Colors.positive,
            warning: Colors.warning,
            failed: Colors.critical
        })

    spacing: Metrics.space1

    RowLayout {
        spacing: Metrics.space3

        Rectangle {
            color: root.levels[root.modelData.state]
            implicitHeight: 8
            implicitWidth: 8
            radius: 4
        }

        Label {
            Layout.fillWidth: true
            text: root.modelData.title || I18n.tr("updates.downloading")
        }

        Label {
            color: Colors.textFaint
            font.pixelSize: Typography.small
            text: root.modelData.done || ""
        }
    }

    Repeater {
        model: root.modelData.notes

        Label {
            required property var modelData

            Layout.fillWidth: true
            Layout.leftMargin: Metrics.space4 + Metrics.space1
            color: modelData.bad ? Colors.critical : Colors.warning
            font.pixelSize: Typography.small
            text: modelData.text
            wrapMode: Text.Wrap
        }
    }
}
