pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes
import qs.theme

// The last readings, from 0 to 100, as a filled line. The newest one touches the right edge.
Rectangle {
    id: root

    required property var values
    // A second series over the same scale, as a plain line.
    property var other: []
    property bool grid: false
    // How many readings fill the width.
    property int span: 60

    function points(series: var): var {
        return series.map((value, index) => Qt.point(1 + (shape.width - (series.length - 1 - index) * shape.width / (span - 1)), shape.height * (1 - Math.max(0, Math.min(100, value)) / 100)));
    }

    border.color: Colors.border
    clip: true
    color: "transparent"
    radius: Metrics.radiusSmall

    Repeater {
        model: root.grid ? 3 : 0

        Rectangle {
            required property int index

            color: Colors.border
            height: 1
            width: root.width
            y: Math.round(root.height * (index + 1) / 4)
        }
    }

    Repeater {
        model: root.grid && root.width > 400 ? 5 : 0

        Rectangle {
            required property int index

            color: Colors.border
            height: root.height
            width: 1
            x: Math.round(root.width * (index + 1) / 6)
        }
    }

    Shape {
        id: shape

        readonly property var line: root.points(root.values)

        anchors.fill: parent
        anchors.margins: 1
        preferredRendererType: Shape.CurveRenderer
        visible: line.length > 1

        ShapePath {
            fillColor: Qt.alpha(Colors.action, 0.14)
            strokeColor: "transparent"

            PathPolyline {
                path: shape.line.length < 2 ? [] : [Qt.point(shape.line[0].x, shape.height), ...shape.line, Qt.point(shape.width, shape.height)]
            }
        }

        ShapePath {
            fillColor: "transparent"
            joinStyle: ShapePath.RoundJoin
            strokeColor: Colors.action
            strokeWidth: 1.5

            PathPolyline {
                path: shape.line
            }
        }

        ShapePath {
            fillColor: "transparent"
            joinStyle: ShapePath.RoundJoin
            strokeColor: Colors.textMuted
            strokeWidth: 1.5

            PathPolyline {
                path: root.points(root.other)
            }
        }
    }
}
