pragma Singleton
import QtQuick

QtObject {
    // The only colour of the wallpaper: switches that are on, what is chosen and the keyboard focus. `Macd` sets it.
    property color accent: text
    property color accentText: window

    Behavior on accent {
        ColorAnimation {
            duration: Motion.normal
        }
    }

    readonly property color window: "#0e0e0f"
    // Side columns and window headers.
    readonly property color sidebar: "#141415"
    // Menus, dialogs and notifications.
    readonly property color raised: "#141415"

    // The messages of the others and the own ones.
    readonly property color theirs: "#1b1b1d"
    readonly property color mine: "#2d2d31"

    readonly property color line: "#14ffffff"
    readonly property color outline: "#40ffffff"
    readonly property color control: "#14ffffff"
    readonly property color hover: "#0fffffff"
    readonly property color pressed: "#21ffffff"
    readonly property color track: "#2effffff"
    readonly property color scrim: "#99000000"
    // Over what the compositor blurs.
    readonly property color veil: "#73000000"

    readonly property color text: "#ededed"
    readonly property color textMuted: "#a1a1a6"
    // The faintest that can still be read, 4.6:1 on a window.
    readonly property color textFaint: "#7d7d82"
    readonly property color link: "#8ab4f8"
    // Behind the code inside a sentence, which cannot be transparent.
    readonly property color code: "#2c2c2e"

    readonly property color positive: "#46a758"
    readonly property color warning: "#f5a623"
    readonly property color critical: "#ff6166"
    // The same in small text over a picture, and behind white text.
    readonly property color criticalText: "#ff8a8e"
    readonly property color danger: "#c4373d"
    // The bar that marks where one types; the terminal has it a step darker.
    readonly property color cursor: "#d0d0d4"

    // Colour of a value that is worse the higher it gets.
    function level(value: real, warningAt: real, criticalAt: real): color {
        if (value >= criticalAt)
            return critical;
        return value >= warningAt ? warning : text;
    }
}
