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
    // The list has the keyboard.
    property bool focused
    property bool unfolded
    readonly property bool many: row.count > 1
    // Programs without an icon of their own get the one of the theme for programs.
    readonly property string image: row.header || row.child ? "" : Apps.icon(row.app) || Quickshell.iconPath("application-x-executable", true)

    signal clicked
    signal menuRequested(real x, real y)
    signal unfoldRequested

    Accessible.description: row.detail ?? ""
    Accessible.name: row.title
    Accessible.role: row.header ? Accessible.Heading : Accessible.ListItem
    Accessible.selected: selected
    Accessible.onPressAction: clicked()
    color: selected ? Colors.pressed : mouse.containsMouse ? Colors.hover : "transparent"
    Behavior on color {
        ColorAnimation {
            duration: Motion.fast
        }
    }
    implicitHeight: Metrics.control

    Rectangle {
        color: Colors.accent
        height: parent.height
        visible: root.selected && root.focused
        width: 2
    }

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
        onDoubleClicked: {
            if (root.many)
                root.unfoldRequested();
        }
    }

    Label {
        color: Colors.textMuted
        font.pixelSize: Typography.small
        font.weight: Font.DemiBold
        text: root.row.title
        visible: root.row.header
        x: Metrics.space3

        anchors.verticalCenter: parent.verticalCenter
    }

    RowLayout {
        spacing: Metrics.space3
        visible: !root.row.header

        anchors {
            fill: parent
            leftMargin: Metrics.space3
            rightMargin: Metrics.space4
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Metrics.space2

            Item {
                Layout.fillHeight: true
                Layout.preferredWidth: Metrics.icon

                Icon {
                    anchors.centerIn: parent
                    name: root.unfolded ? "chevron-down" : "chevron-right"
                    size: 12
                    visible: root.many
                }

                MouseArea {
                    anchors.fill: parent
                    enabled: root.many

                    onClicked: root.unfoldRequested()
                }
            }

            // Processes of an unfolded application keep the space, so that the names line up.
            Image {
                Layout.preferredHeight: Metrics.icon
                Layout.preferredWidth: Metrics.icon
                asynchronous: true
                source: root.image
                sourceSize: Qt.size(32, 32)
            }

            Label {
                Layout.maximumWidth: implicitWidth
                text: root.row.title
            }

            Label {
                color: Colors.textMuted
                text: root.row.count ?? ""
                visible: root.many
            }

            Label {
                color: Colors.warning
                font.pixelSize: Typography.small
                text: I18n.tr("tasks.paused")
                visible: root.row.paused ?? false
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                elide: Text.ElideMiddle
                font.family: Typography.mono
                font.pixelSize: Typography.small
                text: mouse.containsMouse || root.selected ? root.row.detail ?? "" : ""
            }
        }

        Number {
            Layout.preferredWidth: 64
            color: Colors.textMuted
            text: root.row.pid || ""
        }

        Label {
            Layout.preferredWidth: 96
            color: Colors.textMuted
            text: root.row.user ?? ""
        }

        Number {
            Layout.preferredWidth: 64
            color: root.row.cpu < 0.05 ? Colors.textMuted : Colors.text
            text: `${(root.row.cpu ?? 0).toFixed(1)}%`
        }

        Number {
            Layout.preferredWidth: 88
            text: Units.size(root.row.memory ?? 0)
        }
    }

    component Number: Label {
        horizontalAlignment: Text.AlignRight
    }
}
