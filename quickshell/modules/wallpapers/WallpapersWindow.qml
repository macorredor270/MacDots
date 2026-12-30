pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Io
import qs.services
import qs.theme
import qs.widgets

AppWindow {
    id: root

    // Empty: all of them.
    property string folder
    property string target
    readonly property string current: Macd.wallpaperScreens[target] ?? Macd.wallpaper
    readonly property var shown: {
        const wanted = search.text.trim().toLowerCase();
        return Macd.wallpapers.filter(path => path.startsWith(folder) && nameOf(path).toLowerCase().includes(wanted));
    }

    function nameOf(path: string): string {
        return path.slice(path.lastIndexOf("/") + 1);
    }

    function choose(path: string): void {
        Macd.send("set_wallpaper", {
            path,
            screen: target || null
        });
    }

    // Among those in view, so the folder and the search count.
    function chooseAny(): void {
        const others = shown.filter(path => path !== current);
        if (others.length === 0)
            return;
        choose(others[Math.floor(Math.random() * others.length)]);
    }

    function setFolders(folders: var): void {
        folder = "";
        Macd.send("set_wallpaper_folders", {
            folders
        });
    }

    appId: "dev.macorredor.MacDots.Wallpapers"
    preferred: Qt.size(960, 640)
    title: I18n.tr("wallpapers.title")

    leading: Field {
        id: search

        placeholder: I18n.tr("common.search")
        width: 200

        Keys.onDownPressed: grid.forceActiveFocus()
        onAccepted: {
            if (text && root.shown.length > 0)
                root.choose(root.shown[0]);
        }
        onCancelled: {
            text = "";
            grid.forceActiveFocus();
        }
    }
    trailing: [
        Select {
            label: I18n.tr("wallpapers.folder")
            options: ["", ...Macd.wallpaperFolders.map(folder => `${folder.replace(/\/+$/, "")}/`)].map(value => ({
                        value,
                        text: value ? root.nameOf(value.slice(0, -1)) : I18n.tr("wallpapers.all")
                    }))
            value: root.folder
            visible: Macd.wallpaperFolders.length > 1
            width: Math.min(implicitWidth, 160)

            onPicked: value => root.folder = value
        },
        IconButton {
            enabled: root.shown.some(path => path !== root.current)
            icon: "shuffle"
            label: I18n.tr("wallpapers.random")

            onClicked: root.chooseAny()
        },
        MenuButton {
            id: options

            icon: "options"
            label: I18n.tr("wallpapers.options")

            MenuTitle {
                first: true
                text: I18n.tr("wallpapers.fit")
            }

            Repeater {
                model: ["fill", "fit", "center"]

                ListRow {
                    required property string modelData

                    marked: Macd.wallpaperFit === modelData
                    text: I18n.tr(`wallpapers.fit.${modelData}`)
                    width: parent?.width ?? 0

                    onClicked: {
                        Macd.send("set_wallpaper_fit", {
                            fit: modelData
                        });
                        options.close();
                    }
                }
            }

            MenuTitle {
                text: I18n.tr("wallpapers.screen")
                visible: Quickshell.screens.length > 1
            }

            Repeater {
                model: Quickshell.screens.length > 1 ? ["", ...Quickshell.screens.map(screen => screen.name)] : []

                ListRow {
                    required property string modelData

                    marked: root.target === modelData
                    text: modelData || I18n.tr("wallpapers.allScreens")
                    width: parent?.width ?? 0

                    onClicked: {
                        root.target = modelData;
                        options.close();
                    }
                }
            }

            MenuTitle {
                text: I18n.tr("wallpapers.folders")
            }

            ListRow {
                marked: Macd.wallpaperSubfolders
                text: I18n.tr("wallpapers.subfolders")
                width: parent.width

                onClicked: {
                    Macd.send("set_wallpaper_subfolders", {
                        on: !Macd.wallpaperSubfolders
                    });
                    options.close();
                }
            }

            ListRow {
                text: I18n.tr("wallpapers.browse")
                width: parent.width

                onClicked: {
                    options.close();
                    picker.running = true;
                }
            }

            Repeater {
                model: Macd.wallpaperFolders

                ListRow {
                    required property string modelData

                    text: I18n.tr("wallpapers.remove", root.nameOf(modelData))
                    width: parent?.width ?? 0

                    onClicked: {
                        options.close();
                        root.setFolders(Macd.wallpaperFolders.filter(folder => folder !== modelData));
                    }
                }
            }
        }
    ]

    Component.onCompleted: Macd.send("get_wallpapers", {})
    onAsked: Macd.send("get_wallpapers", {})

    Shortcut {
        sequences: [StandardKey.Find]

        onActivated: search.focusInput()
    }

    Process {
        id: picker

        command: ["zenity", "--file-selection", "--directory", `--title=${I18n.tr("wallpapers.title")}`]
        stdout: SplitParser {
            onRead: path => {
                const trimmed = path.trim();
                if (trimmed)
                    root.setFolders([...Macd.wallpaperFolders.filter(folder => folder !== trimmed), trimmed]);
            }
        }
    }

    GridView {
        id: grid

        readonly property int gap: Metrics.space2
        readonly property int room: width - gap
        readonly property int columns: Math.max(2, Math.round(room / 316))
        // Pixels that do not divide: for the last column.
        readonly property int rest: room - cellWidth * columns

        activeFocusOnTab: true
        anchors.fill: parent
        boundsBehavior: Flickable.StopAtBounds
        cellHeight: Math.round((cellWidth - gap) * 9 / 16) + gap
        cellWidth: Math.floor(room / columns)
        clip: true
        focus: true
        leftMargin: gap
        topMargin: gap

        model: ScriptModel {
            values: root.shown

            onValuesChanged: {
                if (root.shown.length === 0) {
                    grid.currentIndex = -1;
                    return;
                }
                grid.currentIndex = Math.max(0, root.shown.indexOf(root.current));
                grid.positionViewAtIndex(grid.currentIndex, GridView.Contain);
            }
        }

        // Scroll without a flick: while one is running, a click only stops it and chooses nothing.
        WheelHandler {
            acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad

            onWheel: event => {
                const top = grid.originY - grid.topMargin;
                const end = Math.max(top, grid.originY + grid.contentHeight - grid.height);
                grid.contentY = Math.max(top, Math.min(end, grid.contentY - event.angleDelta.y));
            }
        }

        Keys.onReturnPressed: {
            if (currentIndex >= 0 && currentIndex < root.shown.length)
                root.choose(root.shown[currentIndex]);
        }
        Keys.onSpacePressed: {
            if (currentIndex >= 0 && currentIndex < root.shown.length)
                root.choose(root.shown[currentIndex]);
        }

        delegate: Item {
            id: cell

            required property int index
            required property string modelData

            height: grid.cellHeight
            width: grid.cellWidth

            WallpaperTile {
                current: cell.modelData === root.current
                height: parent.height - grid.gap
                name: root.nameOf(cell.modelData).replace(/\.[^.]+$/, "")
                path: cell.modelData
                selected: grid.activeFocus && cell.GridView.isCurrentItem
                width: parent.width - grid.gap + (cell.index % grid.columns === grid.columns - 1 ? grid.rest : 0)

                onChosen: {
                    grid.currentIndex = cell.index;
                    root.choose(cell.modelData);
                }
            }
        }
    }

    Column {
        anchors.centerIn: parent
        spacing: Metrics.space3
        visible: grid.count === 0

        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            color: Colors.textMuted
            text: I18n.tr("wallpapers.empty")
        }

        TextButton {
            anchors.horizontalCenter: parent.horizontalCenter
            text: I18n.tr("wallpapers.browse")
            visible: search.text === ""

            onClicked: picker.running = true
        }
    }

    ScrollMark {
        view: grid
    }
}
