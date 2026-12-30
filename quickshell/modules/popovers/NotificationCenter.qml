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

    RowLayout {
        Label {
            Layout.fillWidth: true
            text: I18n.tr("settings.dnd")
        }

        Switch {
            checked: Macd.settings.dnd ?? false
            label: I18n.tr("settings.dnd")

            onToggled: on => Macd.set("dnd", on)
        }
    }

    RowLayout {
        id: update

        spacing: Metrics.space3
        visible: Updates.pending > 0 || Updates.running

        ColumnLayout {
            spacing: 2

            Label {
                Layout.fillWidth: true
                text: Updates.latest || Updates.running ? Updates.headline : I18n.tr("updates.pending")
                wrapMode: Text.Wrap
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: I18n.tr("updates.packages", Updates.packages)
                visible: Updates.packages > 0
            }
        }

        TextButton {
            text: I18n.tr("updates.open")

            onClicked: Windows.show("updater")
        }
    }

    Label {
        color: Colors.textMuted
        text: I18n.tr("notifications.empty")
        visible: Notifications.all.length === 0 && !update.visible
    }

    ListView {
        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(contentHeight, Popovers.screen ? Popovers.screen.height * 0.6 : 400)
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        visible: count > 0

        delegate: NotificationCard {
            required property Notification modelData

            note: modelData
            padding: 0
            width: ListView.view?.width ?? 0

            Separator {
                width: parent.width
            }
        }
        model: ScriptModel {
            values: Notifications.all
        }
    }
}
