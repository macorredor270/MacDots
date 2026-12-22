import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Page {
    id: root

    readonly property string background: Macd.settings.lockWallpaper || Macd.lockPicture

    about: I18n.tr("settings.lock.about")
    resets: ["lockWallpaper", "lockFont", "lockClockSize", "lockClockWeight", "lockNotifs"]
    title: I18n.tr("settings.lock")

    Component.onCompleted: {
        Macd.send("get_lock_picture", {});
        Admin.refresh();
    }

    Group {
        SettingRow {
            title: I18n.tr("lock.preview")

            TextButton {
                text: I18n.tr("lock.preview.open")

                onClicked: {
                    Windows.close();
                    Quickshell.execDetached(["mac", "shell", "preview"]);
                }
            }
        }
    }

    Group {
        title: I18n.tr("lock.face")

        RowLayout {
            Layout.fillWidth: true
            spacing: Metrics.space3

            Avatar {
                name: Quickshell.env("USER") ?? ""
                size: 56
                source: Macd.face
            }

            SettingRow {
                about: I18n.tr("lock.face.about")
                title: Quickshell.env("USER") ?? ""

                TextButton {
                    text: I18n.tr(Macd.face ? "lock.face.change" : "lock.face.choose")

                    onClicked: Windows.choosePhoto()
                }
            }
        }
    }

    Group {
        title: I18n.tr("lock.background")

        RowLayout {
            Layout.fillWidth: true
            spacing: Metrics.space4

            Rectangle {
                Layout.preferredHeight: 90
                Layout.preferredWidth: 160
                border.color: Colors.border
                color: Colors.field

                Image {
                    anchors.fill: parent
                    anchors.margins: 1
                    asynchronous: true
                    fillMode: Image.PreserveAspectCrop
                    source: Units.address(root.background)
                    sourceSize.width: 320
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: Metrics.space2

                Label {
                    Layout.fillWidth: true
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    font.weight: Font.Normal
                    text: I18n.tr("lock.background.about")
                    wrapMode: Text.Wrap
                }

                RowLayout {
                    spacing: Metrics.space2

                    TextButton {
                        text: I18n.tr("lock.background.choose")

                        onClicked: Files.choose(I18n.tr("lock.background.title"), Files.images, path => Macd.set("lockWallpaper", path))
                    }

                    TextButton {
                        text: I18n.tr("lock.background.desktop")
                        visible: !!Macd.settings.lockWallpaper

                        onClicked: Macd.set("lockWallpaper", "")
                    }
                }
            }
        }
    }

    Group {
        title: I18n.tr("lock.clock")

        FontRow {}

        SliderRow {
            explained: false
            from: 72
            key: "lockClockSize"
            step: 4
            to: 240
        }

        ChoiceRow {
            choices: [200, 300, 500, 700].map(value => ({
                        value,
                        text: `lock.weight.${value}`
                    }))
            key: "lockClockWeight"
        }
    }

    Group {
        title: I18n.tr("notifications.title")

        ChoiceRow {
            choices: ["titulo", "todo", "numero", "nada"].map(value => ({
                        value,
                        text: `lock.notifs.${value}`
                    }))
            key: "lockNotifs"
        }
    }

    Group {
        title: I18n.tr("lock.login")

        SettingRow {
            about: Admin.last === "login" && !Admin.failed ? I18n.tr("lock.login.done") : Admin.result("login") || I18n.tr("lock.login.about")
            title: I18n.tr("lock.login")

            TextButton {
                enabled: !Admin.working
                text: I18n.tr("lock.login.apply")

                onClicked: Admin.run("login", "style_login", {})
            }
        }
    }
}
