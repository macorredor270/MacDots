pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.modules.settings
import qs.services
import qs.theme
import qs.utils

Page {
    id: root

    readonly property string folder: Quickshell.shellDir.replace(/[^/]*$/, "samples")

    about: I18n.tr("setup.look.about")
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
                readonly property string path: `${root.folder}/sample-0${index + 1}.jpg`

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
                border.color: Macd.wallpaper === path ? Colors.text : activeFocus ? Colors.borderStrong : Colors.border
                border.width: Macd.wallpaper === path ? 2 : 1
                color: Colors.subtle
                implicitHeight: width * 10 / 16
                radius: Metrics.radiusSmall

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
                    cursorShape: Qt.PointingHandCursor

                    onClicked: sample.choose()
                }
            }
        }
    }

    Group {
        ToggleRow {
            about: I18n.tr("setup.look.animations")
            key: "animations"
        }

        ToggleRow {
            about: I18n.tr("setup.look.blur")
            key: "blur"
        }

        ToggleRow {
            key: "clock24h"
        }
    }
}
