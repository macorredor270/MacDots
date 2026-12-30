pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// One thing at a time: what there is, how it goes or how it ended.
AppWindow {
    id: root

    readonly property var progress: Updates.progress
    readonly property bool failed: progress?.failed ?? false
    // While it runs, all the steps; afterwards, only those that did not go well.
    readonly property var steps: (progress?.steps ?? []).filter(step => Updates.running || step.notes.length || step.state === "failed")
    readonly property bool retry: failed || !progress && Macd.updates?.reachable === false && !Updates.pending
    readonly property bool pending: Updates.pending > 0 || (Macd.updates?.unfinished ?? false)
    property bool logging

    function detail(): string {
        if (Updates.running)
            return I18n.tr("updates.background");
        if (Updates.restarting)
            return I18n.tr("updates.restarting");
        if (Updates.totals)
            return I18n.tr("updates.totals", Updates.totals.ok, Updates.totals.warnings, Updates.totals.failures);
        return !progress && Macd.updates?.unfinished ? I18n.tr("updates.unfinished.about") : "";
    }

    function act(): void {
        if (progress && !failed)
            leave();
        else if (failed || pending)
            Updates.start();
        else
            Updates.check();
    }

    appId: "dev.macorredor.MacDots.Updates"
    busy: Updates.running || Updates.restarting
    preferred: Qt.size(480, 560)
    title: I18n.tr("updates.title")

    Component.onCompleted: Updates.check()

    // The new version opens its news by itself; anything else would go unnoticed.
    onProgressChanged: {
        if (progress && !Updates.running && !visible && !progress.changed)
            Quickshell.execDetached(["notify-send", "-a", "MacDots", "-i", "software-update-available", "--", Updates.headline, detail()]);
    }

    // The line under the header is the progress.
    Rectangle {
        color: root.failed ? Colors.critical : Colors.text
        height: 2
        visible: Updates.running || root.failed
        width: parent.width * Updates.percent / 100

        Behavior on width {
            NumberAnimation {
                duration: Motion.normal
                easing.type: Motion.easing
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Metrics.space6
        spacing: 0

        Icon {
            // Its drawing has air at the sides: this lines it up with the text.
            Layout.leftMargin: -6
            name: "mac"
            size: 40
        }

        Label {
            Layout.fillWidth: true
            Layout.topMargin: Metrics.space4
            font.pixelSize: Typography.page
            font.weight: Font.DemiBold
            text: Updates.headline
            wrapMode: Text.Wrap
        }

        RowLayout {
            Layout.topMargin: Metrics.space1
            spacing: Metrics.space3

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                text: root.detail()
                wrapMode: Text.Wrap
            }

            Label {
                Layout.alignment: Qt.AlignTop
                color: Colors.textMuted
                text: Units.duration(Updates.elapsed)
                visible: root.progress !== null
            }
        }

        SettingRow {
            Layout.topMargin: Metrics.space6
            title: "MacDots"
            visible: !root.progress

            Label {
                color: Colors.textMuted
                font.family: Typography.mono
                text: Updates.latest ? `${Macd.updates.current} → ${Updates.latest}` : Macd.updates?.current ?? ""
            }
        }

        SettingRow {
            title: I18n.tr("updates.waiting")
            visible: !root.progress

            Label {
                color: Colors.textMuted
                text: Macd.updates ? Updates.packages : ""
            }
        }

        ListView {
            id: list

            property bool follow: true

            Layout.fillHeight: true
            Layout.fillWidth: true
            Layout.topMargin: Metrics.space4
            boundsBehavior: Flickable.StopAtBounds
            clip: true

            delegate: root.logging ? line : step
            model: ScriptModel {
                values: root.logging ? Updates.log : root.steps

                onValuesChanged: {
                    if (list.follow)
                        Qt.callLater(list.positionViewAtEnd);
                }
            }

            onContentYChanged: {
                if (moving || dragging)
                    follow = atYEnd;
            }
            onCountChanged: {
                if (follow)
                    Qt.callLater(positionViewAtEnd);
            }
            onMovementEnded: follow = atYEnd

            ScrollMark {
                view: list
            }
        }

        RowLayout {
            Layout.topMargin: Metrics.space4
            spacing: Metrics.space2

            TextButton {
                text: I18n.tr(root.logging ? "updates.steps" : "updates.log")
                visible: Updates.log.length > 0

                onClicked: root.logging = !root.logging
            }

            IconButton {
                icon: "copy"
                label: I18n.tr("updates.copy")
                visible: root.logging

                onClicked: Quickshell.clipboardText = Updates.log.join("\n")
            }

            Item {
                Layout.fillWidth: true
            }

            TextButton {
                enabled: !Updates.checking
                focus: true
                primary: root.failed || root.pending && !root.progress
                text: I18n.tr(root.retry ? "updates.retry" : root.progress ? "common.close" : root.pending ? "updates.start" : "updates.check")
                visible: !Updates.running

                onClicked: root.act()
            }
        }
    }

    Component {
        id: step

        StepRow {
            width: ListView.view?.width ?? 0
        }
    }

    Component {
        id: line

        Label {
            required property string modelData

            color: Colors.textMuted
            font.family: Typography.mono
            font.pixelSize: Typography.small
            text: modelData
            width: Math.max(0, (ListView.view?.width ?? 0) - Metrics.space3)
            wrapMode: Text.WrapAnywhere
        }
    }
}
