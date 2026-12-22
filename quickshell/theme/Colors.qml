pragma Singleton
import QtQuick

QtObject {
    readonly property color surface: "#f0101014"
    readonly property color card: "#fa101014"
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
    readonly property color action: "#ededed"
    readonly property color actionText: "#0a0a0a"

    readonly property color accent: "#5aa9e6"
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
