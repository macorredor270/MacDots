import QtQuick
import qs.services
import qs.theme
import qs.utils
import qs.widgets

// The picture of a person, or the sign of the channel.
Avatar {
    id: root

    required property string uid
    property bool online

    name: uid ? Chat.people[uid]?.nick ?? "?" : "#"
    source: Units.address(Chat.picture(uid))

    Rectangle {
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        border.color: Colors.sidebar
        border.width: 2
        color: Colors.positive
        height: 11
        radius: height / 2
        visible: root.online
        width: height
    }
}
