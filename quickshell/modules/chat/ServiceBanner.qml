pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// What the user has to know about the service: it is down, there is a warning or a newer version is needed.
Item {
    id: root

    readonly property var announcement: Chat.info.announcement
    readonly property bool down: Chat.broken || announcement?.level === "down"
    readonly property string body: down ? (announcement?.level === "down" && announcement?.text ? announcement.text : I18n.tr("chat.down.about")) : (announcement?.text ?? I18n.tr("chat.outdated.about"))
    readonly property var support: [["Instagram", "https://www.instagram.com/macorredor.dev"], ["TikTok", "https://www.tiktok.com/@macorredor.dev"], ["GitHub", "https://github.com/macorredor270/MacDots/issues"]]

    implicitHeight: content.implicitHeight + Metrics.space4 * 2
    visible: Chat.enabled && (down || announcement !== null || Chat.info.outdated)

    ColumnLayout {
        id: content

        spacing: Metrics.space1

        anchors {
            left: parent.left
            margins: Metrics.space4
            right: parent.right
            top: parent.top
        }

        Label {
            Layout.fillWidth: true
            color: root.down ? Colors.critical : root.announcement?.level === "info" ? Colors.text : Colors.warning
            font.weight: Font.DemiBold
            text: I18n.tr(root.down ? "chat.down" : root.announcement ? "chat.announcement" : "chat.outdated")
        }

        Label {
            Layout.fillWidth: true
            Layout.maximumWidth: 600
            color: Colors.textMuted
            text: root.body
            wrapMode: Text.Wrap
        }

        RowLayout {
            Layout.topMargin: Metrics.space2
            spacing: Metrics.space2
            visible: root.down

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
            Layout.topMargin: Metrics.space2
            text: I18n.tr("updates.title")
            visible: Chat.info.outdated && !root.down

            onClicked: Windows.show("updater")
        }
    }

    Separator {
        anchors.bottom: parent.bottom
        width: parent.width
    }
}
