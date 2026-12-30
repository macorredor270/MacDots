pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// What opens at login: the applications of the user, and what the desktop starts by itself.
FocusScope {
    id: root

    readonly property var entries: Macd.startup?.entries ?? []
    readonly property var session: Macd.startup?.session ?? []
    // What the desktop's own programs are for, and their icon.
    readonly property var known: ({
            "cliphist": ["copy", "clipboard"],
            "dbus-update-activation-environment": ["settings", "environment"],
            "hypridle": ["lock", "idle"],
            "kitty": ["terminal", "terminal"],
            "mac": ["mac", "shell"]
        })

    focus: true

    Component.onCompleted: Macd.send("get_startup", {})

    TableHead {
        id: head

        columns: [
            {
                text: I18n.tr("tasks.startup.name"),
                width: 340
            },
            {
                text: I18n.tr("tasks.startup.command")
            },
            {
                text: I18n.tr("tasks.startup.when"),
                width: 80,
                number: true
            }
        ]
        width: parent.width
    }

    Flickable {
        id: scroll

        boundsBehavior: Flickable.StopAtBounds
        clip: true
        contentHeight: column.height

        anchors {
            bottom: parent.bottom
            left: parent.left
            right: parent.right
            top: head.bottom
        }

        Column {
            id: column

            width: parent.width

            Section {
                text: I18n.tr("tasks.startup.apps")
            }

            Section {
                font.weight: Font.Normal
                text: I18n.tr("tasks.startup.empty")
                visible: root.entries.length === 0
            }

            Repeater {
                model: ScriptModel {
                    objectProp: "id"
                    values: root.entries
                }

                Line {
                    id: entry

                    required property var modelData

                    command: modelData.command
                    image: Quickshell.iconPath(modelData.icon || "application-x-executable", true)
                    name: modelData.name

                    Switch {
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        checked: entry.modelData.enabled
                        label: entry.modelData.name

                        onToggled: enabled => Macd.send("set_startup", {
                                id: entry.modelData.id,
                                enabled
                            })
                    }
                }
            }

            Section {
                text: I18n.tr("tasks.startup.session")
            }

            Repeater {
                model: root.session

                Line {
                    required property string modelData
                    readonly property string program: Units.program(modelData)
                    readonly property var use: Object.hasOwn(root.known, program) ? root.known[program] : null

                    command: modelData
                    glyph: use?.[0] ?? ""
                    image: use ? "" : Apps.icon(program) || Quickshell.iconPath("application-x-executable", true)
                    name: use ? I18n.tr(`tasks.startup.is.${program === "cliphist" && modelData.includes("--type image") ? "clipboardImages" : use[1]}`) : program

                    Label {
                        anchors.fill: parent
                        color: Colors.textMuted
                        horizontalAlignment: Text.AlignRight
                        text: I18n.tr("tasks.startup.fixed")
                    }
                }
            }
        }
    }

    ScrollMark {
        view: scroll
    }

    component Section: Label {
        color: Colors.textMuted
        font.pixelSize: Typography.small
        font.weight: Font.DemiBold
        height: Metrics.control
        x: Metrics.space3
    }

    // One program: its icon, what it is, what runs, and at the end whether it can be turned off.
    component Line: Rectangle {
        id: row

        required property string command
        required property string name
        property string glyph
        property string image
        default property alias end: trailing.data

        color: hover.hovered ? Colors.hover : "transparent"
        Behavior on color {
            ColorAnimation {
                duration: Motion.fast
            }
        }
        height: Metrics.control
        width: column.width

        HoverHandler {
            id: hover
        }

        RowLayout {
            spacing: Metrics.space3

            anchors {
                fill: parent
                leftMargin: Metrics.space3
                rightMargin: Metrics.space4
            }

            RowLayout {
                Layout.fillWidth: false
                Layout.preferredWidth: 340
                spacing: Metrics.space2

                Item {
                    Layout.preferredHeight: Metrics.icon
                    Layout.preferredWidth: Metrics.icon

                    Image {
                        anchors.fill: parent
                        asynchronous: true
                        source: row.image
                        sourceSize: Qt.size(32, 32)
                        visible: row.image !== ""
                    }

                    Icon {
                        name: row.glyph
                        visible: row.glyph !== ""
                    }
                }

                Label {
                    Layout.fillWidth: true
                    text: row.name
                }
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                elide: Text.ElideMiddle
                font.family: Typography.mono
                font.pixelSize: Typography.small
                text: row.command
            }

            Item {
                id: trailing

                Layout.fillHeight: true
                Layout.preferredWidth: 80
            }
        }
    }
}
