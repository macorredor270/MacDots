import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

RowLayout {
    id: root

    required property string name
    property string icon: "vol"
    property int percent
    property bool muted

    signal moved(percent: real)
    signal toggled

    Layout.fillWidth: true
    spacing: Metrics.space2

    IconButton {
        active: !root.muted
        icon: root.icon
        label: I18n.tr("audio.mute")
        opacity: root.muted ? 0.4 : 1

        onClicked: root.toggled()
    }

    Label {
        Layout.preferredWidth: 150
        text: root.name
        visible: text !== ""
    }

    Slider {
        Layout.fillWidth: true
        label: root.name || I18n.tr("audio.volume")
        value: root.percent
        wheel: false

        onMoved: value => root.moved(value)
    }

    Label {
        Layout.preferredWidth: 38
        color: root.muted ? Colors.textMuted : Colors.text
        font.family: Typography.mono
        font.pixelSize: Typography.small
        horizontalAlignment: Text.AlignRight
        text: `${root.percent}%`
    }
}
