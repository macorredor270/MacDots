import QtQuick.Layouts
import qs.services
import qs.widgets

Page {
    about: I18n.tr("setup.keyboard.about")
    title: I18n.tr("setup.keyboard")

    Group {
        KeyboardRow {}
    }

    Field {
        Layout.fillWidth: true
        placeholder: I18n.tr("setup.keyboard.try")

        onCancelled: Windows.close()
    }
}
