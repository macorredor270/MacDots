import QtQuick
import Quickshell
import qs.services

// Tells once that there is a new version, or that an update was left halfway.
Scope {
    id: root

    readonly property var news: Macd.updates
    property string told
    property bool first: true

    function tell(title: string, body: string): void {
        if (!Macd.settings.dnd)
            Quickshell.execDetached(["notify-send", "-a", "MacDots", "-i", "software-update-available", title, body]);
    }

    onNewsChanged: {
        if (!news)
            return;
        if (first && news.unfinished && !Updates.running)
            tell(I18n.tr("updates.unfinished"), I18n.tr("updates.unfinished.about"));
        first = false;
        if (news.latest && news.latest !== told) {
            told = news.latest;
            tell(I18n.tr("updates.outdated"), I18n.tr("updates.outdated.about", news.latest));
        }
    }

    // The start of the session has enough to do.
    Timer {
        interval: 90 * 1000
        running: true

        onTriggered: Macd.send("get_updates", {})
    }

    Timer {
        interval: 30 * 60 * 1000
        repeat: true
        running: true

        onTriggered: {
            if (!Updates.running)
                Macd.send("get_updates", {});
        }
    }
}
