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
    // Empty: all of them.
    property string target: ""
    readonly property string current: Macd.wallpaperScreens[target] ?? Macd.wallpaper

    function nameOf(path: string): string {
        return path.slice(path.lastIndexOf("/") + 1);
    }

    function choose(path: string): void {
        Macd.send("set_wallpaper", {
            path,
            screen: target || null
        });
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

                    Keys.onDownPressed: grid.forceActiveFocus()
                    onAccepted: {
                        if (text && window.shown.length > 0)
                            root.choose(window.shown[0]);
                    }
                    onCancelled: Windows.close()
                }

                TextButton {
                    enabled: window.shown.some(path => path !== root.current)
                    implicitHeight: search.implicitHeight
                    text: I18n.tr("wallpapers.random")

                    // Among those in view, so the folder and the search count.
                    onClicked: {
                        const others = window.shown.filter(path => path !== root.current);
                        root.choose(others[Math.floor(Math.random() * others.length)]);
                    }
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

            GridView {
                id: grid

                readonly property int columns: Math.max(2, Math.floor(width / 270))

                Layout.fillHeight: true
                Layout.fillWidth: true
                activeFocusOnTab: true
                boundsBehavior: Flickable.StopAtBounds
                cellHeight: Math.round(cellWidth * 0.62) + 24
                cellWidth: Math.floor(width / columns)
                clip: true
                model: window.shown

                Keys.onReturnPressed: root.choose(window.shown[currentIndex])
                Keys.onUpPressed: event => {
                    if (currentIndex < columns)
                        search.focusInput();
                    else
                        event.accepted = false;
                }
                // Opens where the current one is.
                onModelChanged: {
                    currentIndex = Math.max(0, window.shown.indexOf(root.current));
                    positionViewAtIndex(currentIndex, GridView.Center);
                }

                delegate: Item {
                    id: cell

                    required property int index
                    required property string modelData

                    height: grid.cellHeight
                    width: grid.cellWidth

                    WallpaperTile {
                        anchors.fill: parent
                        anchors.margins: Metrics.space1
                        current: cell.modelData === root.current
                        name: root.nameOf(cell.modelData).replace(/\.\w+$/, "")
                        path: cell.modelData
                        selected: grid.activeFocus && cell.GridView.isCurrentItem

                        onChosen: root.choose(cell.modelData)
                    }
                }

                Label {
                    anchors.centerIn: parent
                    color: Colors.textMuted
                    text: I18n.tr("wallpapers.empty")
                    visible: grid.count === 0
                }
            }

            Separator {
                Layout.fillWidth: true
            }

            RowLayout {
                spacing: Metrics.space2

                Repeater {
                    model: Quickshell.screens.length > 1 ? ["", ...Quickshell.screens.map(screen => screen.name)] : []

                    TextButton {
                        required property string modelData

                        primary: root.target === modelData
                        text: modelData || I18n.tr("wallpapers.allScreens")

                        onClicked: root.target = modelData
                    }
                }

                Item {
                    Layout.fillWidth: true
                }

                Label {
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    text: I18n.tr("wallpapers.subfolders")
                }

                Switch {
                    Layout.rightMargin: Metrics.space2
                    checked: Macd.wallpaperSubfolders
                    label: I18n.tr("wallpapers.subfolders")

                    onToggled: on => Macd.send("set_wallpaper_subfolders", {
                            on
                        })
                }

                Repeater {
                    model: ["fill", "fit", "center"]

                    TextButton {
                        required property string modelData

                        primary: Macd.wallpaperFit === modelData
                        text: I18n.tr(`wallpapers.fit.${modelData}`)

                        onClicked: Macd.send("set_wallpaper_fit", {
                            fit: modelData
                        })
                    }
                }
            }
        }
    }
}
