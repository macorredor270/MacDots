pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Window
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// The lock screen, but to go out: the same picture, and what is typed goes on the same line.
FocusScope {
    id: root

    readonly property string fontFamily: Macd.settings.lockFont ?? Typography.family
    readonly property string wallpaper: Macd.wallpaperScreens[Home.screen?.name] ?? Macd.wallpaper
    readonly property int rowHeight: 56

    focus: true

    Keys.onEscapePressed: Home.back()

    Rectangle {
        anchors.fill: parent
        color: Colors.window
    }

    // Just where it is on the desktop, so it does not move when the windows leave.
    Image {
        anchors.fill: parent
        fillMode: ({
                fill: Image.PreserveAspectCrop,
                fit: Image.PreserveAspectFit,
                center: Image.Pad
            })[Macd.wallpaperFit]
        source: Units.address(root.wallpaper)
        sourceSize: Macd.wallpaperFit === "center" ? undefined : Qt.size(width * Screen.devicePixelRatio, height * Screen.devicePixelRatio)
    }

    Rectangle {
        anchors.fill: parent
        color: Colors.scrim
    }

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

    Clock {
        fontFamily: root.fontFamily
        opacity: Home.listing ? 0 : 1

        anchors {
            bottom: field.top
            bottomMargin: Metrics.space6
            left: field.left
        }

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.fast
            }
        }
    }

    // It grows upwards from the line: the best one is the closest to what is typed.
    ListView {
        id: list

        readonly property int room: Math.floor((field.y - Metrics.lockMargin) / root.rowHeight)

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

        boundsBehavior: Flickable.StopAtBounds
        clip: true
        height: Math.min(count, room, 9) * root.rowHeight
        highlightMoveDuration: Motion.fast
        highlightResizeDuration: 0
        keyNavigationWraps: true
        reuseItems: true
        verticalLayoutDirection: ListView.BottomToTop
        visible: Home.listing
        width: Math.min(960, root.width - Metrics.lockMargin * 2 + Metrics.space4)

        delegate: ResultRow {
            fontFamily: root.fontFamily
            height: root.rowHeight
            width: list.width
        }
        highlight: Item {
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                color: Colors.accent
                height: 32
                width: 2
            }
        }
        model: ScriptModel {
            objectProp: "key"
            values: Home.listing ? Home.results : []
        }

        anchors {
            bottom: field.top
            bottomMargin: Metrics.space3
            left: field.left
            leftMargin: -Metrics.space4
        }
    }

    Label {
        anchors.bottom: field.top
        anchors.bottomMargin: Metrics.space6
        anchors.left: field.left
        font.pixelSize: Typography.lockDate
        text: I18n.tr(Home.mode === "clipboard" && !Home.query ? "home.clipboard.empty" : "home.nothing")
        visible: Home.listing && list.count === 0
    }

    Line {
        id: field

        focus: true
        fontFamily: root.fontFamily
        width: Math.min(560, root.width - Metrics.lockMargin * 2)

        onAccepted: {
            if (list.currentItem)
                Home.run(list.currentItem.modelData);
        }
        onMoved: steps => {
            if (!Home.listing) {
                Home.mode = "apps";
                return;
            }
            list.chosen = true;
            for (let step = 0; step < Math.abs(steps); step++)
                steps > 0 ? list.incrementCurrentIndex() : list.decrementCurrentIndex();
        }

        anchors {
            bottom: parent.bottom
            left: parent.left
            margins: Metrics.lockMargin
        }
    }

    Places {
        opacity: Home.listing ? 0 : 1
        visible: opacity > 0

        anchors {
            bottom: parent.bottom
            margins: Metrics.lockMargin
            right: parent.right
        }

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.fast
            }
        }
    }
}
