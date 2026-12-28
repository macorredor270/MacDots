pragma Singleton
import QtQuick

// Two weights: normal and `Font.DemiBold`.
QtObject {
    readonly property string family: "Inter"
    // The same letter drawn for very large sizes.
    readonly property string display: "Inter Display"
    // Only code, paths and keyboard shortcuts.
    readonly property string mono: "JetBrainsMono Nerd Font"
    readonly property int small: 12
    readonly property int body: 13
    readonly property int title: 15
    readonly property int page: 20
    readonly property int lockDate: 26
    // The first start, which is read from further away.
    readonly property int scene: 40
    readonly property int greeting: 96
    // Digits of equal width: values that change do not move their neighbours.
    readonly property var tabular: ({
            "tnum": 1
        })
}
