pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Notifications
import qs.services
import qs.theme

Card {
    id: root

    required property Notification note
    readonly property bool critical: note?.urgency === NotificationUrgency.Critical
    readonly property var actions: (note?.actions ?? []).filter(action => action.identifier !== "default" && action.text)
    readonly property string image: note?.image || note?.appIcon || ""
    readonly property string photo: {
        // `notify-send -i` takes files too and they arrive as icons, but only a file says that it is missing.
        const path = image.match(/^(?:image:\/\/icon\/)?(\/.*)$/)?.[1];
        if (path)
            return `file://${path.split("/").map(encodeURIComponent).join("/")}`;
        return /^(file:|image:\/\/(?!icon\/))/.test(image) ? image : "";
    }
    readonly property string icon: {
        for (const value of [image, note?.appIcon ?? ""]) {
            const name = value.match(/^(?:image:\/\/icon\/)?([^\/:?]+)$/)?.[1];
            const found = name ? Quickshell.iconPath(name, true) : "";
            if (found)
                return found;
        }
        return note ? Apps.icon(note.desktopEntry || note.appName) : "";
    }

    color: Colors.raised
    implicitHeight: layout.implicitHeight + Metrics.space3 * 2
    radius: Metrics.radius

    MouseArea {
        anchors.fill: parent

        onClicked: Notifications.activate(root.note)
    }

    ColumnLayout {
        id: layout

        spacing: Metrics.space2

        anchors {
            left: parent.left
            margins: Metrics.space3
            right: parent.right
            top: parent.top
        }

        RowLayout {
            spacing: Metrics.space2

            Image {
                Layout.preferredHeight: 20
                Layout.preferredWidth: 20
                source: root.icon
                sourceSize: Qt.size(40, 40)
                visible: status === Image.Ready
            }

            Label {
                Layout.maximumWidth: 180
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.note?.appName || I18n.tr("notifications.system")
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.features: Typography.tabular
                font.pixelSize: Typography.small
                font.weight: Font.Normal
                text: root.note ? Notifications.arrival(root.note) : ""
            }

            IconButton {
                icon: "close"
                iconSize: 12
                implicitHeight: 20
                label: I18n.tr("common.close")

                onClicked: root.note.dismiss()
            }
        }

        RowLayout {
            spacing: Metrics.space3

            ColumnLayout {
                Layout.alignment: Qt.AlignTop
                spacing: Metrics.space1

                RowLayout {
                    spacing: Metrics.space2

                    Icon {
                        Layout.alignment: Qt.AlignTop
                        name: "alert"
                        size: 16
                        visible: root.critical
                    }

                    Label {
                        Layout.fillWidth: true
                        font.weight: Font.DemiBold
                        maximumLineCount: 2
                        text: root.note?.summary ?? ""
                        wrapMode: Text.Wrap
                    }
                }

                Label {
                    Layout.fillWidth: true
                    color: Colors.textMuted
                    font.weight: Font.Normal
                    maximumLineCount: 4
                    text: root.note ? Notifications.body(root.note) : ""
                    visible: text !== ""
                    wrapMode: Text.Wrap
                }
            }

            Image {
                Layout.alignment: Qt.AlignTop
                Layout.preferredHeight: 40
                Layout.preferredWidth: 40
                asynchronous: true
                clip: true
                fillMode: Image.PreserveAspectCrop
                source: root.photo
                sourceSize.height: 80
                visible: status === Image.Ready

                // The software renderer has no masks: a frame of the card's colour rounds the corners.
                Rectangle {
                    anchors.fill: parent
                    anchors.margins: -border.width
                    border.color: root.color
                    border.width: 3
                    color: "transparent"
                    radius: Metrics.radiusSmall + border.width
                }
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: Metrics.space2
            visible: root.actions.length > 0

            Repeater {
                model: root.actions

                TextButton {
                    required property NotificationAction modelData

                    text: modelData?.text ?? ""

                    onClicked: modelData.invoke()
                }
            }
        }
    }
}
