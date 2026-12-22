pragma Singleton
import QtQuick

QtObject {
    property bool reduced
    readonly property int fast: reduced ? 0 : 90
    readonly property int normal: reduced ? 0 : 160
    readonly property int easing: Easing.OutCubic
}
