pragma ComponentBehavior: Bound
import QtQuick
import qs.theme

// The views of a window, in its header. One stop of the keyboard; the arrows change it.
Row {
    id: root

    // `{ id, text }`
    required property var tabs
    required property string current

    signal chosen(id: string)

    function step(by: int): void {
        const next = tabs[tabs.findIndex(tab => tab.id === current) + by];
        if (next)
            chosen(next.id);
    }

    Accessible.role: Accessible.PageTabList
    activeFocusOnTab: true
    spacing: 2

    Keys.onLeftPressed: step(-1)
    Keys.onRightPressed: step(1)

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
            color: selected ? Colors.pressed : mouse.containsMouse ? Colors.hover : "transparent"
            height: Metrics.control
            radius: Metrics.radiusControl
            width: label.implicitWidth + Metrics.space3 * 2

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
