pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Notifications
import qs.services
import qs.theme
import qs.widgets

ColumnLayout {
    spacing: Metrics.space3
    width: 320

    RowLayout {
        Label {
            Layout.fillWidth: true
            font.weight: Font.DemiBold
            text: I18n.tr("notifications.title")
        }

        TextButton {
            text: I18n.tr("notifications.clear")
            visible: Notifications.all.length > 0

            onClicked: Notifications.clear()
        }
    }

    Label {
        color: Colors.textMuted
        text: I18n.tr("notifications.empty")
        visible: Notifications.all.length === 0
    }

    ListView {
        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(contentHeight, Popovers.screen ? Popovers.screen.height * 0.6 : 400)
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        spacing: Metrics.space2
        visible: count > 0

        delegate: NotificationCard {
            required property Notification modelData

            color: Colors.subtle
            note: modelData
            radius: Metrics.radius
            width: ListView.view.width
        }
        model: ScriptModel {
            values: Notifications.all
        }
    }
}
