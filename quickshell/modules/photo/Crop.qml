import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// What is inside the circle is what is saved.
FocusScope {
    id: root

    required property string path
    property real zoom: 1
    // Centre of the square, from 0 to 1.
    property point centre: Qt.point(0.5, 0.5)
    readonly property bool ready: photo.status === Image.Ready && photo.implicitWidth > 0 && photo.implicitHeight > 0
    readonly property real ratio: ready ? photo.implicitWidth / photo.implicitHeight : 1
    // Of the square, in parts of the width and of the height.
    readonly property size part: Square.part(ratio, zoom)

    signal closed
    signal saved(x: real, y: real, side: real)

    function zoomTo(value: real): void {
        zoom = Math.max(1, Math.min(4, value));
        centre = Square.inside(centre, Square.part(ratio, zoom));
    }

    function move(dx: real, dy: real): void {
        if (view.width <= 0 || view.height <= 0)
            return;
        centre = Square.inside(Qt.point(centre.x + dx / view.width * part.width, centre.y + dy / view.height * part.height), part);
    }

    function save(): void {
        if (ready)
            saved(centre.x - part.width / 2, centre.y - part.height / 2, 1 / zoom);
    }

    focus: true

    Keys.onPressed: event => {
        switch (event.key) {
        case Qt.Key_Escape:
            closed();
            break;
        case Qt.Key_Return:
        case Qt.Key_Enter:
            save();
            break;
        case Qt.Key_Plus:
        case Qt.Key_Equal:
            zoomTo(zoom + 0.25);
            break;
        case Qt.Key_Minus:
            zoomTo(zoom - 0.25);
            break;
        case Qt.Key_Left:
            move(-12, 0);
            break;
        case Qt.Key_Right:
            move(12, 0);
            break;
        case Qt.Key_Up:
            move(0, -12);
            break;
        case Qt.Key_Down:
            move(0, 12);
            break;
        default:
            return;
        }
        event.accepted = true;
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Metrics.space4
        spacing: Metrics.space3

        Label {
            font.pixelSize: Typography.title
            font.weight: Font.DemiBold
            text: I18n.tr("photo.title")
        }

        Rectangle {
            id: view

            Layout.alignment: Qt.AlignHCenter
            clip: true
            color: Colors.control
            implicitHeight: 300
            implicitWidth: 300

            Image {
                id: photo

                asynchronous: true
                autoTransform: true
                height: view.height / root.part.height
                source: Units.address(root.path)
                sourceSize: Qt.size(2048, 2048)
                width: view.width / root.part.width
                x: -(root.centre.x - root.part.width / 2) * width
                y: -(root.centre.y - root.part.height / 2) * height
            }

            // Outside the circle, darker.
            Canvas {
                anchors.fill: parent

                onPaint: {
                    const context = getContext("2d");
                    const middle = width / 2;
                    context.reset();
                    context.fillStyle = "rgba(0, 0, 0, 0.65)";
                    context.fillRect(0, 0, width, height);
                    context.globalCompositeOperation = "destination-out";
                    context.beginPath();
                    context.arc(middle, middle, middle - 2, 0, 2 * Math.PI);
                    context.fill();
                    context.globalCompositeOperation = "source-over";
                    context.strokeStyle = "rgba(255, 255, 255, 0.6)";
                    context.lineWidth = 2;
                    context.stroke();
                }
            }

            Label {
                anchors.centerIn: parent
                text: I18n.tr("photo.unreadable")
                visible: photo.status === Image.Error
            }

            MouseArea {
                property point last

                anchors.fill: parent

                onDoubleClicked: {
                    root.centre = Qt.point(0.5, 0.5);
                    root.zoomTo(1);
                }
                onPositionChanged: mouse => {
                    root.move(last.x - mouse.x, last.y - mouse.y);
                    last = Qt.point(mouse.x, mouse.y);
                }
                onPressed: mouse => last = Qt.point(mouse.x, mouse.y)
                onWheel: wheel => root.zoomTo(root.zoom + wheel.angleDelta.y / 800)
            }
        }

        Slider {
            Layout.fillWidth: true
            from: 1
            label: I18n.tr("photo.zoom")
            step: 0.05
            to: 4
            value: root.zoom

            onMoved: value => root.zoomTo(value)
        }

        Label {
            Layout.fillWidth: true
            color: Colors.textMuted
            font.pixelSize: Typography.small
            horizontalAlignment: Text.AlignHCenter
            text: I18n.tr("photo.help")
            wrapMode: Text.Wrap
        }

        RowLayout {
            Layout.alignment: Qt.AlignRight
            spacing: Metrics.space2

            TextButton {
                text: I18n.tr("common.cancel")

                onClicked: root.closed()
            }

            TextButton {
                enabled: root.ready
                primary: true
                text: I18n.tr("common.save")

                onClicked: root.save()
            }
        }
    }
}
