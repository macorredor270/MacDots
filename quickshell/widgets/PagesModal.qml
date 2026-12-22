pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme

// Large window with its pages in a column on the left.
Modal {
    id: root

    default property alias footer: foot.data
    required property string title
    // `{ title, pages: [{ id, icon }] }`; the name of a page is the text `prefix.id`.
    required property var groups
    required property string prefix
    required property string page
    required property url source

    signal chosen(page: string)

    RowLayout {
        anchors.fill: parent
        spacing: 0

        ColumnLayout {
            Layout.fillHeight: true
            Layout.margins: Metrics.space3
            Layout.maximumWidth: 230
            Layout.minimumWidth: 230
            spacing: Metrics.space1

            Label {
                Layout.bottomMargin: Metrics.space2
                Layout.leftMargin: Metrics.space2
                Layout.topMargin: Metrics.space2
                font.pixelSize: Typography.title
                font.weight: Font.DemiBold
                text: root.title
            }

            // On a low screen they do not all fit.
            Flickable {
                Layout.fillHeight: true
                Layout.fillWidth: true
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                contentHeight: pages.height

                ColumnLayout {
                    id: pages

                    spacing: Metrics.space1
                    width: parent.width

                    Repeater {
                        model: root.groups

                        ColumnLayout {
                            id: group

                            required property var modelData

                            spacing: 2

                            Label {
                                Layout.leftMargin: Metrics.space2
                                Layout.topMargin: Metrics.space2
                                color: Colors.textFaint
                                font.pixelSize: Typography.caption
                                text: group.modelData.title ? I18n.tr(group.modelData.title) : ""
                                visible: text !== ""
                            }

                            Repeater {
                                model: group.modelData.pages

                                ListRow {
                                    required property var modelData

                                    Layout.fillWidth: true
                                    icon: modelData.icon
                                    selected: root.page === modelData.id
                                    text: I18n.tr(`${root.prefix}.${modelData.id}`)

                                    onClicked: root.chosen(modelData.id)
                                }
                            }
                        }
                    }
                }
            }

            Separator {
                Layout.fillWidth: true
            }

            ColumnLayout {
                id: foot

                spacing: 2
            }
        }

        Rectangle {
            Layout.fillHeight: true
            Layout.preferredWidth: 1
            color: Colors.border
        }

        Flickable {
            id: scroll

            Layout.fillHeight: true
            Layout.fillWidth: true
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            contentHeight: content.height + Metrics.space4 * 3

            Loader {
                id: content

                source: root.source
                width: scroll.width - x * 2
                x: Metrics.space4 * 1.5
                y: Metrics.space4 * 1.5

                onSourceChanged: scroll.contentY = 0
            }
        }
    }

    IconButton {
        anchors.margins: Metrics.space2
        anchors.right: parent.right
        anchors.top: parent.top
        icon: "close"
        label: I18n.tr("common.close")

        onClicked: Windows.close()
    }
}
