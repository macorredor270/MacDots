pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import qs.services
import qs.theme
import qs.widgets

LazyLoader {
    id: root

    property string folder: ""

    function nameOf(path: string): string {
        return path.slice(path.lastIndexOf("/") + 1);
    }

    function setFolders(folders: var): void {
        root.folder = "";
        Macd.send("set_wallpaper_folders", {
            folders
        });
    }

    active: Windows.current === "wallpapers"

    Modal {
        id: window

        readonly property var shown: {
            const wanted = search.text.toLowerCase();
            return Macd.wallpapers.filter(path => path.startsWith(root.folder) && root.nameOf(path).toLowerCase().includes(wanted));
        }

        // The folder dialog is a normal window: it would open underneath.
        visible: !picker.running

        Component.onCompleted: {
            Macd.send("get_wallpapers", {});
            search.focusInput();
        }

        Process {
            id: picker

            command: ["zenity", "--file-selection", "--directory", `--title=${I18n.tr("wallpapers.title")}`]
            stdout: SplitParser {
                onRead: path => root.setFolders([...Macd.wallpaperFolders.filter(folder => folder !== path), path])
            }
        }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Metrics.space4
            spacing: Metrics.space3

            RowLayout {
                spacing: Metrics.space2

                Field {
                    id: search

                    Layout.fillWidth: true
                    placeholder: I18n.tr("wallpapers.search")

                    onAccepted: {
                        if (window.shown.length > 0)
                            Macd.send("set_wallpaper", {
                                path: window.shown[0]
                            });
                    }
                    onCancelled: Windows.close()
                }

                TextButton {
                    implicitHeight: search.implicitHeight
                    primary: true
                    text: I18n.tr("wallpapers.browse")

                    onClicked: picker.running = true
                }
            }

            Flow {
                Layout.fillWidth: true
                spacing: Metrics.space2

                TextButton {
                    primary: root.folder === ""
                    text: I18n.tr("wallpapers.all")

                    onClicked: root.folder = ""
                }

                Repeater {
                    model: Macd.wallpaperFolders

                    Row {
                        id: chip

                        required property string modelData

                        TextButton {
                            primary: root.folder === `${chip.modelData}/`
                            text: root.nameOf(chip.modelData)

                            onClicked: root.folder = `${chip.modelData}/`
                        }

                        IconButton {
                            anchors.verticalCenter: parent.verticalCenter
                            icon: "close"
                            iconSize: 11
                            label: `${I18n.tr("wallpapers.remove")}: ${root.nameOf(chip.modelData)}`

                            onClicked: root.setFolders(Macd.wallpaperFolders.filter(folder => folder !== chip.modelData))
                        }
                    }
                }
            }

            Label {
                color: Colors.textMuted
                text: I18n.tr("wallpapers.empty")
                visible: window.shown.length === 0
            }

            GridView {
                id: grid

                Layout.fillHeight: true
                Layout.fillWidth: true
                boundsBehavior: Flickable.StopAtBounds
                cellHeight: Math.round(cellWidth * 0.62) + 24
                cellWidth: Math.floor(width / Math.max(2, Math.floor(width / 270)))
                clip: true
                model: window.shown

                delegate: Item {
                    required property string modelData

                    height: grid.cellHeight
                    width: grid.cellWidth

                    WallpaperTile {
                        anchors.fill: parent
                        anchors.margins: Metrics.space1
                        name: root.nameOf(parent.modelData)
                        path: parent.modelData
                    }
                }
            }
        }
    }
}
