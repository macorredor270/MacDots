pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.modules.settings
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Page {
    id: root

    readonly property var system: Macd.system

    about: [I18n.tr("welcome.about.text"), Macd.version].filter(Boolean).join(" · ")
    logo: "mac"
    title: "MacDots"

    Component.onCompleted: {
        Macd.send("get_system", {});
        if (!Updates.progress)
            Updates.check();
    }

    Group {
        ColumnLayout {
            spacing: 0

            Repeater {
                model: [["settings", "settings", "settings.title", "Super + ,"], ["wallpapers", "image", "wallpapers.title", "Ctrl + Alt + W"], ["tasks", "pulse", "tasks.title", "Ctrl + Shift + Esc"]]

                ListRow {
                    required property var modelData

                    Layout.fillWidth: true
                    icon: modelData[1]
                    meta: modelData[3]
                    text: I18n.tr(modelData[2])

                    onClicked: Windows.show(modelData[0])
                }
            }
        }
    }

    Group {
        SettingRow {
            title: Updates.headline

            TextButton {
                text: I18n.tr("welcome.news")

                onClicked: Windows.welcomePage = "news"
            }
        }
    }

    Group {
        title: I18n.tr("welcome.system")
        visible: root.system !== null

        GridLayout {
            columnSpacing: Metrics.space4
            columns: 2
            rowSpacing: Metrics.space3

            Repeater {
                model: root.system ? [["welcome.system.os", root.system.os], ["Kernel", root.system.kernel], ["welcome.system.compositor", root.system.compositor], ["CPU", root.system.processor], ["GPU", root.system.graphics], ["system.memory", Units.size(root.system.memory)]].filter(row => row[1]) : []

                ColumnLayout {
                    id: detail

                    required property var modelData

                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    spacing: 2

                    Label {
                        color: Colors.textFaint
                        font.pixelSize: Typography.caption
                        text: I18n.tr(detail.modelData[0])
                    }

                    Label {
                        Layout.fillWidth: true
                        text: detail.modelData[1]
                    }
                }
            }
        }
    }

    Group {
        ToggleRow {
            key: "welcomeOnBoot"
        }
    }
}
