pragma Singleton
import Quickshell
import Quickshell.Services.UPower
import qs.utils

Singleton {
    id: root

    readonly property UPowerDevice device: UPower.displayDevice
    readonly property bool present: Boolean(device?.ready && device?.isLaptopBattery)
    readonly property bool charging: device?.state === UPowerDeviceState.Charging || device?.state === UPowerDeviceState.FullyCharged || device?.state === UPowerDeviceState.PendingCharge
    readonly property int percent: Math.round((device?.percentage ?? 0) * 100)
    // Before the settings, the language of the notice is not known.
    readonly property bool configured: Macd.configured
    // Lowest level already warned about since the last charge.
    property int warned

    function check(): void {
        if (!configured || Macd.app || Quickshell.env("MACDOTS_LOCK"))
            return;
        if (!present || charging || percent > 20) {
            warned = 0;
            return;
        }
        const level = Units.batteryLevel(percent, warned);
        if (!level)
            return;
        warned = level;
        Quickshell.execDetached(["notify-send", "-a", "MacDots", "-u", level <= 10 ? "critical" : "normal", "--", I18n.tr("battery.low"), I18n.tr("battery.low.body", percent)]);
    }

    onChargingChanged: check()
    onPercentChanged: check()
    onPresentChanged: check()
    onConfiguredChanged: check()
}
