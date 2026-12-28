import QtQuick
import qs.theme

// Marks the chosen one of a row or a column. One end arrives before the other, so it stretches on the way.
Rectangle {
    id: root

    property bool vertical
    // Where the chosen one starts and how long it is, along the row; `across` is the other side.
    required property real place
    required property real extent
    required property real across
    property real shift
    // The first time it is just there.
    property bool settled

    property real quick: place
    property real slow: place
    property real reach: extent
    readonly property real start: Math.min(quick, slow)
    readonly property real span: reach + Math.abs(quick - slow)

    color: Colors.control
    height: vertical ? span : across
    radius: Metrics.radiusControl
    width: vertical ? across : span
    x: vertical ? shift : start
    y: vertical ? start : shift

    Component.onCompleted: Qt.callLater(() => settled = true)

    Behavior on quick {
        enabled: root.settled

        Glide {
            duration: Math.round(Motion.glide * 0.6)
        }
    }

    Behavior on slow {
        enabled: root.settled

        Glide {}
    }

    Behavior on reach {
        enabled: root.settled

        Glide {}
    }
}
