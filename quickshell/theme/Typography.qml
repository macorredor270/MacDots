pragma Singleton
import QtQuick

// Two weights: normal and `Font.DemiBold`.
QtObject {
    readonly property string family: "Inter"
    // Only code, paths and keyboard shortcuts.
    readonly property string mono: "JetBrainsMono Nerd Font"
    readonly property int small: 12
    readonly property int body: 13
    readonly property int title: 15
    readonly property int page: 20
    readonly property int lockDate: 18
    // Written straight on the picture, on the start screen.
    readonly property int display: 32
    // Digits of equal width: values that change do not move their neighbours.
    readonly property var tabular: ({
            "tnum": 1
        })
}
