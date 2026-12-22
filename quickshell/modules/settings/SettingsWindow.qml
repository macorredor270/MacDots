pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

LazyLoader {
    id: root

    readonly property string page: Windows.settingsPage
    readonly property var groups: [
        {
            title: "settings.group.environment",
            pages: [
                {
                    id: "desktop",
                    icon: "desktop"
                },
                {
                    id: "bar",
                    icon: "bar"
                },
                {
                    id: "displays",
                    icon: "display"
                },
                {
                    id: "input",
                    icon: "keyboard"
                },
                {
                    id: "lock",
                    icon: "lock"
                }
            ]
        },
        {
            title: "settings.group.devices",
            pages: [
                {
                    id: "sound",
                    icon: "vol"
                },
                {
                    id: "network",
                    icon: "wifi"
                }
            ]
        },
        {
            title: "settings.group.computer",
            pages: [
                {
                    id: "session",
                    icon: "power"
                },
                {
                    id: "security",
                    icon: "shield"
                },
                {
                    id: "diagnostics",
                    icon: "pulse"
                },
                {
                    id: "about",
                    icon: "mac"
                }
            ]
        }
    ]

    active: Windows.current === "settings"

    Modal {
        RowLayout {
            anchors.fill: parent
            spacing: 0

            ColumnLayout {
                Layout.fillHeight: true
                Layout.margins: Metrics.space3
                Layout.maximumWidth: 230
                Layout.minimumWidth: 230
                spacing: Metrics.space1

                Label {
                    Layout.bottomMargin: Metrics.space2
                    Layout.leftMargin: Metrics.space2
                    Layout.topMargin: Metrics.space2
                    font.pixelSize: Typography.title
                    font.weight: Font.DemiBold
                    text: I18n.tr("settings.title")
                }

                Repeater {
                    model: root.groups

                    ColumnLayout {
                        id: group

                        required property var modelData

                        spacing: 2

                        Label {
                            Layout.leftMargin: Metrics.space2
                            Layout.topMargin: Metrics.space2
                            color: Colors.textFaint
                            font.pixelSize: Typography.caption
                            text: I18n.tr(group.modelData.title)
                        }

                        Repeater {
                            model: group.modelData.pages

                            ListRow {
                                required property var modelData

                                Layout.fillWidth: true
                                icon: modelData.icon
                                selected: root.page === modelData.id
                                text: I18n.tr(`settings.${modelData.id}`)

                                onClicked: Windows.settingsPage = modelData.id
                            }
                        }
                    }
                }

                Item {
                    Layout.fillHeight: true
                }

                Separator {
                    Layout.fillWidth: true
                }

                ListRow {
                    Layout.fillWidth: true
                    icon: "image"
                    text: I18n.tr("wallpapers.title")

                    onClicked: Windows.show("wallpapers")
                }
            }

            Rectangle {
                Layout.fillHeight: true
                Layout.preferredWidth: 1
                color: Colors.border
            }

            Flickable {
                id: scroll

                Layout.fillHeight: true
                Layout.fillWidth: true
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                contentHeight: page.height + Metrics.space4 * 3

                Loader {
                    id: page

                    source: Qt.resolvedUrl(`${root.page[0].toUpperCase()}${root.page.slice(1)}Page.qml`)
                    width: scroll.width - x * 2
                    x: Metrics.space4 * 1.5
                    y: Metrics.space4 * 1.5

                    onSourceChanged: scroll.contentY = 0
                }
            }
        }

        IconButton {
            anchors.margins: Metrics.space2
            anchors.right: parent.right
            anchors.top: parent.top
            icon: "close"
            label: I18n.tr("common.close")

            onClicked: Windows.close()
        }
    }
}
