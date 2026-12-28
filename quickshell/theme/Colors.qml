pragma Singleton
import QtQuick

QtObject {
    // From the wallpaper; `Macd` keeps them up to date.
    property color tint: "#101014"
    property color accent: "#5aa9e6"
    property color accentText: "#0a0a0a"
    property bool monochrome: true
    // Almost solid surfaces.
    property bool opaque

    // A new wallpaper takes the colours over instead of switching them.
    Behavior on tint {
        ColorAnimation {
            duration: Motion.reduced ? 0 : 400
        }
    }
    Behavior on accent {
        ColorAnimation {
            duration: Motion.reduced ? 0 : 400
        }
    }

    // Only the wallpaper's hue, at a fixed low saturation: its dark tones mixed in look muddy.
    readonly property color ground: monochrome ? tint : Qt.hsla(accent.hslHue, 0.2, 0.07, 1)
    readonly property color surface: Qt.alpha(ground, opaque ? 0.99 : 0.96)
    readonly property color card: Qt.alpha(ground, opaque ? 1 : 0.98)
    // Menus and notifications: the same with any wallpaper.
    readonly property color raised: "#1c1c1e"
    readonly property color subtle: "#0affffff"
    readonly property color field: "#5c000000"
    readonly property color track: "#1fffffff"
    readonly property color hover: "#12ffffff"
    readonly property color pressed: "#1fffffff"
    readonly property color border: "#17ffffff"
    readonly property color borderStrong: "#38ffffff"
    readonly property color scrim: "#99000000"

    readonly property color text: "#ededed"
    readonly property color textMuted: "#a0a0a6"
    readonly property color textFaint: "#6c6c74"
    readonly property color action: monochrome ? "#ededed" : accent
    readonly property color actionText: monochrome ? "#0a0a0a" : accentText

    readonly property color link: monochrome ? "#8ab4f8" : accent
    // Behind the code inside a sentence, which cannot be transparent.
    readonly property color code: "#2c2c33"

    readonly property color positive: "#46a758"
    readonly property color warning: "#f5a623"
    readonly property color critical: "#ff6166"

    // Colour of a value that is worse the higher it gets.
    function level(value: real, warningAt: real, criticalAt: real): color {
        if (value >= criticalAt)
            return critical;
        return value >= warningAt ? warning : text;
    }
}
