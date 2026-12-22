pragma Singleton
import QtQuick

QtObject {
    property bool reduced
    readonly property int fast: reduced ? 0 : 100
    readonly property int normal: reduced ? 0 : 180
    // Starts at once and settles softly.
    readonly property int easing: Easing.OutQuint
}
