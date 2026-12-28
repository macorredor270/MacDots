import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

SettingRow {
    id: root

    property string icon: "vol"
    property int percent
    property bool muted

    signal moved(percent: real)
    signal toggled

    IconButton {
        active: root.muted
        icon: root.icon
        label: `${I18n.tr("audio.mute")}: ${root.title}`
        opacity: root.muted ? 0.4 : 1

        onClicked: root.toggled()
    }

    Slider {
        Layout.preferredWidth: 200
        label: root.title
        value: root.percent
        wheel: false

        onMoved: value => root.moved(value)
    }

    Label {
        Layout.preferredWidth: 56
        color: root.muted ? Colors.textMuted : Colors.text
        horizontalAlignment: Text.AlignRight
        text: `${root.percent} %`
    }
}
