pragma ComponentBehavior: Bound
import QtQuick
import qs.services
import qs.theme
import qs.widgets

// One button; what cannot be undone is pressed twice.
Column {
    id: root

    required property LockState session
    property bool open

    function close(): void {
        open = false;
        session.asking = "";
        session.failedAction = "";
    }

    function press(action: string): void {
        if (action !== "suspend" && session.asking !== action) {
            session.ask(action);
            return;
        }
        session.asking = action;
        session.confirm();
        open = false;
    }

    spacing: Metrics.space2

    Rectangle {
        anchors.right: parent.right
        border.color: Colors.line
        color: Colors.raised
        enabled: root.open
        height: options.height + 12
        opacity: root.open ? 1 : 0
        radius: Metrics.radiusMenu
        visible: opacity > 0
        width: options.width + 12

        Behavior on opacity {
            NumberAnimation {
                duration: root.open ? Motion.popoverOpen : Motion.popoverClose
            }
        }

        Column {
            id: options

            x: 6
            y: 6

            Repeater {
                model: ["suspend", "reboot", "poweroff"]

                Option {}
            }
        }
    }

    Label {
        anchors.right: parent.right
        color: Colors.criticalText
        text: root.session.failedAction ? I18n.tr(`lock.${root.session.failedAction}.failed`) : ""
        visible: text !== ""
    }

    Row {
        anchors.right: parent.right
        spacing: Metrics.space3

        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: Battery.charging ? "bat-charging" : "bat"
            size: 20
            visible: Battery.present
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            font.pixelSize: Typography.title
            text: `${Battery.percent} %`
            visible: Battery.present
        }

        Rectangle {
            border.color: Colors.line
            color: Qt.alpha(Colors.raised, 0.86)
            height: 44
            radius: Metrics.radiusMenu
            width: 44

            IconButton {
                active: root.open
                anchors.centerIn: parent
                icon: "power"
                iconSize: 18
                implicitHeight: 36
                label: I18n.tr("session.title")

                onClicked: {
                    if (root.open)
                        root.close();
                    else
                        root.open = true;
                }
            }
        }
    }

    component Option: Rectangle {
        id: option

        required property string modelData
        readonly property bool asking: root.session.asking === modelData

        Accessible.name: text.text
        Accessible.role: Accessible.Button
        Accessible.onPressAction: {
            if (enabled)
                root.press(modelData);
        }
        activeFocusOnTab: true
        border.color: activeFocus ? Colors.accent : "transparent"
        border.width: 2
        color: asking ? Colors.danger : mouse.pressed ? Colors.pressed : mouse.containsMouse ? Colors.hover : "transparent"
        height: Metrics.row
        radius: Metrics.radiusControl
        width: 292

        Keys.onReturnPressed: root.press(modelData)
        Keys.onSpacePressed: root.press(modelData)

        Behavior on color {
            ColorAnimation {
                duration: Motion.fast
            }
        }

        Icon {
            id: icon

            anchors.verticalCenter: parent.verticalCenter
            name: ({
                    suspend: "moon",
                    reboot: "refresh",
                    poweroff: "power"
                })[option.modelData]
            size: 18
            x: Metrics.space3
        }

        Label {
            id: text

            anchors.left: icon.right
            anchors.leftMargin: Metrics.space3
            anchors.right: parent.right
            anchors.rightMargin: Metrics.space3
            anchors.verticalCenter: parent.verticalCenter
            font.pixelSize: Typography.title
            text: I18n.tr(option.asking ? `lock.${option.modelData}.again` : option.modelData === "poweroff" ? "session.off" : `session.${option.modelData}`)
        }

        MouseArea {
            id: mouse

            anchors.fill: parent
            hoverEnabled: true

            onClicked: root.press(option.modelData)
        }
    }
}
