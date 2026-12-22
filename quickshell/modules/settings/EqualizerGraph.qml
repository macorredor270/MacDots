pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// The curve as it sounds, with a handle for each band at its frequency.
Item {
    id: root

    // Neighbouring bands add up, so the curve goes over the limit of one.
    readonly property real range: 15
    readonly property real plotHeight: height - 38

    function xOf(frequency: real): real {
        return width * Math.log10(frequency / 20) / 3;
    }

    function yOf(gain: real): real {
        return plotHeight * (1 - Math.max(-1, Math.min(1, gain / range))) / 2;
    }

    implicitHeight: 200

    Repeater {
        model: [-12, -6, 0, 6, 12]

        Rectangle {
            required property int modelData

            color: modelData === 0 ? Colors.borderStrong : Colors.border
            height: 1
            width: root.width
            y: Math.round(root.yOf(modelData))
        }
    }

    Shape {
        id: shape

        readonly property var points: Equalizer.curve.map((gain, index) => Qt.point(root.width * index / (Equalizer.curve.length - 1), root.yOf(gain)))

        height: root.plotHeight
        preferredRendererType: Shape.CurveRenderer
        width: root.width

        ShapePath {
            fillColor: Qt.alpha(Colors.action, 0.12)
            strokeColor: "transparent"

            PathPolyline {
                path: shape.points.length === 0 ? [] : [Qt.point(0, root.yOf(0)), ...shape.points, Qt.point(root.width, root.yOf(0))]
            }
        }

        ShapePath {
            fillColor: "transparent"
            strokeColor: Colors.action
            strokeWidth: 2

            PathPolyline {
                path: shape.points
            }
        }
    }

    Repeater {
        model: Equalizer.frequencies

        Item {
            id: band

            required property int index
            required property real modelData
            readonly property real gain: Equalizer.gains[index]
            readonly property bool held: mouse.pressed || mouse.containsMouse || activeFocus

            function move(steps: real): void {
                Equalizer.setGain(index, gain + steps * Equalizer.limits.step);
            }

            Accessible.name: `${Units.frequency(modelData)}Hz: ${Units.decibels(gain)}`
            Accessible.role: Accessible.Slider
            activeFocusOnTab: true
            height: root.height
            width: 34
            x: root.xOf(modelData) - width / 2

            Keys.onDownPressed: move(-1)
            Keys.onUpPressed: move(1)

            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                border.color: band.activeFocus ? Colors.accent : Colors.card
                border.width: 2
                color: Colors.text
                height: band.held ? 16 : 12
                radius: height / 2
                width: height
                y: root.yOf(band.gain) - height / 2

                Behavior on height {
                    NumberAnimation {
                        duration: Motion.fast
                    }
                }
            }

            Label {
                anchors.bottom: frequency.top
                anchors.horizontalCenter: parent.horizontalCenter
                color: band.held ? Colors.text : Colors.textMuted
                font.family: Typography.mono
                font.pixelSize: Typography.caption
                text: Units.decibels(band.gain)
            }

            Label {
                id: frequency

                anchors.bottom: parent.bottom
                anchors.horizontalCenter: parent.horizontalCenter
                color: Colors.textFaint
                font.pixelSize: Typography.caption
                text: Units.frequency(band.modelData)
            }

            MouseArea {
                id: mouse

                property int wheel: 0

                function follow(y: real): void {
                    const gain = root.range * (1 - 2 * y / root.plotHeight);
                    Equalizer.setGain(band.index, Math.round(gain / Equalizer.limits.step) * Equalizer.limits.step);
                }

                anchors.fill: parent
                cursorShape: Qt.SizeVerCursor
                hoverEnabled: true
                preventStealing: true

                onDoubleClicked: Equalizer.setGain(band.index, 0)
                onPositionChanged: event => {
                    if (pressed)
                        follow(event.y);
                }
                onWheel: event => {
                    wheel += event.angleDelta.y;
                    if (Math.abs(wheel) >= 120) {
                        band.move(Math.sign(wheel));
                        wheel = 0;
                    }
                }
            }
        }
    }
}
