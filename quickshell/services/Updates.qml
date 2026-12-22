pragma Singleton
import QtQuick
import Quickshell

// New versions, and the update while it runs: it goes on with its window closed.
Singleton {
    id: root

    readonly property int maxLog: 400
    // Usual number of parts, for the bar.
    readonly property int expectedSteps: 16
    readonly property var news: Macd.updates
    readonly property var progress: Macd.updateProgress
    readonly property bool running: progress?.running ?? false
    readonly property string latest: news?.latest ?? ""
    readonly property int packages: news?.packages ?? 0
    readonly property int pending: packages + (latest ? 1 : 0)
    readonly property var totals: progress?.totals ?? null
    readonly property bool upToDate: (news?.reachable ?? false) && !pending && !news.unfinished
    readonly property real percent: !progress ? 0 : !running ? 100 : Math.min(95, progress.steps.length / expectedSteps * 100)
    readonly property string headline: {
        if (running)
            return I18n.tr("updates.running");
        if (progress)
            return I18n.tr(progress.failed ? "updates.failed" : totals?.failures ? "updates.faulty" : "updates.done");
        if (checking || !news)
            return I18n.tr("updates.checking");
        if (!news.reachable)
            return I18n.tr("updates.offline");
        return latest ? I18n.tr("updates.available", latest) : I18n.tr("updates.current");
    }
    property bool checking
    property int elapsed
    property var log: []

    function check(): void {
        if (running || checking)
            return;
        checking = true;
        Macd.updateProgress = null;
        Macd.send("get_updates", {});
    }

    function start(): void {
        if (running)
            return;
        log = [];
        elapsed = 0;
        Macd.updateProgress = {
            running: true,
            failed: false,
            changed: false,
            steps: [],
            activity: "",
            totals: null,
            lines: []
        };
        Macd.send("start_update", {});
    }

    onNewsChanged: checking = false
    onProgressChanged: {
        if (!progress)
            return;
        if (progress.lines.length)
            log = [...log, ...progress.lines].slice(-maxLog);
        if (progress.running)
            return;
        Macd.send("get_updates", {});
        // The new version has other files: time to read how it ended, and in.
        if (progress.changed)
            reload.start();
    }

    Timer {
        interval: 1000
        repeat: true
        running: root.running

        onTriggered: root.elapsed++
    }

    Timer {
        id: reload

        interval: 3000

        onTriggered: Quickshell.execDetached(["mac", "shell", "restart"])
    }
}
