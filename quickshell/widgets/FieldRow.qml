import QtQuick
import qs.services

// Saved on its own a moment after typing.
SettingRow {
    id: root

    required property string key
    required property int limit
    readonly property string savedValue: Macd.settings[root.key] ?? ""

    function save(): void {
        saving.stop();
        Macd.set(key, field.text.slice(0, limit));
    }

    Component.onDestruction: {
        if (saving.running)
            save();
    }
    onSavedValueChanged: {
        if (!saving.running && field.text !== savedValue) {
            field.text = savedValue;
            saving.stop();
        }
    }

    Timer {
        id: saving

        interval: 1200

        onTriggered: root.save()
    }

    Field {
        id: field

        implicitWidth: 260
        maximumLength: root.limit

        Component.onCompleted: {
            text = root.savedValue;
            saving.stop();
        }
        onAccepted: root.save()
        onTextChanged: saving.restart()
    }
}
