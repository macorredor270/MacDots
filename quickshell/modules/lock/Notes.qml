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
    readonly property var notes: shows === "nada" ? [] : root.session.notes

    // Not even one card: only how many there are, instead of drawing over the password.
    readonly property bool cramped: list.row > 0 && available < list.row + 40

    // Gone from here at once; the bar, when there is one to ask, forgets it too.
    function dismiss(id: int): void {
        session.notes = session.notes.filter(note => note.id !== id);
        call("dismiss", String(id));
    }

    function clear(): void {
        session.notes = [];
        call("clear");
    }

    function call(...command): void {
        if (!root.session.preview)
            Quickshell.execDetached(["mac", "shell", "call", "notifications", ...command]);
    }

    spacing: Metrics.space2

    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        text: root.notes.length === 1 ? I18n.tr("lock.notes.one") : I18n.tr("lock.notes.many", root.notes.length)
        visible: (root.shows === "numero" || root.cramped) && root.notes.length > 0
    }

    ListView {
        id: list

        // Whole cards: four at most, and those that fit.
        readonly property real row: contentHeight > 0 ? (contentHeight + spacing) / count : 0
        readonly property int fitting: Math.max(1, Math.min(4, Math.floor((root.available - 40) / Math.max(1, row))))
        readonly property int hidden: Math.max(0, count - Math.round(contentY / Math.max(1, row)) - fitting)

        function page(): void {
            scroll.to = hidden > 0 ? Math.min(contentHeight - height, contentY + row * fitting) : 0;
            scroll.restart();
        }

        boundsBehavior: Flickable.StopAtBounds
        clip: true
        height: root.cramped ? 0 : Math.min(contentHeight, row * fitting - spacing)
        opacity: root.cramped ? 0 : 1
        spacing: Metrics.space2
        visible: count > 0 && ["titulo", "todo"].includes(root.shows)
        width: parent.width

        model: ScriptModel {
            objectProp: "id"
            values: root.notes
        }
        delegate: Item {
            id: cell

            required property var modelData

            height: note.height
            width: list.width

            Note {
                id: note

                full: root.shows === "todo"
                note: cell.modelData
                width: parent.width

                onDismissed: root.dismiss(cell.modelData.id)
            }
        }

        NumberAnimation on contentY {
            id: scroll

            duration: Motion.normal
            easing.type: Motion.easing
            running: false
        }
    }

    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: Metrics.space2
        visible: list.visible

        TextButton {
            text: list.hidden > 0 ? I18n.tr("lock.notes.more", list.hidden) : I18n.tr("lock.notes.top")
            visible: !root.cramped && (list.hidden > 0 || list.contentY > 1)

            onClicked: list.page()
        }

        TextButton {
            text: I18n.tr("notifications.clear")

            onClicked: root.clear()
        }
    }
}
