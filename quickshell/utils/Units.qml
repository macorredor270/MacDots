pragma Singleton
import QtQuick

QtObject {
    // Below 5 % the curve would be inaudible, so that stretch is linear.
    readonly property real quietest: Math.pow(10, -36 / 60)

    // For the source of an image; a name can have `#` or `?`.
    function address(path: string): string {
        return path ? `file://${path.split("/").map(encodeURIComponent).join("/")}` : "";
    }

    function speed(bytesPerSecond: real): string {
        const units = ["B/s", "KB/s", "MB/s", "GB/s"];
        let value = bytesPerSecond;
        let unit = 0;
        while (value >= 1024 && unit < units.length - 1) {
            value /= 1024;
            unit++;
        }
        return `${value.toFixed(unit === 3 ? 1 : 0)} ${units[unit]}`;
    }

    // Top of a percentage graph: the first round step with room over the highest reading.
    function ceiling(values: var): int {
        let peak = 0;
        for (const value of values ?? []) {
            if (Number.isFinite(value) && value > peak)
                peak = value;
        }
        const high = 1.2 * peak;
        return [10, 20, 50].find(step => high <= step) ?? 100;
    }

    // The same for traffic, which has no limit: a step whose half is a round figure too.
    function speedCeiling(values: var): real {
        let peak = 0;
        for (const value of values ?? []) {
            if (Number.isFinite(value) && value > peak)
                peak = value;
        }
        const high = Math.max(10 * 1024, 1.2 * peak);
        const unit = Math.pow(1024, Math.floor(Math.log2(high) / 10));
        return ([2, 4, 10, 20, 40, 100, 200, 400].find(step => high <= step * unit) ?? 1024) * unit;
    }

    function gigabytes(bytes: real): real {
        return bytes / 1073741824;
    }

    function size(bytes: real): string {
        const units = ["B", "KB", "MB", "GB", "TB"];
        const unit = bytes < 1 ? 0 : Math.min(units.length - 1, Math.floor(Math.log2(bytes) / 10));
        return `${(bytes / Math.pow(1024, unit)).toFixed(unit > 2 ? 1 : 0)} ${units[unit]}`;
    }

    // What PAM says when it locks the account, in any language: "(2 minutes left to unlock)".
    function minutesLocked(message: string): int {
        return Number(message.match(/^\s*[(（]\D*(\d+)\D*[)）]\s*$/)?.[1] ?? 0);
    }

    // The program a startup command is about: `sh -c '…; exec x'` runs x, `wl-paste --watch x` feeds x.
    function program(command: string): string {
        const found = command.match(/--watch (\S+)/) ?? command.match(/^sh -c .*\bexec (\S+)/) ?? command.match(/^(\S+)/);
        return found?.[1].replace(/^['"]+|['"]+$/g, "").split("/").pop() ?? "";
    }

    // 60 -> 60, 3200 -> 3.2k
    function frequency(hertz: real): string {
        return hertz < 1000 ? String(hertz) : `${hertz / 1000}k`;
    }

    // With its sign, and a real minus so that it takes the same width.
    function decibels(value: real): string {
        const text = Math.abs(value).toFixed(1);
        return Number(text) === 0 ? "0.0" : (value > 0 ? "+" : "−") + text;
    }

    // 75 -> 1:15, 3675 -> 1:01:15
    function duration(seconds: real): string {
        const total = Math.max(0, Math.floor(seconds));
        const parts = [Math.floor(total / 60) % 60, total % 60];
        if (total >= 3600)
            parts.unshift(Math.floor(total / 3600));
        return parts.map((part, index) => index === 0 ? String(part) : String(part).padStart(2, "0")).join(":");
    }

    // Lowest level reached when it is time to warn, or 0. `last` is the one already warned about.
    function batteryLevel(percent: int, last: int): int {
        const level = [5, 10, 20].find(level => percent <= level) ?? 0;
        return level && (!last || level < last) ? level : 0;
    }

    // PipeWire volume (0-1) to the percentage people see: 5-100 % covers -36 to 0 dB.
    function volumeToPercent(volume: real): int {
        if (volume <= 0)
            return 0;
        if (volume >= 1)
            return 100;
        if (volume < quietest)
            return Math.max(1, Math.round(volume / quietest * 5));
        return Math.round(100 + 60 * Math.log10(volume) * 95 / 36);
    }

    function percentToVolume(percent: real): real {
        if (percent <= 0)
            return 0;
        if (percent >= 100)
            return 1;
        if (percent < 5)
            return percent / 5 * quietest;
        return Math.pow(10, (percent - 100) * 36 / 95 / 60);
    }
}
