pragma ComponentBehavior: Bound
import QtQuick
import qs.services
import qs.theme
import qs.widgets

Column {
    spacing: Metrics.space3

    Label {
        font.weight: Font.DemiBold
        text: I18n.tr("workspaces.title")
    }

    Grid {
        columns: 5
        spacing: Metrics.space2

        Repeater {
            id: tiles

            model: 10

            Rectangle {
                id: tile

                required property int index
                readonly property int number: index + 1
                readonly property var windows: Workspaces.windows(number)
                readonly property bool current: Workspaces.activeOn(Popovers.screen) === number

                function choose(): void {
                    Workspaces.show(number);
                    Popovers.close();
                }

                function focusIndex(next: int): void {
                    const target = tiles.itemAt((next + 10) % 10);
                    if (target)
                        target.forceActiveFocus(Qt.TabFocusReason);
                }

                Accessible.name: Workspaces.describe(number)
                Accessible.role: Accessible.Button
                Accessible.onPressAction: choose()
                activeFocusOnTab: true
                border.color: current || activeFocus ? Colors.accent : Colors.line
                color: mouse.containsMouse || current ? Colors.hover : Colors.control

                Behavior on color {
                    ColorAnimation {
                        duration: Motion.fast
                    }
                }
                focus: current
                height: 60
                radius: Metrics.radiusControl + 2
                width: 96

                Keys.onDownPressed: focusIndex(index + 5)
                Keys.onLeftPressed: focusIndex(index - 1)
                Keys.onReturnPressed: choose()
                Keys.onRightPressed: focusIndex(index + 1)
                Keys.onSpacePressed: choose()
                Keys.onUpPressed: focusIndex(index - 5)

                Label {
                    color: tile.current ? Colors.text : Colors.textMuted
                    font.pixelSize: Typography.small
                    text: tile.number
                    x: Metrics.space2
                    y: Metrics.space1 + 1
                }

                Row {
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: Metrics.space2
                    anchors.horizontalCenter: parent.horizontalCenter
                    spacing: Metrics.space1

                    Repeater {
                        model: tile.windows.slice(0, 3)

                        Image {
                            required property var modelData

                            asynchronous: true
                            fillMode: Image.PreserveAspectFit
                            height: 20
                            source: Apps.icon(modelData.wayland?.appId ?? "") || Qt.resolvedUrl("../../assets/icons/desktop.svg")
                            sourceSize: Qt.size(40, 40)
                            width: 20
                        }
                    }

                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        color: Colors.textMuted
                        font.pixelSize: Typography.small
                        text: `+${tile.windows.length - 3}`
                        visible: tile.windows.length > 3
                    }
                }

                MouseArea {
                    id: mouse

                    anchors.fill: parent
                    hoverEnabled: true

                    onClicked: tile.choose()
                }
            }
        }
    }
}
