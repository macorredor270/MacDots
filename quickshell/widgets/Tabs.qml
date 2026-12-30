pragma ComponentBehavior: Bound
import QtQuick
import qs.theme

// The views of a window, in its header. One stop of the keyboard; the arrows change it.
Item {
    id: root

    // `{ id, text }`
    required property var tabs
    required property string current
    property Item marked

    signal chosen(id: string)

    function step(by: int): void {
        const next = tabs[tabs.findIndex(tab => tab.id === current) + by];
        if (next)
            chosen(next.id);
    }

    Accessible.role: Accessible.PageTabList
    activeFocusOnTab: true
    implicitHeight: row.height
    implicitWidth: row.width

    Keys.onLeftPressed: step(-1)
    Keys.onRightPressed: step(1)

    Highlight {
        across: Metrics.control
        color: Colors.pressed
        extent: root.marked?.width ?? 0
        place: root.marked?.x ?? 0
        visible: root.marked !== null
    }

    Row {
        id: row

        spacing: 2

        Repeater {
            model: root.tabs

            Rectangle {
                id: tab

                required property var modelData
                readonly property bool selected: modelData.id === root.current

                Accessible.name: modelData.text
                Accessible.role: Accessible.PageTab
                Accessible.selected: selected
                Accessible.onPressAction: root.chosen(modelData.id)
                border.color: selected && root.activeFocus ? Colors.accent : "transparent"
                border.width: 2
                color: !selected && mouse.containsMouse ? Colors.hover : "transparent"
                height: Metrics.control
                radius: Metrics.radiusControl
                width: label.implicitWidth + Metrics.space3 * 2

                Component.onCompleted: {
                    if (selected)
                        root.marked = this;
                }
                onSelectedChanged: {
                    if (selected)
                        root.marked = this;
                    else if (root.marked === this)
                        root.marked = null;
                }

                Behavior on color {
                    ColorAnimation {
                        duration: Motion.fast
                    }
                }

                Label {
                    id: label

                    anchors.centerIn: parent
                    color: tab.selected ? Colors.text : Colors.textMuted
                    text: tab.modelData.text
                }

                MouseArea {
                    id: mouse

                    anchors.fill: parent
                    hoverEnabled: true

                    onClicked: root.chosen(tab.modelData.id)
                }
            }
        }
    }
}
