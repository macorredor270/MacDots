import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.modules.settings
import qs.services
import qs.theme
import qs.widgets

Page {
    about: I18n.tr("setup.photo.about")
    title: I18n.tr("setup.photo")

    ColumnLayout {
        Layout.alignment: Qt.AlignHCenter
        Layout.topMargin: Metrics.space4 * 3
        spacing: Metrics.space4

        Avatar {
            Layout.alignment: Qt.AlignHCenter
            name: Quickshell.env("USER") ?? ""
            size: 128
            source: Macd.face
        }

        TextButton {
            Layout.alignment: Qt.AlignHCenter
            text: I18n.tr(Macd.face ? "lock.face.change" : "lock.face.choose")

            onClicked: Windows.choosePhoto()
        }
    }
}
