import QtQuick
import qs.services
import qs.widgets

// Saved on its own a moment after typing.
SettingRow {
    id: root

    required property string key
    required property int limit

    function save(): void {
        saving.stop();
        Macd.set(key, field.text.slice(0, limit));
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
        id: field

        implicitWidth: 260

        Component.onCompleted: {
            text = Macd.settings[root.key] ?? "";
            saving.stop();
        }
        onAccepted: root.save()
        onTextChanged: saving.restart()
    }
}
