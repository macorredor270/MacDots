pragma ComponentBehavior: Bound
import QtQuick
import qs.theme
import qs.widgets

// Groups of lines around one axis: on its left what each line is about, on its right the text.
Flickable {
    id: root

    // `{ title, rows: [{ keys, side, text }] }`: `keys` to press or `side`, a word.
    required property var groups
    property int axis: 232
    property string empty

    function scroll(by: int): void {
        contentY = Math.max(0, Math.min(contentHeight - height, contentY + by * 64));
    }

    activeFocusOnTab: true
    boundsBehavior: Flickable.StopAtBounds
    clip: true
    contentHeight: column.height

    Keys.onDownPressed: scroll(1)
    Keys.onPressed: event => {
        const page = event.key === Qt.Key_PageDown ? 1 : event.key === Qt.Key_PageUp ? -1 : 0;
        if (page)
            scroll(page * (height - 64) / 64);
        event.accepted = page !== 0;
    }
    Keys.onUpPressed: scroll(-1)

    Label {
        anchors.left: column.left
        anchors.leftMargin: root.axis
        color: Colors.textMuted
        text: root.empty
        visible: root.groups.length === 0
        y: Metrics.space6
    }

    Column {
        id: column

        bottomPadding: Metrics.space6
        width: root.width

        Repeater {
            model: root.groups

            Column {
                id: group

                required property var modelData

                topPadding: Metrics.space6
                width: column.width

                Label {
                    bottomPadding: Metrics.space2
                    font.weight: Font.DemiBold
                    text: group.modelData.title
                    x: root.axis
                }

                Repeater {
                    model: group.modelData.rows

                    Item {
                        id: row

                        required property var modelData

                        height: Math.max(32, line.implicitHeight + Metrics.space2)
                        width: column.width

                        Keycap {
                            text: row.modelData.keys ?? ""
                            visible: text !== ""

                            anchors {
                                right: line.left
                                rightMargin: Metrics.space4
                                verticalCenter: parent.verticalCenter
                            }
                        }

                        Label {
                            color: Colors.textMuted
                            horizontalAlignment: Text.AlignRight
                            text: row.modelData.side ?? ""
                            width: root.axis - Metrics.space4 * 2

                            anchors {
                                baseline: line.baseline
                                right: line.left
                                rightMargin: Metrics.space4
                            }
                        }

                        Label {
                            id: line

                            anchors.verticalCenter: parent.verticalCenter
                            text: row.modelData.text
                            width: column.width - x - Metrics.space6
                            wrapMode: Text.Wrap
                            x: root.axis
                        }
                    }
                }
            }
        }
    }

    ScrollMark {
        parent: root
        view: root
    }
}
