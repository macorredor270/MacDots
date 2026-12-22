import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// How the others see the user. It is saved on its own a moment after typing.
ColumnLayout {
    id: root

    function save(): void {
        saving.stop();
        Macd.set("nick", nick.text.slice(0, 16));
        Macd.set("frase", phrase.text.slice(0, 80));
    }

    spacing: Metrics.space2

    Component.onCompleted: {
        nick.text = Macd.settings.nick;
        phrase.text = Macd.settings.frase;
        saving.stop();
    }
    Component.onDestruction: {
        if (saving.running)
            save();
    }

    Timer {
        id: saving

        interval: 1200

        onTriggered: root.save()
    }

    Field {
        id: nick

        Layout.fillWidth: true
        placeholder: I18n.tr("chat.nick")

        onAccepted: root.save()
        onTextChanged: saving.restart()
    }

    Field {
        id: phrase

        Layout.fillWidth: true
        placeholder: I18n.tr("chat.phrase")

        onAccepted: root.save()
        onTextChanged: saving.restart()
    }

    TextButton {
        Layout.fillWidth: true
        text: I18n.tr("chat.photo")

        onClicked: Windows.choosePhoto()
    }
}
