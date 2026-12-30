pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.theme
import qs.widgets

// Structured card groups for shortcuts and release notes, with subtle row hover and clean badges.
Flickable {
    id: root

    // `{ title, rows: [{ keys, side, text }] }`: `keys` to press or `side`, a scope badge.
    required property var groups
    property string empty
    property string headerTitle
    property string headerSubtitle

    function scroll(by: real): void {
        contentY = Math.max(0, Math.min(Math.max(0, contentHeight - height), contentY + by * 64));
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
        anchors.horizontalCenter: parent.horizontalCenter
        color: Colors.textMuted
        text: root.empty
        visible: root.groups.length === 0
        y: Metrics.space6 * 2
    }

    Column {
        id: column

        bottomPadding: Metrics.space6
        leftPadding: Metrics.space6
        rightPadding: Metrics.space6
        spacing: Metrics.space4
        topPadding: Metrics.space4
        width: root.width

        // Optional summary banner (e.g. OS, compositor and commit in News).
        Rectangle {
            border.color: Colors.line
            border.width: 1
            color: Colors.raised
            height: bannerCol.implicitHeight + Metrics.space3 * 2
            radius: Metrics.radiusMenu
            visible: root.headerTitle !== ""
            width: column.width - Metrics.space6 * 2

            Column {
                id: bannerCol

                anchors.fill: parent
                anchors.margins: Metrics.space3
                spacing: 3

                Label {
                    font.weight: Font.DemiBold
                    text: root.headerTitle
                    width: parent.width
                }

                Label {
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    text: root.headerSubtitle
                    visible: text !== ""
                    width: parent.width
                }
            }
        }

        Repeater {
            model: root.groups

            Column {
                id: group

                required property var modelData

                spacing: Metrics.space2
                width: column.width - Metrics.space6 * 2

                RowLayout {
                    width: parent.width

                    Label {
                        Layout.fillWidth: true
                        Layout.leftMargin: Metrics.space1
                        color: Colors.textMuted
                        font.pixelSize: Typography.small
                        font.weight: Font.DemiBold
                        text: group.modelData.title
                    }

                    Label {
                        Layout.rightMargin: Metrics.space1
                        color: Colors.textFaint
                        font.pixelSize: Typography.small
                        text: String(group.modelData.rows.length)
                    }
                }

                Rectangle {
                    border.color: Colors.line
                    border.width: 1
                    color: Colors.raised
                    height: rowsCol.implicitHeight + Metrics.space1 * 2
                    radius: Metrics.radiusMenu
                    width: parent.width

                    Column {
                        id: rowsCol

                        anchors.left: parent.left
                        anchors.leftMargin: Metrics.space1
                        anchors.right: parent.right
                        anchors.rightMargin: Metrics.space1
                        anchors.top: parent.top
                        anchors.topMargin: Metrics.space1

                        Repeater {
                            model: group.modelData.rows

                            Item {
                                id: row

                                required property int index
                                required property var modelData

                                height: Math.max(38, contentRow.implicitHeight + Metrics.space2 * 2)
                                width: rowsCol.width

                                Separator {
                                    anchors.left: parent.left
                                    anchors.leftMargin: Metrics.space2
                                    anchors.right: parent.right
                                    anchors.rightMargin: Metrics.space2
                                    anchors.top: parent.top
                                    visible: row.index > 0
                                }

                                Rectangle {
                                    anchors.fill: parent
                                    anchors.margins: 2
                                    color: rowMouse.containsMouse ? Colors.hover : "transparent"
                                    radius: Metrics.radiusControl

                                    Behavior on color {
                                        ColorAnimation {
                                            duration: Motion.fast
                                        }
                                    }
                                }

                                RowLayout {
                                    id: contentRow

                                    anchors.left: parent.left
                                    anchors.leftMargin: Metrics.space3
                                    anchors.right: parent.right
                                    anchors.rightMargin: Metrics.space3
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: Metrics.space3

                                    // Scope badge (for release notes).
                                    Rectangle {
                                        Layout.alignment: Qt.AlignVCenter
                                        color: Colors.control
                                        implicitHeight: 22
                                        implicitWidth: Math.max(58, badgeLabel.implicitWidth + Metrics.space2 * 2)
                                        radius: 4
                                        visible: (row.modelData.side ?? "") !== ""

                                        Label {
                                            id: badgeLabel

                                            anchors.centerIn: parent
                                            color: Colors.textMuted
                                            font.family: Typography.mono
                                            font.pixelSize: Typography.small - 1
                                            text: row.modelData.side ?? ""
                                        }
                                    }

                                    Label {
                                        id: line

                                        Layout.fillWidth: true
                                        text: row.modelData.text
                                        wrapMode: Text.Wrap
                                    }

                                    Keycap {
                                        Layout.alignment: Qt.AlignVCenter
                                        text: row.modelData.keys ?? ""
                                        visible: text !== ""
                                    }
                                }

                                MouseArea {
                                    id: rowMouse

                                    acceptedButtons: Qt.NoButton
                                    anchors.fill: parent
                                    hoverEnabled: true
                                }
                            }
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
