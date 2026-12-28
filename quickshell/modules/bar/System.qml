import QtQuick
import qs.services
import qs.theme

Pill {
    id: root

    readonly property var metrics: Macd.metrics
    readonly property int memoryPercent: metrics ? metrics.memory_used / metrics.memory_total * 100 : 0

    leftPadding: Metrics.space2
    popover: "system"
    rightPadding: Metrics.space2
    spacing: Metrics.space2 + 2
    tooltip: I18n.tr("system.title")
    // Off by default: the menu opens the same popover.
    visible: Battery.present || metrics !== null && [Macd.settings.showCpu, Macd.settings.showTemp, Macd.settings.showMem].some(Boolean)

    Stat {
        color: Colors.level(root.metrics?.cpu_percent ?? 0, 80, 95)
        icon: "cpu"
        iconOpacity: 0.55
        iconSize: 15
        text: `${root.metrics?.cpu_percent ?? 0}%`
        visible: root.metrics !== null && (Macd.settings.showCpu ?? false)
    }

    Stat {
        color: Colors.level(root.metrics?.temperature ?? 0, 75, 85)
        icon: "temp"
        iconOpacity: 0.55
        iconSize: 15
        text: `${root.metrics?.temperature ?? 0}°`
        visible: (root.metrics?.temperature ?? null) !== null && (Macd.settings.showTemp ?? false)
    }

    Stat {
        color: Colors.level(root.memoryPercent, 80, 92)
        icon: "mem"
        iconOpacity: 0.55
        iconSize: 15
        text: `${root.memoryPercent}%`
        visible: root.metrics !== null && (Macd.settings.showMem ?? false)
    }

    Stat {
        color: Battery.charging ? Colors.text : Colors.level(100 - Battery.percent, 75, 85)
        icon: Battery.charging ? "bat-charging" : "bat"
        iconOpacity: 0.55
        iconSize: 15
        text: `${Battery.percent}%`
        visible: Battery.present
    }
}
