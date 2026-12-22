pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes
import qs.theme

// The last readings, from 0 to 100, as a filled line. The newest one touches the right edge.
Rectangle {
    id: root

    required property var values
    property bool grid: false
    readonly property int span: 60

    border.color: Colors.border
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

    Shape {
        id: shape

        readonly property var points: root.values.map((value, index) => Qt.point(1 + (width - (root.values.length - 1 - index) * width / (root.span - 1)), height * (1 - Math.max(0, Math.min(100, value)) / 100)))

        anchors.fill: parent
        anchors.margins: 1
        preferredRendererType: Shape.CurveRenderer
        visible: points.length > 1

        ShapePath {
            fillColor: Qt.alpha(Colors.action, 0.14)
            strokeColor: "transparent"

            PathPolyline {
                path: shape.points.length < 2 ? [] : [Qt.point(shape.points[0].x, shape.height), ...shape.points, Qt.point(shape.width, shape.height)]
            }
        }

        ShapePath {
            fillColor: "transparent"
            joinStyle: ShapePath.RoundJoin
            strokeColor: Colors.action
            strokeWidth: 1.5

            PathPolyline {
                path: shape.points
            }
        }
    }
}
