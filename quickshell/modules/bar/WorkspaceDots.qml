pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import qs.services
import qs.theme

// Workspaces 1 to 5, plus 6 to 10 while they are in use. Right click: map of all of them.
Row {
    id: root

    required property ShellScreen screen
    readonly property string popover: "workspaces"
    readonly property bool opensOnHover: false
    readonly property int activeId: Workspaces.activeOn(screen)
    readonly property var shownIds: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].filter(id => id <= 5 || id === activeId || Workspaces.usedIds.includes(id))

    Component.onCompleted: Popovers.register(root)
    Component.onDestruction: Popovers.unregister(root)

    HoverHandler {
        onHoveredChanged: {
            if (!Popovers.isOpen(root))
                return;
            if (hovered)
                Popovers.enter(root);
            else
                Popovers.leave();
        }
    }

    Repeater {
        model: root.shownIds

        Pill {
            id: button

            required property int modelData
            readonly property bool current: modelData === root.activeId
            readonly property bool occupied: Workspaces.windows(modelData).length > 0

            acceptedButtons: Qt.LeftButton | Qt.RightButton
            implicitWidth: dot.width + Metrics.space2 * 2
            tooltip: Workspaces.describe(modelData)

            onClicked: pressed => {
                if (pressed === Qt.RightButton)
                    Popovers.toggle(root);
                else
                    Workspaces.show(modelData);
            }
            onScrolled: up => Workspaces.step(up ? -1 : 1)

            Rectangle {
                id: dot

                anchors.verticalCenter: parent.verticalCenter
                color: button.current ? Colors.action : button.occupied ? Colors.textMuted : Colors.textFaint
                height: 6
                radius: 3
                width: button.current ? 20 : 6

                Behavior on color {
                    ColorAnimation {
                        duration: Motion.normal
                    }
                }
                Behavior on width {
                    NumberAnimation {
                        duration: Motion.normal
                        easing.type: Motion.easing
                    }
                }
            }
        }
    }
}
