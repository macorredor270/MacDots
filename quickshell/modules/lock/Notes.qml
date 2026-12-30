pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Column {
    id: root

    required property LockState session
    required property real available
    readonly property string shows: Macd.settings.lockNotifs ?? "titulo"
    readonly property bool listed: ["titulo", "todo"].includes(shows)
    readonly property var notes: shows === "nada" ? [] : root.session.notes

    // Whole cards from the first in sight: four at most, and those that fit.
    property int first
    property bool clearing: false
    property var clearingIds: []
    readonly property int shown: {
        let index = first;
        while (index < Math.min(cards.count, first + 4) && end(index) - offset <= available - 40)
            index++;
        return index - first;
    }
    readonly property int hidden: cards.count - first - shown
    readonly property real offset: stack.height && first ? end(first - 1) + stack.spacing : 0

    // Not even one card: only how many there are.
    readonly property bool cramped: cards.count > 0 && shown === 0

    function end(index: int): real {
        const card = stack.height ? cards.itemAt(index) : null;
        return card ? card.y + card.height : 0;
    }

    // Gone from here at once; the bar, when there is one to ask, forgets it too.
    function dismiss(id: int): void {
        session.notes = session.notes.filter(note => note.id !== id);
        call("dismiss", String(id));
    }

    function clear(): void {
        if (clearing || notes.length === 0)
            return;
        clearingIds = notes.map(note => note.id);
        if (Motion.popoverClose <= 0) {
            finishClear();
            return;
        }
        clearing = true;
        clearAnim.restart();
    }

    function finishClear(): void {
        const ids = new Set(clearingIds);
        clearingIds = [];
        clearing = false;
        const remaining = session.notes.filter(note => !ids.has(note.id));
        session.notes = remaining;
        stack.x = 0;
        stack.opacity = 1;
        if (remaining.length === 0) {
            call("clear");
        } else {
            for (const id of ids)
                call("dismiss", String(id));
        }
    }

    function call(...command): void {
        if (!root.session.preview)
            Quickshell.execDetached(["mac", "shell", "call", "notifications", ...command]);
    }

    // The ones in sight may be the last to go.
    onNotesChanged: {
        if (first >= notes.length)
            first = 0;
    }

    spacing: Metrics.space2

    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        font.pixelSize: Typography.title
        text: root.notes.length === 1 ? I18n.tr("lock.notes.one") : I18n.tr("lock.notes.many", root.notes.length)
        visible: (root.shows === "numero" || root.cramped) && root.notes.length > 0
    }

    Item {
        clip: true
        height: root.shown ? root.end(root.first + root.shown - 1) - root.offset : 0
        visible: root.listed
        width: parent.width

        Behavior on height {
            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.windowEasing
            }
        }

        Column {
            id: stack

            spacing: Metrics.space2
            width: parent.width
            y: -root.offset

            Behavior on y {
                NumberAnimation {
                    duration: Motion.normal
                    easing.type: Motion.windowEasing
                }
            }

            move: Transition {
                NumberAnimation {
                    duration: Motion.normal
                    easing.type: Motion.windowEasing
                    properties: "y"
                }
            }

            Repeater {
                id: cards

                model: ScriptModel {
                    objectProp: "id"
                    values: root.listed ? root.notes : []
                }
                delegate: Item {
                    id: cell

                    required property var modelData

                    height: note.height
                    width: stack.width

                    Note {
                        id: note

                        full: root.shows === "todo"
                        note: cell.modelData
                        width: parent.width

                        onDismissed: root.dismiss(cell.modelData.id)
                    }
                }
            }
        }
    }

    ParallelAnimation {
        id: clearAnim

        NumberAnimation {
            duration: Motion.popoverClose
            easing.type: Motion.windowEasing
            property: "x"
            target: stack
            to: 28
        }

        NumberAnimation {
            duration: Motion.popoverClose
            easing.type: Motion.windowEasing
            property: "opacity"
            target: stack
            to: 0
        }

        onFinished: root.finishClear()
    }

    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        opacity: root.clearing ? 0 : 1
        spacing: Metrics.space2
        visible: root.listed && root.notes.length > 0

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.fast
            }
        }

        TextButton {
            text: root.hidden > 0 ? I18n.tr("lock.notes.more", root.hidden) : I18n.tr("lock.notes.top")
            visible: !root.cramped && (root.hidden > 0 || root.first > 0)

            onClicked: root.first = root.hidden > 0 ? root.first + root.shown : 0
        }

        TextButton {
            text: I18n.tr("notifications.clear")

            onClicked: root.clear()
        }
    }
}
