import QtQuick
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    readonly property string repository: "github.com/macorredor270/MacDots"

    title: I18n.tr("settings.about")

    Component.onCompleted: Macd.send("ping", {})

    Group {
        SettingRow {
            title: I18n.tr("about.version")

            Label {
                color: Colors.textMuted
                text: Macd.version
            }
        }

        SettingRow {
            title: I18n.tr("about.author")

            Label {
                color: Colors.textMuted
                text: "macorredor270"
            }
        }

        SettingRow {
            about: root.repository
            title: I18n.tr("about.repository")

            TextButton {
                text: I18n.tr("about.open")

                onClicked: {
                    Windows.close();
                    Qt.openUrlExternally(`https://${root.repository}`);
                }
            }
        }
    }
}
