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
    property var hoveredScreens: ({})
    readonly property bool overBar: Object.keys(hoveredScreens).length > 0

    // The application whose menu is open.
    property var trayItem: null

    property var anchors: ({})

    function setBarHover(screenName: string, hovered: bool): void {
        if (!screenName)
            return;
        if (hovered && hoveredScreens[screenName])
            return;
        if (!hovered && !hoveredScreens[screenName])
            return;
        const next = Object.assign({}, hoveredScreens);
        if (hovered)
            next[screenName] = true;
        else
            delete next[screenName];
        hoveredScreens = next;
    }

    function register(anchor: Item): void {
        if (!anchor?.screen || !anchor.popover)
            return;
        const next = Object.assign({}, anchors);
        for (const key of Object.keys(next)) {
            if (next[key] === anchor)
                delete next[key];
        }
        next[`${anchor.screen.name}/${anchor.popover}`] = anchor;
        anchors = next;
    }

    function unregister(anchor: Item): void {
        let changed = false;
        const next = Object.assign({}, anchors);
        for (const key of Object.keys(next)) {
            if (next[key] === anchor) {
                delete next[key];
                changed = true;
            }
        }
        if (changed)
            anchors = next;
    }

    function open(anchor: Item): void {
        if (!anchor?.screen)
            return;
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

    // Action deferred until the popover finishes closing (e.g. region screenshots).
    property var afterClose: null

    function close(): void {
        current = "";
    }

    function runAfterClose(fn: var): void {
        afterClose = fn;
        close();
    }

    function flushAfterClose(): void {
        if (!afterClose)
            return;
        const fn = afterClose;
        afterClose = null;
        fn();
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
        if (!target)
            return;
        const anchor = anchors[`${target.name}/${name}`];
        if (anchor)
            toggle(anchor);
        else
            console.warn("no popover named", name);
    }
}
