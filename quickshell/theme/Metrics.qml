pragma Singleton
import QtQuick

QtObject {
    readonly property int barHeight: 34
    readonly property int header: 44
    readonly property int row: 44
    readonly property int control: 28
    readonly property int icon: 16
    // From the edge of the screen to everything on the lock screen.
    readonly property int lockMargin: 64

    // Never the same for a control and for what contains it.
    readonly property int radiusControl: 6
    readonly property int radiusMenu: 10
    readonly property int radiusWindow: 12

    readonly property int space1: 4
    readonly property int space2: 8
    readonly property int space3: 12
    readonly property int space4: 16
    readonly property int space6: 24
}
