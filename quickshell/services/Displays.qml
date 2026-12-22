pragma Singleton
import QtQuick
import Quickshell

// A change of mode or scale goes back on its own: the screen may have gone black.
Singleton {
    id: root

    // How the screen was before a change that nobody has confirmed yet.
    property var previous: null
    property int secondsLeft
    readonly property int minSize: 320
    readonly property int maxSize: 16384
    readonly property var monitors: Macd.monitors

    function find(name: string): var {
        return monitors.find(monitor => monitor.name === name) ?? null;
    }

    // `1920x1080` or `1920x1080@60` as a mode, or nothing. Without Hz, the most that size is known to have.
    function parse(text: string, modes: var): string {
        const [, width, height, rate] = text.trim().match(/^(\d+)\s*[x×]\s*(\d+)(?:\s*@\s*(\d+(?:[.,]\d+)?))?$/i) ?? [];
        if (![width, height].every(size => size >= minSize && size <= maxSize))
            return "";
        const known = modes.filter(mode => mode.startsWith(`${width}x${height}@`)).map(mode => Number(mode.split("@")[1]));
        const hertz = rate ? Number(rate.replace(",", ".")) : Math.max(...known, known.length ? 0 : 60);
        return hertz >= 1 && hertz <= 1000 ? `${Number(width)}x${Number(height)}@${hertz.toFixed(2)}` : "";
    }

    function change(name: string, mode: string, scale: real): void {
        previous = previous ?? find(name);
        secondsLeft = 15;
        apply(name, mode, scale);
    }

    function keep(): void {
        Macd.send("save_monitor", {
            name: previous.name
        });
        previous = null;
    }

    function revert(): void {
        apply(previous.name, previous.mode, previous.scale);
        previous = null;
    }

    function apply(name: string, mode: string, scale: real): void {
        Macd.send("set_monitor", {
            name,
            mode,
            scale
        });
    }

    onMonitorsChanged: {
        const now = previous && find(previous.name);
        // Refused, or back to where it was: nothing to ask.
        if (now && now.mode === previous.mode && now.scale === previous.scale)
            previous = null;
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
