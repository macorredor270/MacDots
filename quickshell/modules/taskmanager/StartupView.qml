pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// What opens at login: the applications of the user, and what the desktop starts by itself.
Flickable {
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
    readonly property var found: {
        const wanted = search.text.trim().toLowerCase();
        if (!wanted)
            return [];
        return DesktopEntries.applications.values.filter(app => app.name.toLowerCase().includes(wanted)).slice(0, 6);
    }

    function set(id: string, enabled: bool): void {
        Macd.send("set_startup", {
            id,
            enabled
        });
    }

    boundsBehavior: Flickable.StopAtBounds
    clip: true
    contentHeight: column.implicitHeight

    Component.onCompleted: Macd.send("get_startup", {})

    ColumnLayout {
        id: column

        spacing: 0
        width: root.width

        Field {
            id: search

            Layout.fillWidth: true
            Layout.rightMargin: Metrics.space4 * 2
            placeholder: I18n.tr("tasks.startup.search")

            onCancelled: text = ""
        }

        Repeater {
            model: root.found

            ListRow {
                required property DesktopEntry modelData

                Layout.fillWidth: true
                markable: false
                meta: I18n.tr("tasks.startup.add")
                text: modelData.name

                onClicked: {
                    root.set(modelData.id.endsWith(".desktop") ? modelData.id : `${modelData.id}.desktop`, true);
                    search.text = "";
                }
            }
        }

        RowLayout {
            Layout.leftMargin: Metrics.space2
            Layout.rightMargin: Metrics.space2
            Layout.topMargin: Metrics.space3
            spacing: Metrics.space3

            Head {
                Layout.leftMargin: 16 + Metrics.space3
                Layout.preferredWidth: 280
                text: I18n.tr("tasks.startup.name")
            }

            Head {
                Layout.fillWidth: true
                text: I18n.tr("tasks.startup.command")
            }

            Head {
                Layout.preferredWidth: 70
                horizontalAlignment: Text.AlignRight
                text: I18n.tr("tasks.startup.when")
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            Layout.topMargin: Metrics.space2
            color: Colors.border
        }

        Section {
            text: I18n.tr("tasks.startup.apps", root.entries.length)
        }

        Label {
            Layout.leftMargin: Metrics.space2 + 16 + Metrics.space3
            Layout.preferredHeight: 30
            color: Colors.textFaint
            font.pixelSize: Typography.small
            text: I18n.tr("tasks.startup.empty")
            visible: root.entries.length === 0
        }

        Repeater {
            model: root.entries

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

                    onToggled: checked => root.set(entry.modelData.id, checked)
                }
            }
        }

        Section {
            text: I18n.tr("tasks.startup.session", root.session.length)
        }

        Repeater {
            model: root.session

            Line {
                id: line

                required property string modelData
                readonly property string program: Units.program(modelData)
                readonly property var use: root.known[program]

                command: modelData
                glyph: use?.[0] ?? ""
                image: use ? "" : Apps.icon(program) || Quickshell.iconPath("application-x-executable", true)
                name: use ? I18n.tr(`tasks.startup.is.${modelData.includes("--type image") ? "clipboardImages" : use[1]}`) : program

                Label {
                    anchors.fill: parent
                    color: Colors.textFaint
                    font.pixelSize: Typography.caption
                    horizontalAlignment: Text.AlignRight
                    text: I18n.tr("tasks.startup.fixed")
                }
            }
        }
    }

    component Head: Label {
        color: Colors.textFaint
        font.pixelSize: Typography.caption
    }

    component Section: Label {
        Layout.leftMargin: Metrics.space2
        Layout.preferredHeight: 32
        font.weight: Font.DemiBold
        verticalAlignment: Text.AlignBottom
        bottomPadding: Metrics.space1
    }

    // One program: its icon, what it is, what runs, and at the end whether it can be turned off.
    component Line: Rectangle {
        id: row

        required property string command
        required property string name
        property string glyph
        property string image
        default property alias end: trailing.data

        Layout.fillWidth: true
        color: hover.hovered ? Colors.hover : "transparent"
        implicitHeight: 30
        radius: Metrics.radiusSmall

        HoverHandler {
            id: hover
        }

        RowLayout {
            spacing: Metrics.space3

            anchors {
                fill: parent
                leftMargin: Metrics.space2
                rightMargin: Metrics.space2
            }

            Item {
                Layout.preferredHeight: 16
                Layout.preferredWidth: 16

                Image {
                    anchors.fill: parent
                    source: row.image
                    sourceSize: Qt.size(32, 32)
                    visible: row.image !== ""
                }

                Icon {
                    anchors.fill: parent
                    name: row.glyph
                    size: 16
                }
            }

            Label {
                Layout.preferredWidth: 280
                text: row.name
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textFaint
                elide: Text.ElideMiddle
                font.family: Typography.mono
                font.pixelSize: Typography.caption
                text: row.command
            }

            Item {
                id: trailing

                Layout.fillHeight: true
                Layout.preferredWidth: 70
            }
        }
    }
}
