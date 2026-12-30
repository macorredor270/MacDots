import QtQuick
import Quickshell
import qs.services
import qs.theme

// The day and the time of the lock screen, with the letter chosen for it.
Column {
    id: root

    required property int size
    readonly property string family: Macd.settings.lockFont ?? Typography.family
    readonly property bool own: family === Typography.family

    SystemClock {
        id: clock

        enabled: root.visible
        precision: SystemClock.Minutes
    }

    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        font.pixelSize: Typography.lockDate
        font.weight: Font.DemiBold
        height: 32
        text: clock.date.toLocaleDateString(Qt.locale(Macd.language), I18n.tr("date.long"))
    }

    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        font.family: root.own ? Typography.display : root.family
        font.features: ({})
        font.letterSpacing: root.own ? -0.03 * root.size : 0
        font.pixelSize: root.size
        font.weight: Macd.settings.lockClockWeight ?? Font.DemiBold
        height: root.size
        // The spacing also goes after the last digit.
        rightPadding: -font.letterSpacing
        text: Qt.formatTime(clock.date, Macd.settings.clock24h ?? true ? "HH:mm" : "h:mm")
    }
}
