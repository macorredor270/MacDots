pragma Singleton
import QtQuick
import Quickshell

// Which popover is open, on which screen and under which part of the bar.
Singleton {
    id: root

    property string current: ""
    property ShellScreen screen: null
    property real center: 0
    // The pointer is on the bar, from where they open.
    property bool overBar

    // The application whose menu is open.
    property var trayItem: null

    property var anchors: ({})

    function register(anchor: Item): void {
        anchors[`${anchor.screen.name}/${anchor.popover}`] = anchor;
    }

    function unregister(anchor: Item): void {
        for (const key of Object.keys(anchors)) {
            if (anchors[key] === anchor)
                delete anchors[key];
        }
    }

    function open(anchor: Item): void {
        screen = anchor.screen;
        center = anchor.visible && anchor.width > 0 ? anchor.mapToItem(null, anchor.width / 2, 0).x : screen.width / 2;
        current = anchor.popover;
    }

    // Every icon of the tray has its own menu, so they do not register by name.
    function openTray(anchor: Item, screen: ShellScreen, item: var): void {
        const again = current === "tray" && trayItem === item && root.screen === screen;
        close();
        if (again)
            return;
        trayItem = item;
        root.screen = screen;
        center = anchor.mapToItem(null, anchor.width / 2, 0).x;
        current = "tray";
    }

    // Quick taskbar menu opened by clicking empty space on the bar.
    function toggleBarMenu(target: ShellScreen, x: real): void {
        if (current === "barMenu" && screen === target) {
            close();
            return;
        }
        screen = target;
        center = x;
        current = "barMenu";
    }

    function close(): void {
        current = "";
    }

    function isOpen(anchor: Item): bool {
        return current !== "" && current === anchor.popover && screen === anchor.screen;
    }

    function toggle(anchor: Item): void {
        if (isOpen(anchor))
            close();
        else
            open(anchor);
    }

    function toggleOn(name: string, target: ShellScreen): void {
        const anchor = anchors[`${target.name}/${name}`];
        if (anchor)
            toggle(anchor);
        else
            console.warn("no popover named", name);
    }
}
