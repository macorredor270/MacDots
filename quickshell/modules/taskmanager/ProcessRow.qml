import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// One application, one of its processes, or the name of a section.
Rectangle {
    id: root

    required property var row
    property bool selected
    property bool current
    property bool unfolded
    // Programs without an icon of their own get the one of the theme for programs.
    readonly property string image: row.header ? "" : Apps.icon(row.app) || Quickshell.iconPath("application-x-executable", true)

    signal clicked
    signal menuRequested(real x, real y)
    signal unfoldRequested

    Accessible.description: row.detail ?? ""
    Accessible.name: row.title
    Accessible.role: row.header ? Accessible.Heading : Accessible.ListItem
    Accessible.onPressAction: clicked()
    border.color: current ? Colors.borderStrong : "transparent"
    color: selected ? Colors.pressed : mouse.containsMouse && !row.header ? Colors.hover : "transparent"
    implicitHeight: row.header ? 32 : 26
    radius: Metrics.radiusSmall

    MouseArea {
        id: mouse

        acceptedButtons: Qt.LeftButton | Qt.RightButton
        anchors.fill: parent
        enabled: !root.row.header
        hoverEnabled: true

        onClicked: event => {
            if (event.button === Qt.RightButton)
                root.menuRequested(event.x, event.y);
            else
                root.clicked();
        }
    }

    Label {
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Metrics.space1
        anchors.left: parent.left
        anchors.leftMargin: Metrics.space2
        font.weight: Font.DemiBold
        text: root.row.title
        visible: root.row.header
    }

    RowLayout {
        spacing: Metrics.space3
        visible: !root.row.header

        anchors {
            fill: parent
            leftMargin: Metrics.space2
            rightMargin: Metrics.space2
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Metrics.space2

            Item {
                Layout.preferredHeight: 20
                Layout.preferredWidth: 14

                Icon {
                    anchors.centerIn: parent
                    name: root.unfolded ? "chevron-down" : "chevron-right"
                    size: 12
                    visible: (root.row.count ?? 1) > 1
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    enabled: (root.row.count ?? 1) > 1

                    onClicked: root.unfoldRequested()
                }
            }

            // Processes of an unfolded application keep the space, so that the names line up.
            Item {
                Layout.leftMargin: root.row.child ? Metrics.space4 : 0
                Layout.preferredHeight: 16
                Layout.preferredWidth: 16

                Image {
                    anchors.fill: parent
                    source: root.image
                    sourceSize: Qt.size(32, 32)
                    visible: root.image !== "" && !root.row.child
                }
            }

            Label {
                color: root.row.child ? Colors.textMuted : Colors.text
                text: (root.row.count ?? 1) > 1 ? `${root.row.title} (${root.row.count})` : root.row.title
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textFaint
                font.pixelSize: Typography.caption
                text: mouse.containsMouse ? root.row.detail ?? "" : ""
            }
        }

        Cell {
            Layout.preferredWidth: 60
            color: Colors.textFaint
            text: root.row.pid ?? ""
        }

        Cell {
            Layout.preferredWidth: 70
            color: Colors.textFaint
            horizontalAlignment: Text.AlignLeft
            text: root.row.user ?? ""
        }

        Heat {
            share: (root.row.cpu ?? 0) / 25
            text: (root.row.cpu ?? 0) < 0.05 ? "0%" : `${root.row.cpu.toFixed(1)}%`
        }

        Heat {
            share: (root.row.memory ?? 0) / (2 * 1073741824)
            text: Units.size(root.row.memory ?? 0)
        }
    }

    component Cell: Label {
        font.features: Typography.tabular
        font.pixelSize: Typography.small
        horizontalAlignment: Text.AlignRight
    }

    // Tinted more the more it uses.
    component Heat: Rectangle {
        id: heat

        required property real share
        required property string text

        Layout.fillHeight: true
        Layout.preferredWidth: 80
        color: Qt.alpha(Colors.action, 0.04 + 0.3 * Math.min(1, share))

        Cell {
            anchors.fill: parent
            anchors.rightMargin: Metrics.space2
            text: heat.text
            verticalAlignment: Text.AlignVCenter
        }
    }
}
