import QtQuick
import QtQuick.Layouts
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
    // On a laptop everything has to fit.
    readonly property real fit: height >= 980 ? 1 : height >= 820 ? 0.78 : 0.6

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
        sourceSize.width: width

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.normal
            }
        }
    }

    Rectangle {
        anchors.fill: parent

        gradient: Gradient {
            GradientStop {
                color: "#7a000000"
                position: 0
            }

            GradientStop {
                color: "#57000000"
                position: 0.45
            }

            GradientStop {
                color: "#70000000"
                position: 1
            }
        }
    }

    MouseArea {
        anchors.fill: parent

        onClicked: password.focusInput()
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Math.round(48 * root.fit)
        spacing: 0

        Label {
            Layout.alignment: Qt.AlignHCenter
            font.family: root.fontFamily
            font.letterSpacing: -4 * root.fit
            font.pixelSize: Math.round((root.settings.lockClockSize ?? 160) * root.fit)
            font.weight: root.settings.lockClockWeight ?? 300
            text: Qt.formatTime(clock.date, root.settings.clock24h ?? true ? "HH:mm" : "h:mm")
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            color: "#d9ffffff"
            font.family: root.fontFamily
            font.pixelSize: Math.round(22 * Math.max(0.8, root.fit))
            text: clock.date.toLocaleDateString(Qt.locale(Macd.language), Locale.LongFormat)
        }

        Item {
            Layout.fillHeight: true
            Layout.fillWidth: true
            Layout.margins: Metrics.space4
            // Kept for the count and the button that clears it.
            Layout.minimumHeight: root.main && root.session.notes.length ? 64 : 0

            Notes {
                anchors.centerIn: parent
                available: parent.height
                session: root.session
                visible: root.main
                width: Math.min(400, parent.width)
            }
        }

        Password {
            id: password

            Layout.alignment: Qt.AlignHCenter
            fontFamily: root.fontFamily
            pictureSize: Math.round(80 * Math.max(0.7, root.fit))
            session: root.session
        }

        RowLayout {
            Layout.preferredHeight: 40
            Layout.topMargin: Math.round(40 * root.fit)
            opacity: root.main ? 1 : 0
            enabled: root.main

            Music {}

            Item {
                Layout.fillWidth: true
            }

            Power {
                session: root.session
            }
        }
    }
}
