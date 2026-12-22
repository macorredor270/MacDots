pragma Singleton
import QtQuick
import Quickshell

// Which popover is open, on which screen and under which part of the bar.
Singleton {
    id: root

    property string current: ""
    property ShellScreen screen: null
    property real center: 0
    // A form is being filled in: moving the pointer away must not close it.
    property bool pinned: false
    // Opened on purpose: takes the keyboard. One opened by a passing pointer must not.
    property bool deliberate: false

    // The application whose menu is open.
    property var trayItem: null

    property var anchors: ({})
    property var candidate: null
    property bool overBar: false
    property bool overCard: false
    property real openedAt: 0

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
        openTimer.stop();
        closeTimer.stop();
        pinned = false;
        deliberate = false;
        screen = anchor.screen;
        center = anchor.mapToItem(null, anchor.width / 2, 0).x;
        current = anchor.popover;
        openedAt = Date.now();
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
        deliberate = true;
    }

    function close(): void {
        openTimer.stop();
        closeTimer.stop();
        overCard = false;
        pinned = false;
        current = "";
    }

    function isOpen(anchor: Item): bool {
        return current !== "" && current === anchor.popover && screen === anchor.screen;
    }

    function toggle(anchor: Item): void {
        // The pointer may have opened it on its way to this very click.
        if (isOpen(anchor) && Date.now() - openedAt >= 400) {
            close();
            return;
        }
        if (!isOpen(anchor))
            open(anchor);
        deliberate = true;
    }

    function toggleOn(name: string, target: ShellScreen): void {
        const anchor = anchors[`${target.name}/${name}`];
        if (!anchor) {
            console.warn("no popover named", name);
        } else if (isOpen(anchor)) {
            close();
        } else {
            open(anchor);
            deliberate = true;
        }
    }

    function enter(anchor: Item): void {
        overBar = true;
        closeTimer.stop();
        if (isOpen(anchor) || pinned)
            return;
        if (current !== "") {
            open(anchor);
        } else if (anchor.opensOnHover) {
            candidate = anchor;
            openTimer.restart();
        }
    }

    function leave(): void {
        overBar = false;
        openTimer.stop();
        closeTimer.restart();
    }

    onOverCardChanged: overCard ? closeTimer.stop() : closeTimer.restart()

    Timer {
        id: openTimer

        interval: 60
        onTriggered: root.open(root.candidate)
    }

    Timer {
        id: closeTimer

        interval: 100
        onTriggered: {
            if (!root.overBar && !root.overCard && !root.pinned)
                root.close();
        }
    }
}
