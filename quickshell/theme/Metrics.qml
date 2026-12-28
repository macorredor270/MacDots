pragma Singleton
import QtQuick

QtObject {
    readonly property int barHeight: 32
    readonly property int header: 44
    readonly property int row: 44
    readonly property int control: 28
    readonly property int icon: 16
    // From the edge of the screen to everything on the lock screen.
    readonly property int lockMargin: 40

    // Where one writes in the chat, and what is beside it.
    readonly property int chatFoot: 64

    // The buttons and the column of the first start.
    readonly property int sceneButton: 40
    readonly property int sceneWidth: 560
    readonly property int sceneWide: 760
    // Under the time, on the first screen of all.
    readonly property int greetingOffset: 300

    // Never the same for a control and for what contains it.
    readonly property int radiusControl: 6
    readonly property int radiusMenu: 10
    readonly property int radiusWindow: 12
    // A message, and its corners against another one of the same person.
    readonly property int radiusBubble: 14
    readonly property int radiusJoint: 5

    readonly property int space1: 4
    readonly property int space2: 8
    readonly property int space3: 12
    readonly property int space4: 16
    readonly property int space6: 24
}
