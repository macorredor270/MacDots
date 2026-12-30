pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import QtQuick.Shapes
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.theme
import qs.widgets

// The desktop explained on the desktop itself: everything goes soft but the part it talks about.
// The compositor blurs what is behind it and fades it in and out (`macdots-tour` in rules.lua).
LazyLoader {
    active: Windows.current === "tour"

    PanelWindow {
        id: window

        // `at` is the popover of the part of the bar it is about; without it, the step goes in the middle.
        readonly property var all: [
            {
                id: "launcher",
                at: "launcher",
                keys: [["Super + Space", "shortcuts.launcher"]]
            },
            {
                id: "workspaces",
                at: "workspaces",
                keys: [["Super + 1…0", "shortcuts.go"], ["Super + Shift + 1…0", "shortcuts.send"]]
            },
            {
                id: "windows",
                at: "",
                keys: [["Super + Return", "shortcuts.terminal"], ["Super + Q", "common.close"], ["Super + F", "shortcuts.fullscreen"]]
            },
            {
                id: "calendar",
                at: "calendar",
                keys: []
            },
            {
                id: "system",
                at: "system",
                keys: [["Ctrl + Shift + Esc", "tasks.title"]]
            },
            {
                id: "connections",
                at: "connections",
                keys: [["Super + W", "settings.network"], ["Super + A", "settings.sound"]]
            },
            {
                id: "notifications",
                at: "notifications",
                keys: [["Super + N", "common.open"]]
            },
            {
                id: "end",
                at: "",
                keys: [["Super + ,", "settings.title"], ["Super + H", "help.title"], ["Super + M", "chat.title"], ["Super + L", "menu.lock"]]
            }
        ]
        // Without those that are not on this bar.
        property var steps: []
        property int step
        property int shown
        readonly property var now: steps[shown] ?? all[0]
        readonly property bool last: step === steps.length - 1
        property rect target
        readonly property bool pointing: target.width > 0
        property bool settled

        function find(name: string): rect {
            if (!screen)
                return Qt.rect(0, 0, 0, 0);
            const place = popover => {
                const anchor = Popovers.anchors[`${screen.name}/${popover}`];
                return anchor?.visible && anchor.width > 0 ? Qt.rect(anchor.mapToItem(null, 0, 0).x, 0, anchor.width, Metrics.barHeight) : Qt.rect(0, 0, 0, 0);
            };
            // The logo is what is left before the workspaces.
            if (name === "launcher") {
                const workspaces = place("workspaces");
                return workspaces.width > 0 ? Qt.rect(Metrics.space1, 0, Math.max(0, workspaces.x - Metrics.space1 * 2), Metrics.barHeight) : Qt.rect(0, 0, 0, 0);
            }
            return place(name);
        }

        function go(by: int): void {
            const next = step + by;
            if (next < 0)
                return;
            if (next >= steps.length) {
                Windows.close();
                return;
            }
            step = next;
            target = find(steps[step].at);
            change.restart();
        }

        WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.namespace: "macdots-tour"
        color: "transparent"
        exclusionMode: ExclusionMode.Ignore

        Component.onCompleted: {
            const focused = Screens.focused;
            if (focused)
                screen = focused;
            steps = all.filter(step => !step.at || find(step.at).width > 0);
            target = steps.length > 0 ? find(steps[0].at) : Qt.rect(0, 0, 0, 0);
            Qt.callLater(() => settled = true);
        }

        anchors {
            bottom: true
            left: true
            right: true
            top: true
        }

        FocusScope {
            anchors.fill: parent
            focus: true

            Keys.onEscapePressed: Windows.close()
            Keys.onLeftPressed: window.go(-1)
            Keys.onReturnPressed: window.go(1)
            Keys.onRightPressed: window.go(1)
            Keys.onSpacePressed: window.go(1)

            // Nothing behind can be pressed meanwhile.
            MouseArea {
                anchors.fill: parent
                hoverEnabled: true
            }

            // The part it talks about. In the steps of the middle it closes behind the card.
            Item {
                id: light

                readonly property rect wanted: window.pointing ? Qt.rect(Math.max(3, window.target.x - 2), 3, window.target.width + 4, window.target.height - 6) : Qt.rect(window.width / 2, window.height / 2, 0, 0)

                height: wanted.height
                width: wanted.width
                x: wanted.x
                y: wanted.y

                Behavior on height {
                    enabled: window.settled

                    Glide {
                        duration: Motion.scene
                    }
                }

                Behavior on width {
                    enabled: window.settled

                    Glide {
                        duration: Motion.scene
                    }
                }

                Behavior on x {
                    enabled: window.settled

                    Glide {
                        duration: Motion.scene
                    }
                }

                Behavior on y {
                    enabled: window.settled

                    Glide {
                        duration: Motion.scene
                    }
                }
            }

            Shape {
                anchors.fill: parent
                preferredRendererType: Shape.CurveRenderer

                ShapePath {
                    fillColor: Colors.veil
                    fillRule: ShapePath.OddEvenFill
                    strokeWidth: -1

                    PathRectangle {
                        height: window.height
                        width: window.width
                    }

                    PathRectangle {
                        height: light.height
                        radius: Math.min(Metrics.radiusControl + 2, light.height / 2, light.width / 2)
                        width: light.width
                        x: light.x
                        y: light.y
                    }
                }
            }

            Rectangle {
                border.color: Colors.text
                border.width: 1.5
                color: "transparent"
                height: light.height + 4
                opacity: window.pointing ? 0.9 : 0
                radius: Metrics.radiusControl + 4
                width: light.width + 4
                x: light.x - 2
                y: light.y - 2

                Behavior on opacity {
                    Glide {}
                }
            }

            Card {
                id: card

                readonly property real middle: window.target.x + window.target.width / 2

                height: words.height + buttons.height + Metrics.space6 * 3
                opacity: window.settled ? 1 : 0
                radius: Metrics.radiusBubble
                width: 400
                x: window.pointing ? Math.round(Math.max(Metrics.space4, Math.min(window.width - width - Metrics.space4, middle - width / 2))) : Math.round((window.width - width) / 2)
                y: window.pointing ? Metrics.barHeight + Metrics.space4 : Math.round((window.height - height) / 2)

                Behavior on height {
                    enabled: window.settled

                    Glide {}
                }

                Behavior on opacity {
                    Glide {}
                }

                Behavior on x {
                    enabled: window.settled

                    Glide {
                        duration: Motion.scene
                    }
                }

                Behavior on y {
                    enabled: window.settled

                    Glide {
                        duration: Motion.scene
                    }
                }

                Item {
                    anchors.fill: parent

                    // Its content stays inside while it changes size.
                    Item {
                        anchors.bottom: buttons.top
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        clip: true

                        ColumnLayout {
                            id: words

                            property real away

                            opacity: 1 - away
                            spacing: Metrics.space2
                            width: parent.width - Metrics.space6 * 2
                            x: Metrics.space6
                            y: Metrics.space6

                            transform: Shift {
                                down: words.away * Motion.popoverSlideY
                            }

                            Tiles {
                                Layout.bottomMargin: Metrics.space3
                                Layout.fillWidth: true
                                visible: window.now.id === "windows"
                            }

                            Label {
                                Layout.fillWidth: true
                                font.pixelSize: Typography.page
                                font.weight: Font.DemiBold
                                text: I18n.tr(`tour.${window.now.id}`)
                                wrapMode: Text.Wrap
                            }

                            Label {
                                Layout.fillWidth: true
                                color: Colors.textMuted
                                lineHeight: 1.3
                                text: I18n.tr(`tour.${window.now.id}.about`)
                                wrapMode: Text.Wrap
                            }

                            ColumnLayout {
                                Layout.topMargin: Metrics.space2
                                spacing: 0
                                visible: window.now.keys.length > 0

                                Repeater {
                                    model: window.now.keys

                                    SettingRow {
                                        id: row

                                        required property var modelData

                                        title: I18n.tr(modelData[1])

                                        Keycap {
                                            text: row.modelData[0]
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // On the edge of the card, so that they go with it.
                    Item {
                        id: buttons

                        anchors.bottom: parent.bottom
                        anchors.bottomMargin: Metrics.space6
                        height: Metrics.control + Metrics.space1
                        width: words.width
                        x: Metrics.space6

                        TextButton {
                            height: parent.height
                            text: I18n.tr(window.step ? "setup.back" : "tour.skip")

                            onClicked: {
                                if (window.step)
                                    window.go(-1);
                                else
                                    Windows.close();
                            }
                        }

                        Dots {
                            anchors.centerIn: parent
                            count: window.steps.length
                            current: window.step
                        }

                        TextButton {
                            anchors.right: parent.right
                            height: parent.height
                            primary: true
                            text: I18n.tr(window.last ? "tour.finish" : "setup.next")

                            onClicked: window.go(1)
                        }
                    }
                }
            }

            // The words go before the card moves far and come back when it is about to land.
            SequentialAnimation {
                id: change

                NumberAnimation {
                    duration: Motion.fast
                    property: "away"
                    target: words
                    to: 1
                }

                ScriptAction {
                    script: window.shown = window.step
                }

                Glide {
                    property: "away"
                    target: words
                    to: 0
                }
            }
        }
    }
}
