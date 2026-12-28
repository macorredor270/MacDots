import QtQuick
import qs.theme

// How everything moves: it leaves at once and lands softly.
NumberAnimation {
    duration: Motion.glide
    easing.type: Motion.easing
}
