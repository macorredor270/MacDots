pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// No field: the bar of the terminal, and a dot for each letter.
Column {
    id: root

    required property LockState session
    required property bool typing
    required property bool main

    function focusInput(): void {
        input.forceActiveFocus();
    }

    Connections {
        function onWrongChanged(): void {
            if (root.main && root.session.wrong && Motion.fast > 0)
                shake.restart();
        }

        target: root.session
    }

    Icon {
        anchors.horizontalCenter: parent.horizontalCenter
        name: "mac"
        size: 64
    }

    Item {
        height: 72
        width: parent.width

        // Only for the keyboard. Its cursor stays at the end, where the bar is.
        TextInput {
            id: input

            Accessible.name: I18n.tr("password.label")
            Accessible.passwordEdit: true
            Accessible.role: Accessible.EditableText
            activeFocusOnTab: true
            anchors.fill: parent
            cursorVisible: false
            echoMode: TextInput.Password
            focus: true
            inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
            opacity: 0
            readOnly: root.session.checking
            selectByMouse: false

            onAccepted: root.session.submit()
            onCursorPositionChanged: {
                if (cursorPosition !== length)
                    cursorPosition = length;
            }
            onTextEdited: root.session.password = text

            // Typing breaks the binding of `text`.
            Binding {
                property: "text"
                target: input
                value: root.session.password
            }
        }

        Row {
            id: line

            property real offset
            readonly property int count: root.session.password.length
            readonly property real cell: Math.min(24, (parent.width - 16) / Math.max(1, count))

            anchors.centerIn: parent
            anchors.horizontalCenterOffset: offset
            height: 32
            opacity: input.selectedText ? 0.5 : 1

            Label {
                anchors.verticalCenter: parent.verticalCenter
                font.pixelSize: 24
                text: root.session.password
                visible: root.main && root.session.revealed && !root.session.checking
                width: Math.min(implicitWidth, root.width - 16)
            }

            Repeater {
                model: ScriptModel {
                    values: !root.main || root.session.revealed ? [] : Array.from({
                        length: line.count
                    }, (_, index) => index)
                }

                Item {
                    // While it is checked, the bar swallows them.
                    readonly property bool shown: ready && !root.session.checking && !root.session.leaving
                    property bool ready

                    height: parent.height
                    opacity: shown ? 1 : 0
                    width: shown ? line.cell : 0

                    Component.onCompleted: ready = true

                    Behavior on opacity {
                        NumberAnimation {
                            duration: Motion.normal
                        }
                    }

                    Behavior on width {
                        NumberAnimation {
                            duration: Motion.normal
                            easing.type: Motion.easing
                        }
                    }

                    Rectangle {
                        anchors.centerIn: parent
                        color: Colors.text
                        height: width
                        radius: width / 2
                        width: Math.min(12, line.cell * 0.7)
                    }
                }
            }

            Item {
                height: parent.height
                width: 16

                Rectangle {
                    id: bar

                    anchors.centerIn: parent
                    color: root.session.wrong ? Colors.critical : Colors.cursor
                    height: parent.height
                    radius: 3
                    width: 6

                    Behavior on color {
                        ColorAnimation {
                            duration: Motion.fast
                        }
                    }

                    // While the password is checked, it breathes.
                    SequentialAnimation {
                        loops: Animation.Infinite
                        running: root.main && Motion.active && root.session.checking

                        onStopped: bar.opacity = 1

                        NumberAnimation {
                            duration: 450
                            easing.type: Easing.InOutSine
                            property: "opacity"
                            target: bar
                            to: 0.35
                        }

                        NumberAnimation {
                            duration: 450
                            easing.type: Easing.InOutSine
                            property: "opacity"
                            target: bar
                            to: 1
                        }
                    }

                    // A few seconds and it stays lit: nothing is drawn while nobody is there.
                    SequentialAnimation {
                        id: blink

                        loops: 12
                        running: root.main && Motion.active && !root.session.checking

                        onStopped: bar.opacity = 1

                        PauseAnimation {
                            duration: 600
                        }

                        NumberAnimation {
                            duration: 250
                            easing.type: Easing.InOutSine
                            property: "opacity"
                            target: bar
                            to: 0
                        }

                        PauseAnimation {
                            duration: 260
                        }

                        NumberAnimation {
                            duration: 250
                            easing.type: Easing.InOutSine
                            property: "opacity"
                            target: bar
                            to: 1
                        }
                    }

                    Connections {
                        function onPasswordChanged(): void {
                            bar.opacity = 1;
                            if (root.main && Motion.active)
                                blink.restart();
                        }

                        target: root.session
                    }
                }
            }
        }
    }

    Row {
        id: notes

        anchors.horizontalCenter: parent.horizontalCenter

        // What it says; when it changes, the new text fades in instead of jumping.
        readonly property string says: [session.wrong, session.locked, session.capsLock, session.checking, typing, input.length > 0].join()
        readonly property LockState session: root.session
        readonly property bool typing: root.typing

        height: Metrics.control
        spacing: Metrics.space4

        onSaysChanged: {
            if (root.main)
                fresh.restart();
        }

        NumberAnimation {
            id: fresh

            duration: Motion.glide
            from: 0
            property: "opacity"
            target: notes
            to: 1
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            font.pixelSize: Typography.title
            text: I18n.tr("lock.hint")
            visible: !root.typing && !root.session.leaving && !root.session.capsLock
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: Colors.criticalText
            font.pixelSize: Typography.title
            text: root.session.locked ? I18n.tr("password.locked", root.session.locked) : I18n.tr("password.wrong")
            visible: root.session.wrong
        }

        Label {
            anchors.verticalCenter: parent.verticalCenter
            color: Colors.warning
            font.pixelSize: Typography.title
            text: I18n.tr("lock.caps")
            visible: root.session.capsLock && !root.session.checking
        }

        TextButton {
            enabled: root.main
            text: I18n.tr(root.session.revealed ? "lock.hide" : "lock.show")
            visible: root.main && input.length > 0 && !root.session.checking

            onClicked: {
                root.session.revealed = !root.session.revealed;
                root.focusInput();
            }
        }
    }

    SequentialAnimation {
        id: shake

        Nudge {
            to: -10
        }

        Nudge {
            to: 8
        }

        Nudge {
            to: -4
        }

        Nudge {
            to: 0
        }
    }

    component Nudge: NumberAnimation {
        duration: 70
        easing.type: Easing.InOutQuad
        property: "offset"
        target: line
    }
}
