pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// The first time: one thing per page, and all of them can be skipped.
LazyLoader {
    active: Windows.current === "setup"

    Modal {
        id: window

        readonly property var steps: ["Hello", "Language", "Keyboard", "Network", "Photo", "Look", "Security", "Done"]
        readonly property int step: Windows.setupStep
        readonly property bool last: step === steps.length - 1

        function finish(): void {
            Windows.setupStep = 0;
            Windows.close();
        }

        closesOutside: false
        preferredHeight: 560
        preferredWidth: 760

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Metrics.space4 * 1.5
            spacing: Metrics.space4

            Flickable {
                id: scroll

                Layout.fillHeight: true
                Layout.fillWidth: true
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                contentHeight: page.height

                Loader {
                    id: page

                    source: Qt.resolvedUrl(`${window.steps[window.step]}Step.qml`)
                    width: scroll.width

                    onSourceChanged: scroll.contentY = 0
                }
            }

            RowLayout {
                spacing: Metrics.space2

                Row {
                    Layout.fillWidth: true
                    spacing: Metrics.space2

                    Repeater {
                        model: window.steps

                        Rectangle {
                            required property int index

                            color: index === window.step ? Colors.text : Colors.track
                            height: 6
                            radius: 3
                            width: index === window.step ? 18 : 6
                        }
                    }
                }

                TextButton {
                    text: I18n.tr("setup.skip.all")
                    visible: window.step === 0

                    onClicked: window.finish()
                }

                TextButton {
                    text: I18n.tr("setup.back")
                    visible: window.step > 0

                    onClicked: Windows.setupStep--
                }

                TextButton {
                    text: I18n.tr("setup.skip")
                    visible: window.step > 0 && !window.last

                    onClicked: Windows.setupStep++
                }

                TextButton {
                    primary: true
                    text: I18n.tr(window.last ? "setup.finish" : "setup.next")

                    onClicked: {
                        if (window.last)
                            window.finish();
                        else
                            Windows.setupStep++;
                    }
                }
            }
        }
    }
}
