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
    readonly property string picture: {
        // An icon by its name, which may be missing from the theme.
        if (!note)
            return "";
        const named = note?.image.match(/^image:\/\/icon\/([^/?]+)$/);
        if (named)
            return Quickshell.iconPath(named[1], true);
        if (note?.image)
            return note?.image;
        if (/^(\/|file:)/.test(note?.appIcon))
            return note?.appIcon.replace(/^\//, "file:///");
        return note?.appIcon ? Quickshell.iconPath(note?.appIcon, true) : "";
    }

    border.color: critical ? Colors.critical : Colors.border
    implicitHeight: layout.implicitHeight + Metrics.space3 * 2

    RowLayout {
        id: layout

        spacing: Metrics.space3

        anchors {
            left: parent.left
            margins: Metrics.space3
            right: parent.right
            top: parent.top
        }

        Image {
            Layout.alignment: Qt.AlignTop
            Layout.preferredHeight: 48
            Layout.preferredWidth: 48
            asynchronous: true
            clip: true
            fillMode: Image.PreserveAspectCrop
            source: root.picture
            sourceSize.height: 96
            visible: root.picture !== ""
        }

        ColumnLayout {
            spacing: Metrics.space1

            RowLayout {
                spacing: Metrics.space2

                Label {
                    Layout.maximumWidth: 180
                    color: Colors.textFaint
                    font.pixelSize: Typography.caption
                    text: root.note?.appName || I18n.tr("notifications.system")
                }

                Label {
                    Layout.fillWidth: true
                    color: Colors.textFaint
                    font.pixelSize: Typography.caption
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

            Label {
                Layout.fillWidth: true
                font.weight: Font.DemiBold
                maximumLineCount: 2
                text: root.note?.summary ?? ""
                wrapMode: Text.Wrap
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                font.weight: Font.Normal
                maximumLineCount: 4
                text: root.note ? Notifications.body(root.note) : ""
                visible: text !== ""
                wrapMode: Text.Wrap
            }

            Flow {
                Layout.fillWidth: true
                Layout.topMargin: Metrics.space1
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
}
