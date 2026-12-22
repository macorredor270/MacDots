import QtQuick
import Quickshell.Services.UPower
import qs.services
import qs.theme

Pill {
    id: root

    readonly property var metrics: Macd.metrics
    readonly property int memoryPercent: metrics ? metrics.memory_used / metrics.memory_total * 100 : 0
    readonly property UPowerDevice battery: UPower.displayDevice
    readonly property bool hasBattery: battery.ready && battery.isLaptopBattery
    readonly property bool charging: battery.state === UPowerDeviceState.Charging || battery.state === UPowerDeviceState.FullyCharged
    readonly property int batteryPercent: Math.round(battery.percentage * 100)

    popover: "system"
    visible: metrics !== null || hasBattery

    Stat {
        color: Colors.level(root.metrics?.cpu_percent ?? 0, 80, 95)
        icon: "cpu"
        text: `${root.metrics?.cpu_percent ?? 0}%`
        visible: root.metrics !== null && (Macd.settings.showCpu ?? true)
    }

    Stat {
        color: Colors.level(root.metrics?.temperature ?? 0, 75, 85)
        icon: "temp"
        text: `${root.metrics?.temperature ?? 0}°`
        visible: (root.metrics?.temperature ?? null) !== null && (Macd.settings.showTemp ?? true)
    }

    Stat {
        color: Colors.level(root.memoryPercent, 80, 92)
        icon: "mem"
        text: `${root.memoryPercent}%`
        visible: root.metrics !== null && (Macd.settings.showMem ?? true)
    }

    Stat {
        color: root.charging ? Colors.text : Colors.level(100 - root.batteryPercent, 75, 85)
        icon: "bat"
        text: `${root.batteryPercent}%${root.charging ? "+" : ""}`
        visible: root.hasBattery
    }
}
