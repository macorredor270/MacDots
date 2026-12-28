pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// A panel over the windows. Not full screen nor on the wallpaper: it would pass for an open lock screen.
FocusScope {
    id: root

    focus: true

    Keys.onEscapePressed: Home.back()

    MouseArea {
        anchors.fill: parent

        onClicked: Home.close()
    }

    // The first one, once the list has the new ones, unless another was chosen: the windows are still being sorted when it opens.
    Connections {
        function onAskingChanged(): void {
            list.chosen = false;
        }

        function onModeChanged(): void {
            list.chosen = false;
        }

        function onQueryChanged(): void {
            list.chosen = false;
        }

        function onResultsChanged(): void {
            Qt.callLater(list.restart);
        }

        target: Home
    }

    Card {
        anchors.horizontalCenter: parent.horizontalCenter
        height: line.height + (list.count > 0 ? list.height : Metrics.row) + Metrics.space2 * 2
        radius: Metrics.radiusWindow
        width: Math.min(600, root.width - Metrics.space6 * 2)
        // What is typed never moves: only the bottom of the list comes and goes.
        y: Math.round(root.height * 0.2)

        // The empty parts of the panel are not outside.
        MouseArea {
            anchors.fill: parent
        }

        Line {
            id: line

            focus: true
            width: parent.width

            onAccepted: {
                if (list.currentItem)
                    Home.run(list.currentItem.modelData);
            }
            onMoved: steps => {
                list.chosen = true;
                for (let step = 0; step < Math.abs(steps); step++)
                    steps > 0 ? list.incrementCurrentIndex() : list.decrementCurrentIndex();
            }
        }

        ListView {
            id: list

            property bool chosen
            property var pointer: null

            function choose(index: int): void {
                chosen = true;
                currentIndex = index;
            }

            // A list that appears or scrolls under a still pointer also says that it moved.
            function point(index: int, place: point): void {
                if (pointer && (pointer.x !== place.x || pointer.y !== place.y))
                    choose(index);
                pointer = place;
            }

            function restart(): void {
                if (chosen)
                    return;
                currentIndex = 0;
                positionViewAtBeginning();
            }

            anchors.horizontalCenter: parent.horizontalCenter
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            height: Math.min(count, 8) * Metrics.row
            highlightMoveDuration: 0
            keyNavigationWraps: true
            reuseItems: true
            width: parent.width - Metrics.space2 * 2
            y: line.height + Metrics.space2

            delegate: ResultRow {
                height: Metrics.row
                width: list.width
            }
            model: ScriptModel {
                objectProp: "key"
                values: Home.results
            }
        }

        Label {
            anchors.verticalCenter: list.top
            anchors.verticalCenterOffset: Metrics.row / 2
            color: Colors.textMuted
            text: I18n.tr(Home.mode === "clipboard" && !Home.query ? "home.clipboard.empty" : "home.nothing")
            visible: list.count === 0
            x: Metrics.space4
        }
    }
}
