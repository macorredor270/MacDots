import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

FocusScope {
    id: root

    required property LockState session
    // Notifications, music and power go on a single screen.
    required property bool main

    readonly property var settings: Macd.settings
    readonly property string fontFamily: settings.lockFont ?? Typography.family

    focus: true

    Keys.onPressed: event => {
        if (event.key === Qt.Key_CapsLock)
            capsDelay.restart();
    }
    Keys.onEscapePressed: {
        if (session.preview)
            Qt.quit();
        session.clear();
        password.focusInput();
    }

    // The compositor changes its state after sending the key.
    Timer {
        id: capsDelay

        interval: 60

        onTriggered: root.session.checkCapsLock()
    }

    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }

    Image {
        id: picture

        anchors.fill: parent
        asynchronous: true
        fillMode: Image.PreserveAspectCrop
        opacity: status === Image.Ready ? 1 : 0
        source: Units.address(Macd.lockPicture)
        sourceSize: Qt.size(width * Screen.devicePixelRatio, height * Screen.devicePixelRatio)

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.normal
            }
        }
    }

    // The least black that leaves the text readable on a white picture.
    Rectangle {
        anchors.fill: parent
        color: Colors.scrim
    }

    MouseArea {
        anchors.fill: parent

        onClicked: password.focusInput()
    }

    Column {
        id: block

        spacing: Metrics.space1

        anchors {
            bottom: parent.bottom
            left: parent.left
            margins: Metrics.lockMargin
        }

        Label {
            id: time

            font.family: root.fontFamily
            // The largest ones do not fit on a laptop.
            font.pixelSize: Math.round(Math.min(root.settings.lockClockSize ?? 112, root.height * 0.22))
            font.weight: root.settings.lockClockWeight ?? Font.DemiBold
            // Every digit leaves its own gap on the left, and at this size it shows.
            leftPadding: -ink.tightBoundingRect.x
            text: Qt.formatTime(clock.date, root.settings.clock24h ?? true ? "HH:mm" : "h:mm")

            TextMetrics {
                id: ink

                font: time.font
                text: time.text
            }
        }

        Label {
            bottomPadding: Metrics.space6
            font.family: root.fontFamily
            font.pixelSize: Typography.lockDate
            text: clock.date.toLocaleDateString(Qt.locale(Macd.language), Locale.LongFormat)
        }

        Password {
            id: password

            session: root.session
        }
    }

    Notes {
        available: root.height - Metrics.lockMargin * 2 - tray.height - Metrics.space6
        session: root.session
        visible: root.main
        width: Math.min(360, root.width - block.width - Metrics.lockMargin * 2 - Metrics.space6)

        anchors {
            margins: Metrics.lockMargin
            right: parent.right
            top: parent.top
        }
    }

    Row {
        id: tray

        spacing: Metrics.space6
        visible: root.main

        anchors {
            bottom: parent.bottom
            margins: Metrics.lockMargin
            right: parent.right
            // The last icon ends at the margin, not its button.
            rightMargin: Metrics.lockMargin - (root.session.asking ? 0 : Metrics.space2)
        }

        Music {
            anchors.verticalCenter: parent.verticalCenter
            room: root.width - password.width - power.width - Metrics.lockMargin * 2 - Metrics.space6 * 2
        }

        Power {
            id: power

            anchors.verticalCenter: parent.verticalCenter
            session: root.session
        }
    }
}
