import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.services
import qs.theme
import qs.widgets

Step {
    about: I18n.tr("setup.done.about")
    title: I18n.tr("setup.done")

    Avatar {
        Layout.alignment: Qt.AlignHCenter
        name: Quickshell.env("USER") ?? ""
        size: 96
        source: Macd.face
    }

    ColumnLayout {
        Layout.alignment: Qt.AlignHCenter
        Layout.fillWidth: false
        Layout.preferredWidth: Metrics.sceneWidth / 2
        spacing: Metrics.space3

        TextButton {
            Layout.fillWidth: true
            Layout.preferredHeight: Metrics.sceneButton
            primary: true
            radius: Metrics.radiusMenu
            text: I18n.tr("setup.tour")

            onClicked: Windows.show("tour")
        }

        TextButton {
            Layout.fillWidth: true
            Layout.preferredHeight: Metrics.sceneButton
            radius: Metrics.radiusMenu
            text: I18n.tr("setup.finish")

            onClicked: Windows.close()
        }
    }
}
