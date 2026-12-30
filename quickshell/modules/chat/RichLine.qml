import QtQuick
import qs.theme
import qs.widgets

// Rich text that the daemon has already made safe.
TextEdit {
    id: root

    property string html

    color: Colors.text
    font.family: Typography.family
    font.pixelSize: Typography.body
    readOnly: true
    selectByMouse: true
    selectionColor: Colors.accent
    text: `<style>a { color: ${Colors.link}; } code { font-family: '${Typography.mono}'; background-color: ${Colors.code}; }</style>${html}`
    textFormat: TextEdit.RichText
    wrapMode: TextEdit.Wrap

    onLinkActivated: link => {
        if (/^https?:\/\//i.test(link))
            Qt.openUrlExternally(link);
    }

    HoverHandler {
        cursorShape: root.hoveredLink ? Qt.PointingHandCursor : Qt.IBeamCursor
    }

    // Where it really goes.
    Loader {
        active: root.hoveredLink !== ""

        sourceComponent: Tooltip {
            shown: true
            target: root
            text: root.hoveredLink.slice(0, 100)
        }
    }
}
