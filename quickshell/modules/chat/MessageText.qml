pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// The blocks of a message. All its text can be selected.
ColumnLayout {
    id: root

    required property var blocks
    required property int most

    spacing: 0

    Repeater {
        model: root.blocks

        RowLayout {
            id: row

            required property int index
            required property var modelData
            readonly property int room: Math.max(0, root.most - modelData.quote * 11 - modelData.indent * 20)

            Layout.fillWidth: true
            spacing: Metrics.space2

            Repeater {
                model: row.modelData.quote

                Rectangle {
                    Layout.fillHeight: true
                    Layout.preferredWidth: 3
                    color: Colors.outline
                }
            }

            Label {
                Layout.alignment: Qt.AlignTop
                Layout.leftMargin: (row.modelData.indent - 1) * 20
                Layout.preferredWidth: 14
                Layout.topMargin: 3
                color: Colors.textMuted
                elide: Text.ElideNone
                font.features: Typography.tabular
                horizontalAlignment: Text.AlignRight
                text: row.modelData.marker
                visible: row.modelData.indent > 0
            }

            Loader {
                Layout.bottomMargin: 3
                Layout.fillWidth: row.modelData.kind === "rule"
                // As wide as it needs, and from there on it wraps; also when the room changes.
                Layout.preferredWidth: Math.min(Math.ceil(item?.implicitWidth ?? 0), row.room)
                Layout.topMargin: 3
                sourceComponent: ({
                        code,
                        rule,
                        table,
                        text: paragraph
                    })[row.modelData.kind]
            }

            Component {
                id: paragraph

                RichLine {
                    readonly property int level: row.modelData.heading

                    font.pixelSize: level ? Math.max(Typography.body, 21 - level * 2) : Typography.body
                    font.weight: level ? Font.DemiBold : Font.Normal
                    html: row.modelData.html
                }
            }

            Component {
                id: code

                Rectangle {
                    border.color: Colors.line
                    color: Colors.control
                    implicitHeight: header.height + source.height + Metrics.space2 * 2
                    implicitWidth: Math.min(row.room, Math.max(180, source.implicitWidth + Metrics.space3 * 2))
                    radius: Metrics.radiusControl

                    RowLayout {
                        id: header

                        anchors.left: parent.left
                        anchors.leftMargin: Metrics.space3
                        anchors.right: parent.right
                        anchors.rightMargin: Metrics.space1

                        Label {
                            Layout.fillWidth: true
                            color: Colors.textMuted
                            font.family: Typography.mono
                            font.pixelSize: Typography.small
                            text: row.modelData.language
                        }

                        IconButton {
                            icon: "copy"
                            label: I18n.tr("chat.copy.code")

                            onClicked: Quickshell.clipboardText = row.modelData.text
                        }
                    }

                    // Long lines are not cut: they move sideways.
                    Flickable {
                        anchors.left: parent.left
                        anchors.margins: Metrics.space3
                        anchors.right: parent.right
                        anchors.top: header.bottom
                        boundsBehavior: Flickable.StopAtBounds
                        clip: true
                        contentWidth: source.implicitWidth
                        flickableDirection: Flickable.HorizontalFlick
                        height: source.height
                        interactive: contentWidth > width

                        anchors.topMargin: 0

                        TextEdit {
                            id: source

                            color: Colors.text
                            font.family: Typography.mono
                            font.pixelSize: Typography.small
                            readOnly: true
                            selectByMouse: true
                            selectionColor: Colors.accent
                            text: row.modelData.text
                            textFormat: TextEdit.PlainText
                        }
                    }
                }
            }

            Component {
                id: table

                Flickable {
                    boundsBehavior: Flickable.StopAtBounds
                    clip: true
                    contentWidth: grid.implicitWidth
                    flickableDirection: Flickable.HorizontalFlick
                    implicitHeight: grid.implicitHeight
                    implicitWidth: Math.min(row.room, grid.implicitWidth)
                    interactive: contentWidth > width

                    GridLayout {
                        id: grid

                        columnSpacing: 0
                        columns: Math.max(1, row.modelData.rows?.[0]?.length ?? 1)
                        rowSpacing: 0

                        Repeater {
                            model: [].concat(...(row.modelData.rows ?? []))

                            Rectangle {
                                id: cell

                                required property int index
                                required property string modelData

                                Layout.fillHeight: true
                                Layout.fillWidth: true
                                border.color: Colors.line
                                color: index < grid.columns ? Colors.control : "transparent"
                                implicitHeight: value.implicitHeight + Metrics.space1 * 2
                                implicitWidth: Math.min(Math.ceil(value.implicitWidth), 260) + Metrics.space2 * 2

                                RichLine {
                                    id: value

                                    anchors.centerIn: parent
                                    font.weight: cell.index < grid.columns ? Font.DemiBold : Font.Normal
                                    html: cell.modelData
                                    width: Math.max(0, parent.width - Metrics.space2 * 2)
                                }
                            }
                        }
                    }
                }
            }

            Component {
                id: rule

                Separator {
                    implicitWidth: 120
                }
            }
        }
    }
}
