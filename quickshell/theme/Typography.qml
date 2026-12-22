pragma Singleton
import QtQuick

QtObject {
    readonly property string family: "Inter"
    // Values that change: digits of equal width do not move their neighbours.
    readonly property string mono: "JetBrainsMono Nerd Font"
    readonly property int caption: 11
    readonly property int small: 12
    readonly property int body: 13
    readonly property int title: 15
    readonly property int heading: 18
    readonly property int display: 30
    readonly property var tabular: ({
            "tnum": 1
        })
}
