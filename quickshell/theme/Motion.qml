pragma Singleton
import QtQuick

QtObject {
    property bool reduced
    readonly property int fast: reduced ? 0 : 70
    readonly property int normal: reduced ? 0 : 110
    readonly property int easing: Easing.OutCubic
}
