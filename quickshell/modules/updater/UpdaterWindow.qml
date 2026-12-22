pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

LazyLoader {
    active: Windows.current === "updater"

    Modal {
        id: window

        property bool logging
        readonly property var steps: Updates.progress?.steps ?? []

        function detail(): string {
            if (Updates.running)
                return Updates.progress.activity || I18n.tr("updates.downloading");
            if (Updates.progress?.changed)
                return I18n.tr("updates.restarting");
            if (Updates.totals)
                return I18n.tr("updates.totals", Updates.totals.ok, Updates.totals.warnings, Updates.totals.failures);
            if (Updates.news?.unfinished)
                return I18n.tr("updates.unfinished.about");
            if (Updates.upToDate)
                return I18n.tr("updates.current.about");
            return Updates.packages ? I18n.tr("updates.packages", Updates.packages) : I18n.tr("updates.about");
        }

        preferredHeight: 600
        preferredWidth: 820

        Component.onCompleted: {
            if (!Updates.progress)
                Updates.check();
        }

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Metrics.space4 * 1.5
            spacing: Metrics.space4

            ColumnLayout {
                Layout.rightMargin: Metrics.space4 * 2
                spacing: 2

                Label {
                    Layout.fillWidth: true
                    color: Updates.progress?.failed ? Colors.critical : Colors.text
                    font.pixelSize: Typography.title + 2
                    font.weight: Font.DemiBold
                    text: Updates.headline
                }

                Label {
                    Layout.fillWidth: true
                    color: Colors.textMuted
                    font.pixelSize: Typography.small
                    text: window.detail()
                }
            }

            RowLayout {
                spacing: Metrics.space3
                visible: Updates.progress !== null

                Meter {
                    Layout.fillWidth: true
                    fill: Updates.progress?.failed ? Colors.critical : Colors.text
                    percent: Updates.percent
                }

                Label {
                    color: Colors.textMuted
                    font.family: Typography.mono
                    font.pixelSize: Typography.small
                    text: Units.duration(Updates.elapsed)
                }
            }

            RowLayout {
                spacing: Metrics.space2

                TextButton {
                    primary: !window.logging
                    text: I18n.tr("updates.steps")

                    onClicked: window.logging = false
                }

                TextButton {
                    primary: window.logging
                    text: I18n.tr("updates.log")

                    onClicked: window.logging = true
                }

                Item {
                    Layout.fillWidth: true
                }

                TextButton {
                    enabled: Updates.log.length > 0
                    text: I18n.tr("updates.copy")

                    onClicked: Quickshell.clipboardText = Updates.log.join("\n")
                }
            }

            Rectangle {
                Layout.fillHeight: true
                Layout.fillWidth: true
                border.color: Colors.border
                color: Colors.subtle
                radius: Metrics.radius

                Label {
                    anchors.centerIn: parent
                    color: Colors.textFaint
                    horizontalAlignment: Text.AlignHCenter
                    text: I18n.tr("updates.empty")
                    visible: Updates.progress === null
                    width: parent.width - Metrics.space4 * 2
                    wrapMode: Text.Wrap
                }

                ListView {
                    anchors.fill: parent
                    anchors.margins: Metrics.space3
                    boundsBehavior: Flickable.StopAtBounds
                    clip: true
                    model: window.steps
                    spacing: Metrics.space3
                    visible: !window.logging

                    delegate: StepRow {
                        width: ListView.view.width
                    }

                    onCountChanged: positionViewAtEnd()
                }

                ListView {
                    anchors.fill: parent
                    anchors.margins: Metrics.space3
                    boundsBehavior: Flickable.StopAtBounds
                    clip: true
                    model: Updates.log
                    visible: window.logging

                    delegate: Label {
                        required property string modelData

                        color: Colors.textMuted
                        font.family: Typography.mono
                        font.pixelSize: Typography.small
                        text: modelData
                        width: ListView.view.width
                        wrapMode: Text.WrapAnywhere
                    }

                    onModelChanged: Qt.callLater(positionViewAtEnd)
                    onVisibleChanged: positionViewAtEnd()
                }
            }

            RowLayout {
                spacing: Metrics.space2

                Item {
                    Layout.fillWidth: true
                }

                TextButton {
                    enabled: !Updates.running && !Updates.checking
                    text: I18n.tr("updates.check")

                    onClicked: Updates.check()
                }

                TextButton {
                    enabled: !Updates.running
                    primary: true
                    text: I18n.tr("updates.start")
                    visible: !Updates.upToDate

                    onClicked: Updates.start()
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
}
