pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Page {
    id: root

    readonly property string repository: "github.com/macorredor270/MacDots"
    readonly property int maxFailures: 12
    readonly property var system: Macd.system
    readonly property var failures: (system?.failures ?? []).slice(0, maxFailures)

    function open(path: string): void {
        Windows.close();
        Qt.openUrlExternally(`https://${repository}${path}`);
    }

    // The issue is public, so nothing in it can tell who writes it.
    function anonymous(text: string): string {
        const user = Quickshell.env("USER");
        const homeless = text.split(Quickshell.env("HOME")).join("~");
        return user ? homeless.split(user).join("user") : homeless;
    }

    function report(): void {
        const body = [`MacDots ${Macd.version} (${system.commit})`, `${system.os} · ${system.kernel} · ${system.compositor}`, "", ...failures.map(failure => `- ${failure}`)].join("\n");
        open(`/issues/new?title=${encodeURIComponent("Installation failures")}&body=${encodeURIComponent(anonymous(body))}`);
    }

    title: I18n.tr("settings.about")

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

                Layout.fillWidth: true
                color: Colors.warning
                font.pixelSize: Typography.small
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
        SettingRow {
            about: root.system?.commit ?? ""
            title: I18n.tr("about.version")

            Label {
                color: Colors.textMuted
                text: Macd.version
            }

            TextButton {
                text: I18n.tr("updates.open")

                onClicked: Windows.show("updater")
            }
        }

        SettingRow {
            title: I18n.tr("about.author")

            Label {
                color: Colors.textMuted
                text: "macorredor270"
            }
        }

        SettingRow {
            about: root.repository
            title: I18n.tr("about.repository")

            TextButton {
                text: I18n.tr("about.open")

                onClicked: root.open("")
            }
        }

        SettingRow {
            title: I18n.tr("about.path")
            visible: root.system !== null

            Label {
                color: Colors.textMuted
                text: root.system?.project ?? ""
            }
        }
    }

    Group {
        SettingRow {
            title: I18n.tr("about.star.text")

            TextButton {
                text: I18n.tr("about.star")

                onClicked: root.open("")
            }
        }

        SettingRow {
            title: I18n.tr("about.report")

            TextButton {
                text: I18n.tr("common.open")

                onClicked: root.open("/issues/new")
            }
        }
    }
}
