pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// What opens at login: the applications of the user, and what the desktop starts by itself.
Flickable {
    id: root

    readonly property var entries: Macd.startup?.entries ?? []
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

        spacing: Metrics.space3
        width: root.width

        Label {
            Layout.fillWidth: true
            Layout.rightMargin: Metrics.space4 * 2
            color: Colors.textMuted
            text: I18n.tr("tasks.startup.about")
            wrapMode: Text.Wrap
        }

        Label {
            color: Colors.textFaint
            text: I18n.tr("tasks.startup.empty")
            visible: root.entries.length === 0
        }

        Repeater {
            model: root.entries

            RowLayout {
                id: entry

                required property var modelData
                readonly property string image: modelData.icon ? Quickshell.iconPath(modelData.icon, true) : ""

                spacing: Metrics.space3

                Image {
                    Layout.preferredHeight: 24
                    Layout.preferredWidth: 24
                    source: entry.image
                    sourceSize: Qt.size(48, 48)
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2

                    Label {
                        Layout.fillWidth: true
                        text: entry.modelData.name
                    }

                    Label {
                        Layout.fillWidth: true
                        color: Colors.textFaint
                        font.family: Typography.mono
                        font.pixelSize: Typography.caption
                        text: entry.modelData.command
                    }
                }

                Switch {
                    checked: entry.modelData.enabled
                    label: entry.modelData.name

                    onToggled: checked => root.set(entry.modelData.id, checked)
                }
            }
        }

        Field {
            id: search

            Layout.fillWidth: true
            Layout.topMargin: Metrics.space2
            placeholder: I18n.tr("tasks.startup.search")

            onCancelled: text = ""
        }

        Repeater {
            model: root.found

            ListRow {
                required property DesktopEntry modelData

                Layout.fillWidth: true
                dotted: false
                meta: I18n.tr("tasks.startup.add")
                text: modelData.name

                onClicked: {
                    root.set(modelData.id.endsWith(".desktop") ? modelData.id : `${modelData.id}.desktop`, true);
                    search.text = "";
                }
            }
        }

        Label {
            Layout.topMargin: Metrics.space3
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: I18n.tr("tasks.startup.session")
        }

        Repeater {
            model: Macd.startup?.session ?? []

            Label {
                required property string modelData

                Layout.fillWidth: true
                color: Colors.textFaint
                font.family: Typography.mono
                font.pixelSize: Typography.caption
                text: modelData
            }
        }
    }
}
