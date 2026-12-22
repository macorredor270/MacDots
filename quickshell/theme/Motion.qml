pragma Singleton
import QtQuick

QtObject {
    readonly property int fast: 90
    readonly property int normal: 160
    readonly property int easing: Easing.OutCubic
}
