import QtQuick

// Moves how something is drawn without moving it in its layout.
Translate {
    property real along
    property real down

    x: along
    y: down
}
