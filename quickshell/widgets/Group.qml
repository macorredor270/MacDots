import QtQuick
import QtQuick.Layouts
import qs.theme

// Rows that go together, under their name.
ColumnLayout {
    id: root

    property alias title: heading.text
    // At the end of the same line.
    property alias note: aside.text

    // How far it still is: the groups of a page come in one after another.
    property real away

    Layout.fillWidth: true
    opacity: 1 - away
    spacing: 0

    transform: Shift {
        down: root.away * Motion.pageSlideY
    }

    Component.onCompleted: {
        if (!Motion.active)
            return;
        away = 1;
        arrival.start();
    }

    SequentialAnimation {
        id: arrival

        PauseAnimation {
            duration: Math.min(6, Array.from(root.parent?.children ?? []).indexOf(root)) * 40
        }

        Glide {
            property: "away"
            target: root
            to: 0
        }
    }

    RowLayout {
        Layout.bottomMargin: Metrics.space2
        spacing: Metrics.space3
        visible: heading.text !== ""

        Label {
            id: heading

            Layout.fillWidth: true
            font.weight: Font.DemiBold
        }

        Label {
            id: aside

            color: Colors.textMuted
            font.pixelSize: Typography.small
            visible: text !== ""
        }
    }
}
