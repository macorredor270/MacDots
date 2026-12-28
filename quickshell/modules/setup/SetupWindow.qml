pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

// The first time: every change is made at once, so that leaving on any page loses nothing.
LazyLoader {
    active: Windows.current === "setup" || Windows.previous === "setup"

    HeaderWindow {
        id: window

        readonly property var steps: ["Hello", "Network", "Look", "Security", "Done"]
        readonly property int step: Windows.setupStep
        readonly property bool last: step === steps.length - 1

        function next(): void {
            if (last)
                leave();
            else
                Windows.setupStep++;
        }

        preferred: Qt.size(640, 560)
        subtitle: `${step + 1} / ${steps.length}`
        title: I18n.tr("setup.title")

        onVisibleChanged: {
            if (!visible) {
                Windows.setupStep = 0;
                Windows.close();
            }
        }

        FocusScope {
            anchors.fill: parent
            focus: true

            Keys.onReturnPressed: window.next()

            Flickable {
                id: scroll

                boundsBehavior: Flickable.StopAtBounds
                clip: true
                contentHeight: page.height + page.y * 2

                anchors {
                    bottom: line.top
                    left: parent.left
                    right: parent.right
                    top: parent.top
                }

                Loader {
                    id: page

                    source: Qt.resolvedUrl(`${window.steps[window.step]}Step.qml`)
                    width: scroll.width - x * 2
                    x: Metrics.space4 * 2
                    y: Metrics.space6

                    onSourceChanged: {
                        scroll.contentY = 0;
                        parent.forceActiveFocus();
                    }
                }
            }

            ScrollMark {
                view: scroll
            }

            Separator {
                id: line

                anchors.bottom: buttons.top
                anchors.bottomMargin: Metrics.space3
                width: parent.width
            }

            RowLayout {
                id: buttons

                spacing: Metrics.space2

                anchors {
                    bottom: parent.bottom
                    left: parent.left
                    margins: Metrics.space3
                    right: parent.right
                }

                TextButton {
                    text: I18n.tr(window.step ? "setup.back" : "setup.skip.all")

                    onClicked: {
                        if (window.step)
                            Windows.setupStep--;
                        else
                            window.leave();
                    }
                }

                Item {
                    Layout.fillWidth: true
                }

                TextButton {
                    primary: true
                    text: I18n.tr(window.last ? "setup.finish" : "setup.next")

                    onClicked: window.next()
                }
            }
        }
    }
}
