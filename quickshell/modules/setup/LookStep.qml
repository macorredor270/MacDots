pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.widgets
import qs.services
import qs.theme
import qs.utils

Page {
    title: I18n.tr("setup.look")

    RowLayout {
        Layout.fillWidth: true
        spacing: Metrics.space2
        uniformCellSizes: true

        Repeater {
            model: 5

            Rectangle {
                id: sample

                required property int index
                readonly property string path: `${Macd.project}/samples/sample-0${index + 1}.jpg`

                Accessible.name: `${I18n.tr("wallpapers.title")} ${index + 1}`
                Accessible.role: Accessible.Button
                Accessible.onPressAction: choose()

                function choose(): void {
                    Macd.send("set_wallpaper", {
                        path
                    });
                }

                Layout.fillWidth: true
                activeFocusOnTab: true
                border.color: Macd.wallpaper === path ? Colors.text : activeFocus ? Colors.accent : Colors.line
                border.width: Macd.wallpaper === path ? 2 : 1
                color: Colors.control
                implicitHeight: width * 10 / 16
                radius: Metrics.radiusControl

                Keys.onReturnPressed: choose()
                Keys.onSpacePressed: choose()

                Image {
                    anchors.fill: parent
                    anchors.margins: 3
                    asynchronous: true
                    fillMode: Image.PreserveAspectCrop
                    source: Units.address(sample.path)
                    sourceSize.width: 320
                }

                MouseArea {
                    anchors.fill: parent

                    onClicked: sample.choose()
                }
            }
        }
    }

    Group {
        SettingRow {
            about: I18n.tr("setup.photo.about")
            title: I18n.tr("setup.photo")

            Avatar {
                name: Quickshell.env("USER") ?? ""
                size: 32
                source: Macd.face
            }

            TextButton {
                text: I18n.tr(Macd.face ? "lock.face.change" : "lock.face.choose")

                onClicked: Windows.choosePhoto()
            }
        }

        ToggleRow {
            key: "clock24h"
        }
    }
}
