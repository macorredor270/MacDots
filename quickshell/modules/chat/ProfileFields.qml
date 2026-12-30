import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

// How the others see the user. It is saved on its own a moment after typing.
ColumnLayout {
    id: root

    readonly property string savedNick: Macd.settings.nick ?? ""
    readonly property string savedPhrase: Macd.settings.frase ?? ""

    function save(): void {
        saving.stop();
        Macd.set("nick", nick.text.slice(0, 16));
        Macd.set("frase", phrase.text.slice(0, 80));
    }

    spacing: Metrics.space2

    Component.onCompleted: {
        nick.text = savedNick;
        phrase.text = savedPhrase;
        saving.stop();
    }
    Component.onDestruction: {
        if (saving.running)
            save();
    }
    onSavedNickChanged: {
        if (!saving.running && nick.text !== savedNick) {
            nick.text = savedNick;
            saving.stop();
        }
    }
    onSavedPhraseChanged: {
        if (!saving.running && phrase.text !== savedPhrase) {
            phrase.text = savedPhrase;
            saving.stop();
        }
    }

    Timer {
        id: saving

        interval: 1200

        onTriggered: root.save()
    }

    Field {
        id: nick

        Layout.fillWidth: true
        maximumLength: 16
        placeholder: I18n.tr("chat.nick")

        onAccepted: root.save()
        onTextChanged: saving.restart()
    }

    Field {
        id: phrase

        Layout.fillWidth: true
        maximumLength: 80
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
