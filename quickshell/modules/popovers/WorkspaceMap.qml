pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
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

                Accessible.name: Workspaces.describe(number)
                Accessible.role: Accessible.Button
                Accessible.onPressAction: choose()
                activeFocusOnTab: true
                border.color: current || activeFocus ? Colors.borderStrong : Colors.border
                color: mouse.containsMouse || current ? Colors.hover : Colors.subtle
                height: 60
                radius: Metrics.radiusSmall + 2
                width: 96

                Keys.onReturnPressed: choose()
                Keys.onSpacePressed: choose()

                Label {
                    color: tile.current ? Colors.text : Colors.textFaint
                    font.pixelSize: Typography.caption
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

                            height: 20
                            source: Apps.icon(modelData.wayland?.appId ?? "") || Qt.resolvedUrl("../../assets/icons/desktop.svg")
                            sourceSize: Qt.size(40, 40)
                            width: 20
                        }
                    }

                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        color: Colors.textMuted
                        font.pixelSize: Typography.caption
                        text: `+${tile.windows.length - 3}`
                        visible: tile.windows.length > 3
                    }
                }

                MouseArea {
                    id: mouse

                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    hoverEnabled: true

                    onClicked: tile.choose()
                }
            }
        }
    }
}
