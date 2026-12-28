pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Step {
    id: root

    // How much air there is around the windows.
    readonly property var styles: [
        {
            text: "setup.style.tight",
            gapsIn: 0,
            gapsOut: 0,
            rounding: 0
        },
        {
            text: "setup.style.normal",
            gapsIn: 4,
            gapsOut: 8,
            rounding: 10
        },
        {
            text: "setup.style.wide",
            gapsIn: 8,
            gapsOut: 18,
            rounding: 16
        }
    ]

    function paint(path: string): void {
        Macd.send("set_wallpaper", {
            path
        });
    }

    about: I18n.tr("setup.look.about")
    room: Metrics.sceneWide
    title: I18n.tr("setup.look")

    RowLayout {
        Layout.fillWidth: true
        spacing: Metrics.space3
        uniformCellSizes: true

        Repeater {
            // The glass one is the one it comes with.
            model: [6, 1, 3, 4, 5]

            ChoiceCard {
                id: sample

                required property int index
                required property int modelData
                readonly property string path: `${Macd.project}/samples/sample-0${modelData}.jpg`

                Layout.fillWidth: true
                implicitHeight: width * 10 / 16
                label: `${I18n.tr("wallpapers.title")} ${index + 1}`
                // The installer puts a link to it in the folder of the pictures.
                selected: Macd.wallpaper.endsWith(`/samples/sample-0${modelData}.jpg`)

                onPicked: root.paint(path)

                Image {
                    anchors.fill: parent
                    anchors.margins: 4
                    asynchronous: true
                    fillMode: Image.PreserveAspectCrop
                    source: Units.address(sample.path)
                    sourceSize.width: 320
                }
            }
        }
    }

    TextButton {
        Layout.alignment: Qt.AlignHCenter
        text: I18n.tr("setup.look.own")

        onClicked: Files.choose(I18n.tr("wallpapers.title"), Files.images, path => root.paint(path))
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Metrics.space3
        uniformCellSizes: true

        Repeater {
            model: root.styles

            ChoiceCard {
                id: kind

                required property var modelData
                readonly property var pieces: [[0, 0, 1, 2], [1, 0, 1, 1], [1, 1, 1, 1]]

                Layout.fillWidth: true
                implicitHeight: 152
                label: I18n.tr(modelData.text)
                selected: ["gapsIn", "gapsOut", "rounding"].every(key => Macd.settings[key] === modelData[key])

                onPicked: Macd.send("set_settings", {
                    settings: {
                        gapsIn: modelData.gapsIn,
                        gapsOut: modelData.gapsOut,
                        rounding: modelData.rounding
                    }
                })

                // A screen in small, at half the size of the real spaces.
                Rectangle {
                    id: screen

                    anchors.bottom: caption.top
                    anchors.left: parent.left
                    anchors.margins: Metrics.space3
                    anchors.right: parent.right
                    anchors.top: parent.top
                    clip: true
                    color: Colors.window

                    Repeater {
                        model: kind.pieces

                        Rectangle {
                            required property var modelData
                            readonly property real rim: kind.modelData.gapsOut / 2
                            readonly property real gap: Math.max(1, kind.modelData.gapsIn)
                            readonly property real half: (screen.width - rim * 2 - gap) / 2
                            readonly property real tall: (screen.height - rim * 2 - gap) / 2

                            color: Colors.code
                            height: modelData[3] * tall + (modelData[3] - 1) * gap
                            radius: kind.modelData.rounding / 2
                            width: half
                            x: rim + modelData[0] * (half + gap)
                            y: rim + modelData[1] * (tall + gap)
                        }
                    }
                }

                Label {
                    id: caption

                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: Metrics.space3
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: kind.label
                }
            }
        }
    }
}
