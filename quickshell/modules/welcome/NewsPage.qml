pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.modules.settings
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    readonly property var changes: Macd.system?.changes ?? []

    title: I18n.tr("welcome.news")

    Component.onCompleted: {
        Macd.send("get_system", {});
        if (!Updates.progress)
            Updates.check();
    }

    Group {
        SettingRow {
            about: Updates.packages ? I18n.tr("updates.packages", Updates.packages) : ""
            title: Updates.headline

            TextButton {
                enabled: !Updates.running && !Updates.checking
                text: I18n.tr("updates.check")

                onClicked: Updates.check()
            }

            TextButton {
                primary: Updates.pending > 0
                text: I18n.tr("updates.open")

                onClicked: Windows.show("updater")
            }
        }
    }

    Group {
        title: I18n.tr("welcome.changes")
        visible: root.changes.length > 0

        Repeater {
            model: root.changes

            Label {
                required property string modelData

                Layout.fillWidth: true
                color: Colors.textMuted
                // "1a2b3c4 · fix(bar): text" reads as "Text".
                text: modelData.replace(/^[0-9a-f]+ · (\w+(\([^)]*\))?!?: )?/, "").replace(/^./, first => first.toUpperCase())
                wrapMode: Text.Wrap
            }
        }
    }
}
