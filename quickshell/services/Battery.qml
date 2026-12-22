pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Services.UPower
import qs.utils

Singleton {
    id: root

    readonly property UPowerDevice device: UPower.displayDevice
    readonly property bool present: device.ready && device.isLaptopBattery
    readonly property bool charging: device.state === UPowerDeviceState.Charging || device.state === UPowerDeviceState.FullyCharged
    readonly property int percent: Math.round(device.percentage * 100)
    // Lowest level already warned about since the last charge.
    property int warned

    function check(): void {
        if (!present || charging || percent > 20) {
            warned = 0;
            return;
        }
        const level = Units.batteryLevel(percent, warned);
        if (!level)
            return;
        warned = level;
        Quickshell.execDetached(["notify-send", "-a", "MacDots", "-u", level <= 10 ? "critical" : "normal", I18n.tr("battery.low"), I18n.tr("battery.low.body", percent)]);
    }

    onChargingChanged: check()
    onPercentChanged: check()
    onPresentChanged: check()
}
