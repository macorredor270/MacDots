import QtQuick
import qs.services
import qs.theme

Pill {
    id: root

    readonly property var metrics: Macd.metrics
    readonly property int memoryPercent: metrics ? metrics.memory_used / metrics.memory_total * 100 : 0

    popover: "system"
    visible: metrics !== null || Battery.present

    Stat {
        color: Colors.level(root.metrics?.cpu_percent ?? 0, 80, 95)
        icon: "cpu"
        widest: "100%"
        text: `${root.metrics?.cpu_percent ?? 0}%`
        visible: root.metrics !== null && (Macd.settings.showCpu ?? true)
    }

    Stat {
        color: Colors.level(root.metrics?.temperature ?? 0, 75, 85)
        icon: "temp"
        widest: "100°"
        text: `${root.metrics?.temperature ?? 0}°`
        visible: (root.metrics?.temperature ?? null) !== null && (Macd.settings.showTemp ?? true)
    }

    Stat {
        color: Colors.level(root.memoryPercent, 80, 92)
        icon: "mem"
        widest: "100%"
        text: `${root.memoryPercent}%`
        visible: root.metrics !== null && (Macd.settings.showMem ?? true)
    }

    Stat {
        color: Battery.charging ? Colors.text : Colors.level(100 - Battery.percent, 75, 85)
        icon: "bat"
        widest: "100%+"
        text: `${Battery.percent}%${Battery.charging ? "+" : ""}`
        visible: Battery.present
    }
}
