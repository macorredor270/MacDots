pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

// Native timers, stopwatch and persistent alarms backing the centre bar clock.
Singleton {
    id: root

    property string activeTab: "calendar"
    property var timers: []
    property int nextTimerId: 1

    property bool stopwatchRunning: false
    property real stopwatchElapsedMs: 0
    property real stopwatchStartedAt: 0
    property var laps: []

    property var alarms: []
    property int nextAlarmId: 1
    property var ringingAlarm: null
    property int chimeCount: 0
    property bool loaded: false

    readonly property var runningTimer: {
        let best = null;
        for (const item of timers) {
            if (item.running && !item.finished && (!best || item.remainingMs < best.remainingMs))
                best = item;
        }
        return best;
    }
    readonly property var ringingTimer: timers.find(item => item.finished) ?? null
    readonly property bool ringing: ringingTimer !== null || ringingAlarm !== null
    readonly property string nextAlarmText: {
        const enabled = alarms.filter(item => item.enabled);
        if (enabled.length === 0)
            return "";
        const now = new Date();
        const nowMinutes = now.getHours() * 60 + now.getMinutes();
        let best = null;
        let bestDelta = 100000;
        for (const item of enabled) {
            const target = item.hour * 60 + item.minute;
            let delta = target - nowMinutes;
            if (delta <= 0)
                delta += 1440;
            if (delta < bestDelta) {
                bestDelta = delta;
                best = item;
            }
        }
        return best ? formatTime(best.hour, best.minute) : "";
    }
    readonly property string barMode: {
        if (ringing)
            return "ringing";
        if (runningTimer)
            return "timer";
        if (stopwatchRunning || stopwatchElapsedMs > 0)
            return "stopwatch";
        if (nextAlarmText !== "")
            return "alarm";
        return "";
    }
    readonly property string barText: {
        if (ringingTimer)
            return ringingTimer.label || I18n.tr("clock.timer.done");
        if (ringingAlarm)
            return ringingAlarm.label || ringingAlarm.time;
        if (runningTimer)
            return formatDuration(runningTimer.remainingMs, false);
        if (stopwatchRunning || stopwatchElapsedMs > 0)
            return formatDuration(stopwatchElapsedMs, false);
        return nextAlarmText;
    }

    function pad2(value: int): string {
        return value < 10 ? `0${value}` : String(value);
    }

    function formatTime(hour: int, minute: int): string {
        return `${pad2(hour)}:${pad2(minute)}`;
    }

    function formatDuration(ms: real, showTenths: bool): string {
        const safe = Math.max(0, ms);
        const totalTenths = showTenths ? Math.floor(safe / 100) : Math.ceil(safe / 1000) * 10;
        const totalSeconds = Math.floor(totalTenths / 10);
        const tenths = totalTenths % 10;
        const hours = Math.floor(totalSeconds / 3600);
        const minutes = Math.floor((totalSeconds % 3600) / 60);
        const seconds = totalSeconds % 60;
        const base = hours > 0 ? `${hours}:${pad2(minutes)}:${pad2(seconds)}` : `${pad2(minutes)}:${pad2(seconds)}`;
        return showTenths ? `${base}.${tenths}` : base;
    }

    function playChime(): void {
        Quickshell.execDetached(["pw-play", "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga"]);
    }

    function notify(title: string, body: string): void {
        chimeCount = 1;
        playChime();
        Quickshell.execDetached(["notify-send", "-u", "critical", "-a", "MacDots", title, body]);
    }

    function startTimer(seconds: int, label: string): void {
        if (seconds <= 0)
            return;
        const totalMs = seconds * 1000;
        const id = nextTimerId++;
        timers = [
            {
                id: id,
                label: label.trim(),
                totalMs: totalMs,
                remainingMs: totalMs,
                running: true,
                endAt: Date.now() + totalMs,
                finished: false
            },
            ...timers];
    }

    function toggleTimer(id: int): void {
        const now = Date.now();
        timers = timers.map(item => {
            if (item.id !== id)
                return item;
            if (item.finished)
                return Object.assign({}, item, {
                    remainingMs: item.totalMs,
                    running: true,
                    endAt: now + item.totalMs,
                    finished: false
                });
            if (item.running)
                return Object.assign({}, item, {
                    remainingMs: Math.max(0, item.endAt - now),
                    running: false
                });
            return Object.assign({}, item, {
                running: true,
                endAt: now + item.remainingMs
            });
        });
    }

    function addMinute(id: int): void {
        const now = Date.now();
        timers = timers.map(item => {
            if (item.id !== id)
                return item;
            const extra = 60000;
            const remaining = item.finished ? extra : (item.running ? Math.max(0, item.endAt - now) + extra : item.remainingMs + extra);
            return Object.assign({}, item, {
                totalMs: Math.max(item.totalMs, remaining),
                remainingMs: remaining,
                endAt: item.running || item.finished ? now + remaining : item.endAt,
                running: item.finished ? true : item.running,
                finished: false
            });
        });
    }

    function resetTimer(id: int): void {
        timers = timers.map(item => item.id === id ? Object.assign({}, item, {
                remainingMs: item.totalMs,
                running: false,
                finished: false
            }) : item);
    }

    function removeTimer(id: int): void {
        timers = timers.filter(item => item.id !== id);
    }

    function toggleStopwatch(): void {
        const now = Date.now();
        if (stopwatchRunning) {
            stopwatchElapsedMs = now - stopwatchStartedAt;
            stopwatchRunning = false;
        } else {
            stopwatchStartedAt = now - stopwatchElapsedMs;
            stopwatchRunning = true;
        }
    }

    function lapStopwatch(): void {
        const total = stopwatchRunning ? Date.now() - stopwatchStartedAt : stopwatchElapsedMs;
        if (total <= 0)
            return;
        const previous = laps.length > 0 ? laps[0].totalMs : 0;
        laps = [
            {
                number: laps.length + 1,
                splitMs: Math.max(0, total - previous),
                totalMs: total
            },
            ...laps];
    }

    function resetStopwatch(): void {
        stopwatchRunning = false;
        stopwatchElapsedMs = 0;
        stopwatchStartedAt = 0;
        laps = [];
    }

    function addAlarm(hour: int, minute: int, label: string, days: var): void {
        const h = ((hour % 24) + 24) % 24;
        const m = ((minute % 60) + 60) % 60;
        const id = nextAlarmId++;
        alarms = [...alarms,
            {
                id: id,
                hour: h,
                minute: m,
                label: label.trim(),
                enabled: true,
                days: days ? [...days].sort() : [],
                lastFiredKey: ""
            }
        ].sort((a, b) => (a.hour * 60 + a.minute) - (b.hour * 60 + b.minute));
        saveAlarms();
    }

    function toggleAlarm(id: int): void {
        alarms = alarms.map(item => item.id === id ? Object.assign({}, item, {
                enabled: !item.enabled,
                lastFiredKey: ""
            }) : item);
        saveAlarms();
    }

    function removeAlarm(id: int): void {
        alarms = alarms.filter(item => item.id !== id);
        if (ringingAlarm && ringingAlarm.id === id)
            ringingAlarm = null;
        saveAlarms();
    }

    function dismissRinging(): void {
        if (ringingTimer)
            timers = timers.map(item => item.finished ? Object.assign({}, item, {
                    finished: false,
                    remainingMs: item.totalMs,
                    running: false
                }) : item);
        ringingAlarm = null;
        chimeCount = 0;
    }

    function snoozeAlarm(): void {
        const label = ringingAlarm?.label || I18n.tr("clock.alarms.ringing");
        dismissRinging();
        startTimer(300, label);
    }

    function saveAlarms(): void {
        if (!loaded)
            return;
        storage.setText(JSON.stringify({
            alarms: alarms
        }, null, 2));
    }

    function tickFast(): void {
        const now = Date.now();
        if (stopwatchRunning)
            stopwatchElapsedMs = now - stopwatchStartedAt;

        let changed = false;
        let finishedNow = null;
        const updated = timers.map(item => {
            if (!item.running || item.finished)
                return item;
            changed = true;
            const left = item.endAt - now;
            if (left <= 0) {
                const done = Object.assign({}, item, {
                    remainingMs: 0,
                    running: false,
                    finished: true
                });
                finishedNow = done;
                return done;
            }
            return Object.assign({}, item, {
                remainingMs: left
            });
        });
        if (changed)
            timers = updated;
        if (finishedNow) {
            activeTab = "timer";
            notify(I18n.tr("clock.timer.done"), finishedNow.label || formatDuration(finishedNow.totalMs, false));
        }
    }

    function checkAlarms(): void {
        const now = new Date();
        const hour = now.getHours();
        const minute = now.getMinutes();
        // Monday = 0 .. Sunday = 6
        const weekday = (now.getDay() + 6) % 7;
        const fireKey = `${now.getFullYear()}-${now.getMonth()}-${now.getDate()}-${hour}-${minute}`;

        let fired = null;
        let mutated = false;
        const updated = alarms.map(item => {
            if (!item.enabled || item.hour !== hour || item.minute !== minute || item.lastFiredKey === fireKey)
                return item;
            const repeats = item.days && item.days.length > 0;
            if (repeats && !item.days.includes(weekday))
                return item;
            fired = item;
            mutated = true;
            return Object.assign({}, item, {
                enabled: repeats ? true : false,
                lastFiredKey: fireKey
            });
        });
        if (mutated) {
            alarms = updated;
            saveAlarms();
        }
        if (fired) {
            const time = formatTime(fired.hour, fired.minute);
            ringingAlarm = {
                id: fired.id,
                label: fired.label,
                time: time
            };
            activeTab = "alarms";
            notify(fired.label || I18n.tr("clock.alarms.ringing"), time);
        }
    }

    // Only ticks while a stopwatch or timer is running.
    Timer {
        interval: 100
        repeat: true
        running: root.stopwatchRunning || root.timers.some(item => item.running)

        onTriggered: root.tickFast()
    }

    // Only ticks while at least one alarm is enabled.
    Timer {
        interval: 5000
        repeat: true
        running: root.alarms.some(item => item.enabled)

        onTriggered: root.checkAlarms()
    }

    // Repeats a gentle alert chime up to 6 times while ringing.
    Timer {
        interval: 4000
        repeat: true
        running: root.ringing && root.chimeCount > 0 && root.chimeCount < 6

        onTriggered: {
            root.chimeCount += 1;
            root.playChime();
        }
    }

    FileView {
        id: storage

        path: `${Quickshell.env("XDG_CONFIG_HOME") || `${Quickshell.env("HOME")}/.config`}/macdots/clock.json`
        printErrors: false

        onLoadFailed: root.loaded = true
        onLoaded: {
            try {
                const parsed = JSON.parse(text() || "{}");
                if (Array.isArray(parsed.alarms)) {
                    let maxId = 0;
                    root.alarms = parsed.alarms.map(item => {
                        const id = Number(item.id) || ++maxId;
                        if (id > maxId)
                            maxId = id;
                        return {
                            id: id,
                            hour: Number(item.hour) || 0,
                            minute: Number(item.minute) || 0,
                            label: String(item.label ?? ""),
                            enabled: Boolean(item.enabled),
                            days: Array.isArray(item.days) ? item.days.map(Number) : [],
                            lastFiredKey: String(item.lastFiredKey ?? "")
                        };
                    });
                    root.nextAlarmId = maxId + 1;
                }
            } catch (error) {
                root.alarms = [];
            }
            root.loaded = true;
        }
    }
}
