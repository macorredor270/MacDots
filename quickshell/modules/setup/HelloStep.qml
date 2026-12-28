import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.utils
import qs.widgets

ColumnLayout {
    spacing: Metrics.space6

    Image {
        // The file has an empty edge: the drawing lines up with the text.
        Layout.leftMargin: -5
        source: Units.address(`${Macd.project}/assets/mac-logo.png`)
        sourceSize.height: 96
    }

    Page {
        about: I18n.tr("setup.hello.about")
        title: I18n.tr("setup.hello")

        Group {
            LanguageRow {}

            KeyboardRow {}
        }

        Field {
            Layout.fillWidth: true
            placeholder: I18n.tr("setup.keyboard.try")
        }
    }
}
