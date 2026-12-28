import QtQuick
import QtQuick.Layouts
import qs.theme

// Name and, if it is not enough, what it does; its control on the right.
Item {
    id: root

    required property string title
    property string about
    default property alias controls: row.data

    Layout.fillWidth: true
    implicitHeight: Math.max(Metrics.row, row.implicitHeight + Metrics.space2 * 2)
    implicitWidth: row.implicitWidth

    Separator {
        width: parent.width
    }

    RowLayout {
        id: row

        anchors.verticalCenter: parent.verticalCenter
        spacing: Metrics.space3
        width: parent.width

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Label {
                Layout.fillWidth: true
                text: root.title
                wrapMode: Text.Wrap
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.about
                visible: text !== ""
                wrapMode: Text.Wrap
            }
        }
    }
}
