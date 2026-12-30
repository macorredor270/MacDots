pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.theme
import qs.widgets

// Names of the columns; a click sorts by one, another turns it round.
Rectangle {
    id: root

    // `{ key, text, width, number }`; the one without a width takes what is left, and the one without a key does not sort.
    required property var columns
    property string sortKey
    property bool descending

    signal sorted(key: string, descending: bool)

    color: Colors.sidebar
    height: Metrics.control

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: Metrics.space3
        anchors.rightMargin: Metrics.space4
        spacing: Metrics.space3

        Repeater {
            model: root.columns

            Item {
                id: head

                required property var modelData
                readonly property bool current: modelData.key !== undefined && modelData.key === root.sortKey

                function sort(): void {
                    if (modelData.key === undefined)
                        return;
                    root.sorted(modelData.key, current ? !root.descending : modelData.number ?? false);
                }

                Accessible.name: modelData.text
                Accessible.role: Accessible.ColumnHeader
                Accessible.onPressAction: sort()
                Layout.fillHeight: true
                Layout.fillWidth: !modelData.width
                Layout.preferredWidth: modelData.width ?? 0
                activeFocusOnTab: modelData.key !== undefined

                Keys.onReturnPressed: sort()
                Keys.onSpacePressed: sort()

                Rectangle {
                    anchors.fill: parent
                    anchors.margins: 2
                    anchors.leftMargin: -Metrics.space1
                    anchors.rightMargin: -Metrics.space1
                    border.color: Colors.accent
                    border.width: 2
                    color: "transparent"
                    radius: Metrics.radiusControl
                    visible: head.activeFocus
                }

                Row {
                    anchors.right: head.modelData.number ? parent.right : undefined
                    anchors.verticalCenter: parent.verticalCenter
                    layoutDirection: head.modelData.number ? Qt.RightToLeft : Qt.LeftToRight
                    spacing: 2

                    Label {
                        color: head.current || mouse.containsMouse ? Colors.text : Colors.textMuted
                        Behavior on color {
                            ColorAnimation {
                                duration: Motion.fast
                            }
                        }
                        font.pixelSize: Typography.small
                        text: head.modelData.text
                    }

                    Icon {
                        anchors.verticalCenter: parent?.verticalCenter
                        name: "chevron-down"
                        rotation: root.descending ? 0 : 180
                        size: 12
                        visible: head.current
                    }
                }

                MouseArea {
                    id: mouse

                    anchors.fill: parent
                    enabled: head.modelData.key !== undefined
                    hoverEnabled: true

                    onClicked: head.sort()
                }
            }
        }
    }

    Separator {
        anchors.bottom: parent.bottom
        width: parent.width
    }
}
