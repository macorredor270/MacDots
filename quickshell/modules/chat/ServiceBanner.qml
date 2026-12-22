pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// What the user has to know about the service: it is down, there is a warning or a newer version is needed.
Rectangle {
    id: root

    readonly property var announcement: Chat.info.announcement
    readonly property bool down: Chat.broken || announcement?.level === "down"
    readonly property string title: {
        if (down)
            return I18n.tr("chat.down");
        return I18n.tr(announcement ? "chat.announcement" : "chat.outdated");
    }
    readonly property string body: announcement?.text ?? I18n.tr(down ? "chat.down.about" : "chat.outdated.about")
    readonly property var support: [["Instagram", "https://www.instagram.com/macorredor.dev"], ["TikTok", "https://www.tiktok.com/@macorredor.dev"], [I18n.tr("chat.issue"), "https://github.com/macorredor270/MacDots/issues"]]

    border.color: down ? Colors.critical : announcement?.level === "info" ? Colors.border : Colors.warning
    color: Colors.subtle
    implicitHeight: content.implicitHeight + Metrics.space3 * 2
    radius: Metrics.radius
    visible: Chat.enabled && (down || announcement !== null || Chat.info.outdated)

    ColumnLayout {
        id: content

        anchors.fill: parent
        anchors.margins: Metrics.space3
        spacing: Metrics.space1

        Label {
            Layout.fillWidth: true
            font.weight: Font.DemiBold
            text: root.title
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            font.weight: Font.Normal
            text: root.body
            wrapMode: Text.Wrap
        }

        RowLayout {
            Layout.topMargin: Metrics.space1
            spacing: Metrics.space2
            visible: root.down

            Label {
                color: Colors.textFaint
                font.pixelSize: Typography.small
                text: I18n.tr("chat.support")
            }

            Repeater {
                model: root.support

                TextButton {
                    required property var modelData

                    text: modelData[0]

                    onClicked: Qt.openUrlExternally(modelData[1])
                }
            }
        }

        TextButton {
            Layout.topMargin: Metrics.space1
            text: I18n.tr("updates.title")
            visible: Chat.info.outdated && !root.down

            onClicked: Windows.show("updater")
        }
    }
}
