import QtQuick
import QtQuick.Layouts
import Quickshell
import qs.modules.settings
import qs.services
import qs.theme
import qs.utils

Page {
    about: I18n.tr("setup.hello.about")
    title: I18n.tr("setup.hello")

    Image {
        Layout.alignment: Qt.AlignHCenter
        Layout.topMargin: Metrics.space4 * 5
        source: Units.address(Quickshell.shellPath("../assets/mac-logo.png"))
        sourceSize.height: 160
    }
}
