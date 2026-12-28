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
    readonly property int activeIndex: Math.max(0, shownIds.indexOf(activeId))
    readonly property int cellWidth: 24

    implicitHeight: Metrics.barHeight
    implicitWidth: numbers.implicitWidth

    Component.onCompleted: Popovers.register(root)
    Component.onDestruction: Popovers.unregister(root)

    Highlight {
        // The same as the background of a `Pill`.
        across: Metrics.barHeight - 7
        extent: root.cellWidth - 2
        place: root.activeIndex * root.cellWidth + 1
        shift: 3
    }

    Row {
        id: numbers

        height: parent.height

        Repeater {
            model: root.shownIds

            Pill {
                id: button

                required property int modelData
                readonly property bool current: modelData === root.activeId
                readonly property bool occupied: Workspaces.windows(modelData).length > 0

                acceptedButtons: Qt.LeftButton | Qt.RightButton
                hoverBackdrop: !button.current
                leftPadding: 4
                rightPadding: 4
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
                    color: Colors.text
                    font.pixelSize: Typography.body
                    font.weight: button.current ? Font.DemiBold : Font.Normal
                    horizontalAlignment: Text.AlignHCenter
                    opacity: button.current ? 1 : button.hovered ? 0.85 : button.occupied ? 0.65 : 0.35
                    text: button.modelData
                    width: Metrics.icon

                    Behavior on opacity {
                        NumberAnimation {
                            duration: Motion.normal
                            easing.type: Motion.easing
                        }
                    }
                }
            }
        }
    }
}
