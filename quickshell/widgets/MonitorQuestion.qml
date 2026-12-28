import qs.services

// After changing a screen. Without an answer, it goes back.
Group {
    visible: Displays.previous !== null

    SettingRow {
        about: `${Displays.secondsLeft} s`
        title: I18n.tr("displays.ask")

        TextButton {
            text: I18n.tr("displays.revert")

            onClicked: Displays.revert()
        }

        TextButton {
            primary: true
            text: I18n.tr("displays.keep")

            onClicked: Displays.keep()
        }
    }
}
