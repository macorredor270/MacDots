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

        function onOpenedChanged(): void {
            list.chosen = false;
            list.pointer = null;
            if (Home.opened) {
                line.forceActiveFocus();
                list.restart();
            }
        }

        function onQueryChanged(): void {
            list.chosen = false;
        }

        function onResultsChanged(): void {
            list.restart();
        }

        target: Home
    }

    Card {
        id: card

        anchors.horizontalCenter: parent.horizontalCenter
        height: line.height + (list.count > 0 ? list.height : Metrics.row) + Metrics.space2 * 2
        radius: Metrics.radiusWindow
        width: Math.min(600, root.width - Metrics.space6 * 2)
        // Centred vertically for the full 8-row height so the search line stays still while typing.
        y: Math.max(Metrics.barHeight + Metrics.space4, Math.round((root.height - (line.height + 8 * Metrics.row + Metrics.space2 * 2)) / 2))

        // The empty parts of the panel are not outside.
        MouseArea {
            anchors.fill: parent
        }

        Line {
            id: line

            focus: true
            width: parent.width

            onAccepted: {
                const results = Home.results;
                if (!results || results.length === 0)
                    return;
                const index = list.currentIndex >= 0 && list.currentIndex < results.length ? list.currentIndex : 0;
                Home.run(results[index]);
            }
            onMoved: steps => {
                if (list.count <= 0)
                    return;
                list.chosen = true;
                if (Math.abs(steps) === 1) {
                    steps > 0 ? list.incrementCurrentIndex() : list.decrementCurrentIndex();
                } else {
                    const current = list.currentIndex < 0 ? 0 : list.currentIndex;
                    list.currentIndex = Math.max(0, Math.min(list.count - 1, current + steps));
                }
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
                wheelScroll.stop();
                currentIndex = 0;
                positionViewAtBeginning();
            }

            function scrollBy(deltaY: real): void {
                const maxY = Math.max(0, contentHeight - height);
                if (maxY <= 0)
                    return;
                const origin = wheelScroll.running ? wheelScroll.to : contentY;
                const next = Math.max(0, Math.min(maxY, Math.round(origin + deltaY)));
                wheelScroll.to = next;
                wheelScroll.restart();
            }

            anchors.horizontalCenter: parent.horizontalCenter
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            height: Math.min(count, 8) * Metrics.row
            highlightMoveDuration: Motion.normal
            highlightResizeDuration: 0
            keyNavigationWraps: true
            reuseItems: true
            width: parent.width - Metrics.space2 * 2
            y: line.height + Metrics.space2

            highlight: Rectangle {
                color: Colors.control
                radius: Metrics.radiusControl
            }

            Behavior on height {
                enabled: Home.opened && Home.shown

                Glide {
                    duration: Motion.normal
                }
            }

            NumberAnimation {
                id: wheelScroll

                duration: Math.max(60, Math.min(110, Motion.fast))
                easing.type: Motion.windowEasing
                property: "contentY"
                target: list
            }

            WheelHandler {
                acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
                orientation: Qt.Vertical

                onWheel: event => {
                    const pixel = event.pixelDelta.y;
                    if (pixel !== 0) {
                        list.scrollBy(-pixel * 1.4);
                    } else if (event.angleDelta.y !== 0) {
                        // Crisp 3-row scroll per wheel notch so long app lists glide effortlessly.
                        list.scrollBy(-(event.angleDelta.y / 120) * Metrics.row * 3);
                    }
                }
            }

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
