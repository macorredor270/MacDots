import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Page {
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

                onClicked: Quickshell.execDetached(["mac", "shell", "preview"])
            }
        }

        SettingRow {
            about: I18n.tr("lock.face.about")
            title: I18n.tr("lock.face")

            Avatar {
                name: Quickshell.env("USER") ?? ""
                size: 40
                source: Macd.face
            }

            TextButton {
                text: I18n.tr(Macd.face ? "lock.face.change" : "lock.face.choose")

                onClicked: Windows.choosePhoto()
            }
        }

        SettingRow {
            about: I18n.tr("lock.background.about")
            title: I18n.tr("lock.background")

            Image {
                Layout.preferredHeight: 54
                Layout.preferredWidth: 96
                asynchronous: true
                cache: false
                fillMode: Image.PreserveAspectCrop
                source: Units.address(Macd.settings.lockWallpaper || Macd.lockPicture)
                sourceSize.width: 192
            }

            ColumnLayout {
                // Otherwise the description squeezes the buttons.
                Layout.fillWidth: false
                spacing: Metrics.space1

                TextButton {
                    Layout.fillWidth: true
                    text: I18n.tr("lock.background.choose")

                    onClicked: Files.choose(I18n.tr("lock.background.title"), Files.images, path => Macd.set("lockWallpaper", path))
                }

                TextButton {
                    Layout.fillWidth: true
                    text: I18n.tr("lock.background.desktop")
                    visible: !!Macd.settings.lockWallpaper

                    onClicked: Macd.set("lockWallpaper", "")
                }
            }
        }

        ChoiceRow {
            choices: ["titulo", "todo", "numero", "nada"].map(value => ({
                        value,
                        text: `lock.notifs.${value}`
                    }))
            key: "lockNotifs"
        }
    }

    Group {
        title: I18n.tr("lock.clock")

        SettingRow {
            title: I18n.tr("lock.font")

            Select {
                label: I18n.tr("lock.font")
                options: Qt.fontFamilies().filter(name => !/emoji|symbol|^\./i.test(name)).map(name => ({
                            value: name,
                            text: name,
                            font: name
                        }))
                other: Macd.settings.lockFont ?? ""
                value: Macd.settings.lockFont

                onPicked: name => Macd.set("lockFont", name)
            }
        }

        SliderRow {
            from: 72
            key: "lockClockSize"
            step: 4
            to: 280
        }

        ChoiceRow {
            choices: [200, 300, 500, 600, 700].map(value => ({
                        value,
                        text: `lock.weight.${value}`
                    }))
            key: "lockClockWeight"
        }
    }

    Group {
        SettingRow {
            about: Admin.last === "login" && !Admin.failed ? I18n.tr("lock.login.done") : Admin.result("login") || I18n.tr("lock.login.about")
            title: I18n.tr("lock.login")

            TextButton {
                enabled: !Admin.working
                text: I18n.tr("common.apply")

                onClicked: Admin.run("login", "style_login", {})
            }
        }
    }
}
