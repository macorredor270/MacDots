pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// Workspaces 1 to 5, plus 6 to 10 while they are in use. Right click: map of all of them.
Item {
    id: root

    required property ShellScreen screen
    readonly property string popover: "workspaces"
    readonly property int activeId: Workspaces.activeOn(screen)
    readonly property var shownIds: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].filter(id => id <= 5 || id === activeId || Workspaces.usedIds.includes(id))

    implicitHeight: numbers.height
    implicitWidth: numbers.width

    Component.onCompleted: Popovers.register(root)
    Component.onDestruction: Popovers.unregister(root)

    Row {
        id: numbers

        Repeater {
            model: root.shownIds

            Pill {
                id: button

                required property int modelData
                readonly property bool current: modelData === root.activeId
                readonly property bool occupied: Workspaces.windows(modelData).length > 0

                acceptedButtons: Qt.LeftButton | Qt.RightButton
                leftPadding: Metrics.space1 + 2
                rightPadding: Metrics.space1 + 2
                tooltip: Workspaces.describe(modelData)

                onClicked: pressed => {
                    if (pressed === Qt.RightButton)
                        Popovers.toggle(root);
                    else
                        Workspaces.show(modelData);
                }
                onScrolled: up => Workspaces.step(up ? -1 : 1)

                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    color: button.current || button.occupied ? Colors.text : Colors.textMuted
                    font.weight: button.current ? Font.DemiBold : Font.Normal
                    horizontalAlignment: Text.AlignHCenter
                    text: button.modelData
                    // The same for all: a bold one or the 10 do not move the rest.
                    width: Metrics.icon
                }
            }
        }
    }

    // The line of the start screen, under the one in use.
    Rectangle {
        readonly property real step: root.width / root.shownIds.length

        anchors.bottom: parent.bottom
        color: Colors.accent
        height: 2
        width: Metrics.icon
        x: root.shownIds.indexOf(root.activeId) * step + (step - width) / 2

        Behavior on x {
            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.easing
            }
        }
    }
}
