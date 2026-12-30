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
    // Reactive wall-clock timestamp so timer displays update without rebuilding `timers` 10x/sec.
    property real now: Date.now()
    property int minuteStamp: Math.floor(Date.now() / 60000)

    property bool stopwatchRunning: false
    property real stopwatchElapsedMs: 0
    property real stopwatchStartedAt: 0
    property var laps: []

    property var alarms: []
    property int nextAlarmId: 1
    property var ringingAlarm: null
    property int chimeCount: 0
    property bool loaded: false
    property bool pendingSave: false

    readonly property bool hasRunningTimers: timers.some(item => item.running && !item.finished)
    readonly property bool highFrequency: stopwatchRunning && Popovers.current === "calendar" && activeTab === "stopwatch"

    readonly property var runningTimer: {
        let best = null;
        let bestLeft = Infinity;
        for (const item of timers) {
            if (!item.running || item.finished)
                continue;
            const left = Math.max(0, item.endAt - now);
            if (!best || left < bestLeft) {
                best = item;
                bestLeft = left;
            }
        }
        return best;
    }
    readonly property var ringingTimer: timers.find(item => item.finished) ?? null
    readonly property bool ringing: ringingTimer !== null || ringingAlarm !== null
    readonly property string nextAlarmText: {
        const _tick = minuteStamp;
        const enabled = alarms.filter(item => item.enabled);
        if (enabled.length === 0)
            return "";
        const current = new Date(_tick * 60000);
        const nowMinutes = current.getHours() * 60 + current.getMinutes();
        const today = (current.getDay() + 6) % 7;
        let best = null;
        let bestDelta = Infinity;
        for (const item of enabled) {
            const target = item.hour * 60 + item.minute;
            const repeats = item.days && item.days.length > 0;
            let delta = Infinity;
            if (!repeats) {
                delta = target - nowMinutes;
                if (delta <= 0)
                    delta += 1440;
            } else {
                for (let offset = 0; offset < 7; offset++) {
                    if (!item.days.includes((today + offset) % 7))
                        continue;
                    const candidate = offset * 1440 + (target - nowMinutes);
                    if (candidate > 0 && candidate < delta)
                        delta = candidate;
                }
                if (delta === Infinity)
                    delta = 7 * 1440 + (target - nowMinutes);
            }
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
            return formatDuration(remainingOf(runningTimer), false);
        if (stopwatchRunning || stopwatchElapsedMs > 0)
            return formatDuration(stopwatchRunning ? Math.max(0, now - stopwatchStartedAt) : stopwatchElapsedMs, false);
        return nextAlarmText;
    }

    function remainingOf(item: var): real {
        if (!item)
            return 0;
        if (item.finished)
            return 0;
        return item.running ? Math.max(0, item.endAt - now) : item.remainingMs;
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
        Quickshell.execDetached(["notify-send", "-u", "critical", "-a", "MacDots", "--", title, body]);
    }

    function startTimer(seconds: int, label: string): void {
        if (seconds <= 0 || timers.length >= 20)
            return;
        const clampedSeconds = Math.min(86400, seconds);
        const totalMs = clampedSeconds * 1000;
        const id = nextTimerId++;
        const current = Date.now();
        now = current;
        timers = [
            {
                id: id,
                label: String(label ?? "").trim().slice(0, 80),
                totalMs: totalMs,
                remainingMs: totalMs,
                running: true,
                endAt: current + totalMs,
                finished: false
            },
            ...timers];
    }

    function toggleTimer(id: int): void {
        const current = Date.now();
        now = current;
        timers = timers.map(item => {
            if (item.id !== id)
                return item;
            if (item.finished)
                return Object.assign({}, item, {
                    remainingMs: item.totalMs,
                    running: true,
                    endAt: current + item.totalMs,
                    finished: false
                });
            if (item.running)
                return Object.assign({}, item, {
                    remainingMs: Math.max(0, item.endAt - current),
                    running: false
                });
            return Object.assign({}, item, {
                running: true,
                endAt: current + item.remainingMs
            });
        });
    }

    function addMinute(id: int): void {
        const current = Date.now();
        now = current;
        timers = timers.map(item => {
            if (item.id !== id)
                return item;
            const extra = 60000;
            const remaining = item.finished ? extra : (item.running ? Math.max(0, item.endAt - current) + extra : item.remainingMs + extra);
            return Object.assign({}, item, {
                totalMs: Math.max(item.totalMs, remaining),
                remainingMs: remaining,
                endAt: item.running || item.finished ? current + remaining : item.endAt,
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
        const current = Date.now();
        now = current;
        if (stopwatchRunning) {
            stopwatchElapsedMs = current - stopwatchStartedAt;
            stopwatchRunning = false;
        } else {
            stopwatchStartedAt = current - stopwatchElapsedMs;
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
        const cleanDays = Array.isArray(days) ? [...new Set(days.map(Number).filter(d => Number.isInteger(d) && d >= 0 && d <= 6))].sort() : [];
        alarms = [...alarms,
            {
                id: id,
                hour: h,
                minute: m,
                label: String(label ?? "").trim().slice(0, 80),
                enabled: true,
                days: cleanDays,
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
        ringingAlarm = null;
        if (!ringingTimer)
            chimeCount = 0;
        startTimer(300, label);
    }

    function saveAlarms(): void {
        if (!loaded) {
            pendingSave = true;
            return;
        }
        storage.setText(JSON.stringify({
            alarms: alarms
        }, null, 2));
    }

    function tick(): void {
        const current = Date.now();
        now = current;
        if (stopwatchRunning)
            stopwatchElapsedMs = current - stopwatchStartedAt;

        const finishedList = [];
        for (const item of timers) {
            if (item.running && !item.finished && item.endAt <= current)
                finishedList.push(item);
        }
        if (finishedList.length === 0)
            return;
        const finishedIds = new Set(finishedList.map(item => item.id));
        timers = timers.map(item => finishedIds.has(item.id) ? Object.assign({}, item, {
                remainingMs: 0,
                running: false,
                finished: true
            }) : item);
        activeTab = "timer";
        for (const done of finishedList)
            notify(I18n.tr("clock.timer.done"), done.label || formatDuration(done.totalMs, false));
    }

    function checkAlarms(): void {
        const current = new Date();
        minuteStamp = Math.floor(current.getTime() / 60000);
        const hour = current.getHours();
        const minute = current.getMinutes();
        // Monday = 0 .. Sunday = 6
        const weekday = (current.getDay() + 6) % 7;
        const fireKey = `${current.getFullYear()}-${current.getMonth()}-${current.getDate()}-${hour}-${minute}`;

        const firedList = [];
        let mutated = false;
        const updated = alarms.map(item => {
            if (!item.enabled || item.hour !== hour || item.minute !== minute || item.lastFiredKey === fireKey)
                return item;
            const repeats = item.days && item.days.length > 0;
            if (repeats && !item.days.includes(weekday))
                return item;
            firedList.push(item);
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
        if (firedList.length > 0) {
            activeTab = "alarms";
            for (const fired of firedList) {
                const time = formatTime(fired.hour, fired.minute);
                ringingAlarm = {
                    id: fired.id,
                    label: fired.label,
                    time: time
                };
                notify(fired.label || I18n.tr("clock.alarms.ringing"), time);
            }
        }
    }

    // 100ms only when tenths are visibly displayed (open stopwatch tab); 1000ms otherwise.
    Timer {
        interval: root.highFrequency ? 100 : 1000
        repeat: true
        running: root.stopwatchRunning || root.hasRunningTimers

        onTriggered: root.tick()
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

        onLoadFailed: {
            root.loaded = true;
            if (root.pendingSave) {
                root.pendingSave = false;
                root.saveAlarms();
            }
        }
        onLoaded: {
            try {
                const parsed = JSON.parse(text() || "{}");
                if (Array.isArray(parsed.alarms)) {
                    let maxId = 0;
                    const loadedAlarms = parsed.alarms.map(item => {
                        const id = Number(item.id) || ++maxId;
                        if (id > maxId)
                            maxId = id;
                        const h = Math.max(0, Math.min(23, Math.floor(Number(item.hour) || 0)));
                        const m = Math.max(0, Math.min(59, Math.floor(Number(item.minute) || 0)));
                        const days = Array.isArray(item.days) ? [...new Set(item.days.map(Number).filter(d => Number.isInteger(d) && d >= 0 && d <= 6))].sort() : [];
                        return {
                            id: id,
                            hour: h,
                            minute: m,
                            label: String(item.label ?? "").slice(0, 80),
                            enabled: Boolean(item.enabled),
                            days: days,
                            lastFiredKey: String(item.lastFiredKey ?? "")
                        };
                    });
                    if (root.alarms.length > 0) {
                        for (const added of root.alarms) {
                            added.id = ++maxId;
                            loadedAlarms.push(added);
                        }
                        loadedAlarms.sort((a, b) => (a.hour * 60 + a.minute) - (b.hour * 60 + b.minute));
                    }
                    root.alarms = loadedAlarms;
                    root.nextAlarmId = maxId + 1;
                }
            } catch (error) {
                if (!root.pendingSave)
                    root.alarms = [];
            }
            root.loaded = true;
            if (root.pendingSave) {
                root.pendingSave = false;
                root.saveAlarms();
            }
        }
    }
}
