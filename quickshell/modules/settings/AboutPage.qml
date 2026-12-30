pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Page {
    id: root

    readonly property string repository: "github.com/macorredor270/MacDots"
    readonly property int maxFailures: 12
    readonly property var system: Macd.system
    readonly property var failures: (system?.failures ?? []).slice(0, maxFailures)

    function open(path: string): void {
        Qt.openUrlExternally(`https://${repository}${path}`);
    }

    // The issue is public, so nothing in it can tell who writes it.
    function anonymous(text: string): string {
        const home = Quickshell.env("HOME");
        const user = Quickshell.env("USER");
        const homeless = home ? text.split(home).join("~") : text;
        if (!user)
            return homeless;
        const safe = user.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        return homeless.replace(new RegExp(`\\b${safe}\\b`, "g"), "user");
    }

    function report(): void {
        if (!system)
            return;
        const body = [`MacDots ${Macd.version} (${system.commit})`, `${system.os}, ${system.kernel}, ${system.compositor}`, "", ...failures.map(failure => `- ${failure}`)].join("\n");
        open(`/issues/new?title=${encodeURIComponent("Installation failures")}&body=${encodeURIComponent(anonymous(body))}`);
    }

    about: I18n.tr("about.text")
    logo: "mac"
    title: "MacDots"

    Component.onCompleted: {
        Macd.send("ping", {});
        Macd.send("get_system", {});
    }

    Group {
        title: I18n.tr("about.failures")
        visible: root.failures.length > 0

        Repeater {
            model: root.failures

            Label {
                required property string modelData

                Layout.bottomMargin: Metrics.space2
                Layout.fillWidth: true
                color: Colors.warning
                text: modelData
                wrapMode: Text.Wrap
            }
        }

        TextButton {
            text: I18n.tr("about.report.failures")

            onClicked: root.report()
        }
    }

    Group {
        ValueRow {
            title: I18n.tr("about.version")
            value: [Macd.version, root.system?.commit].filter(Boolean).join(", ")
        }

        ValueRow {
            title: I18n.tr("about.author")
            value: "macorredor270"
        }

        ValueRow {
            family: Typography.mono
            title: I18n.tr("about.path")
            value: root.system?.project ?? ""
        }

        SettingRow {
            title: I18n.tr("about.repository")

            TextButton {
                text: I18n.tr("about.report")

                onClicked: root.open("/issues/new")
            }

            TextButton {
                text: I18n.tr("about.open")

                onClicked: root.open("")
            }
        }
    }

    Group {
        SettingRow {
            about: I18n.tr("about.start.about")
            title: I18n.tr("about.start")

            Repeater {
                model: [["tour", "tour.title"], ["setup", "setup.title"]]

                TextButton {
                    required property var modelData

                    text: I18n.tr(modelData[1])

                    onClicked: Quickshell.execDetached(["mac", "shell", "call", "windows", "open", modelData[0]])
                }
            }
        }
    }

    Group {
        title: I18n.tr("about.system")

        Repeater {
            model: root.system ? [["about.os", root.system.os], ["Kernel", root.system.kernel], ["about.compositor", root.system.compositor], ["CPU", root.system.processor], ["GPU", root.system.graphics], ["system.memory", Units.size(root.system.memory)]].filter(row => row[1]) : []

            ValueRow {
                required property var modelData

                title: I18n.tr(modelData[0])
                value: modelData[1]
            }
        }
    }
}
