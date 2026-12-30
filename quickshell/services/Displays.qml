pragma Singleton
import QtQuick
import Quickshell

// A change of mode or scale goes back on its own: the screen may have gone black.
Singleton {
    id: root

    // How the screen was before a change that nobody has confirmed yet.
    property var previous: null
    property bool awaitingApply
    property int secondsLeft
    readonly property int minSize: 320
    readonly property int maxSize: 16384
    readonly property var monitors: Macd.monitors

    function find(name: string): var {
        return (monitors ?? []).find(monitor => monitor.name === name) ?? null;
    }

    // `1920x1080` or `1920x1080@60` as a mode, or nothing. Without Hz, the most that size is known to have.
    function parse(text: string, modes: var): string {
        const [, rawW, rawH, rate] = text.trim().match(/^(\d+)\s*[x×]\s*(\d+)(?:\s*@\s*(\d+(?:[.,]\d+)?))?$/i) ?? [];
        const width = Number(rawW);
        const height = Number(rawH);
        if (!Number.isFinite(width) || !Number.isFinite(height) || width < minSize || width > maxSize || height < minSize || height > maxSize)
            return "";
        const prefix = `${width}x${height}@`;
        const known = (modes ?? []).filter(mode => typeof mode === "string" && mode.startsWith(prefix)).map(mode => Number(mode.split("@")[1])).filter(Number.isFinite);
        const hertz = rate ? Number(rate.replace(",", ".")) : (known.length ? Math.max(...known) : 60);
        return Number.isFinite(hertz) && hertz >= 1 && hertz <= 1000 ? `${width}x${height}@${hertz.toFixed(2)}` : "";
    }

    function change(name: string, mode: string, scale: real): void {
        if (!previous || previous.name !== name)
            previous = find(name);
        awaitingApply = true;
        secondsLeft = 15;
        apply(name, mode, scale);
    }

    function keep(): void {
        if (!previous)
            return;
        const name = previous.name;
        previous = null;
        awaitingApply = false;
        Macd.send("save_monitor", {
            name
        });
    }

    function revert(): void {
        if (!previous)
            return;
        const old = previous;
        previous = null;
        awaitingApply = false;
        apply(old.name, old.mode, old.scale);
    }

    function reset(): void {
        previous = null;
        awaitingApply = false;
        Macd.send("reset_monitors", {});
    }

    function apply(name: string, mode: string, scale: real): void {
        Macd.send("set_monitor", {
            name,
            mode,
            scale
        });
    }

    onMonitorsChanged: {
        if (!previous)
            return;
        const now = find(previous.name);
        if (!now) {
            previous = null;
            awaitingApply = false;
            return;
        }
        const changed = now.mode !== previous.mode || now.scale !== previous.scale;
        if (changed) {
            awaitingApply = false;
        } else if (!awaitingApply) {
            // Back to where it was: nothing to ask.
            previous = null;
        }
    }

    Timer {
        interval: 1000
        repeat: true
        running: root.previous !== null

        onTriggered: {
            root.secondsLeft--;
            if (root.secondsLeft <= 0)
                root.revert();
        }
    }
}
