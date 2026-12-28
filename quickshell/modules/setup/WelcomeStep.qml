import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// Over the lock screen, a greeting in every language there is, starting with that of the computer.
ColumnLayout {
    id: root

    readonly property int room: Metrics.sceneWide
    property int shown: Math.max(0, I18n.languages.findIndex(language => language.id === Macd.language))

    spacing: 0

    // The time has the upper part of the screen.
    Item {
        Layout.preferredHeight: Metrics.greetingOffset
    }

    Icon {
        Layout.alignment: Qt.AlignHCenter
        name: "mac"
        size: 72
    }

    Label {
        id: greeting

        property real away

        Layout.fillWidth: true
        Layout.preferredHeight: Typography.greeting * 1.5
        Layout.topMargin: Metrics.space4
        elide: Text.ElideNone
        font.family: Typography.display
        font.letterSpacing: -0.02 * Typography.greeting
        font.pixelSize: Typography.greeting
        font.weight: Font.DemiBold
        horizontalAlignment: Text.AlignHCenter
        opacity: 1 - Math.abs(away)
        text: I18n.languages[root.shown].greeting

        transform: Shift {
            down: greeting.away * Motion.pageSlideY
        }

        SequentialAnimation {
            loops: Animation.Infinite
            running: Motion.active

            PauseAnimation {
                duration: Motion.greeting
            }

            Glide {
                easing.type: Easing.InQuad
                property: "away"
                target: greeting
                to: -1
            }

            ScriptAction {
                script: root.shown = (root.shown + 1) % I18n.languages.length
            }

            Glide {
                duration: Motion.scene
                from: 1
                property: "away"
                target: greeting
                to: 0
            }
        }
    }

    Label {
        Layout.fillWidth: true
        font.pixelSize: Typography.title
        horizontalAlignment: Text.AlignHCenter
        opacity: 0.8
        text: I18n.tr("setup.hello")
        wrapMode: Text.Wrap
    }
}
