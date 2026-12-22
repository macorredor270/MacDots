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

    RowLayout {
        spacing: Metrics.space3

        Repeater {
            model: [
                {
                    window: "settings",
                    icon: "settings",
                    title: "settings.title",
                    keys: "Super + ,"
                },
                {
                    window: "wallpapers",
                    icon: "image",
                    title: "wallpapers.title",
                    keys: "Ctrl + Alt + W"
                },
                {
                    window: "tasks",
                    icon: "pulse",
                    title: "tasks.title",
                    keys: "Ctrl + Shift + Esc"
                }
            ]

            Card {
                id: access

                required property var modelData

                Accessible.name: I18n.tr(modelData.title)
                Accessible.role: Accessible.Button
                Accessible.onPressAction: Windows.show(modelData.window)
                Layout.fillWidth: true
                Layout.preferredHeight: 116
                Layout.preferredWidth: 1
                activeFocusOnTab: true
                border.color: activeFocus || pointer.containsMouse ? Colors.borderStrong : Colors.border
                color: pointer.pressed ? Colors.pressed : pointer.containsMouse ? Colors.hover : Colors.subtle

                Keys.onReturnPressed: Windows.show(modelData.window)
                Keys.onSpacePressed: Windows.show(modelData.window)

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: Metrics.space4
                    spacing: Metrics.space2

                    Icon {
                        name: access.modelData.icon
                        size: 22
                    }

                    Label {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        font.weight: Font.DemiBold
                        text: I18n.tr(access.modelData.title)
                        verticalAlignment: Text.AlignBottom
                    }

                    Keycap {
                        text: access.modelData.keys
                    }
                }

                MouseArea {
                    id: pointer

                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    hoverEnabled: true

                    onClicked: Windows.show(access.modelData.window)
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
