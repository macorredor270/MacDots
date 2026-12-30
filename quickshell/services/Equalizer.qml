pragma Singleton
import QtQuick
import Quickshell

// What `macd` says about the equalizer, and the drag in progress.
Singleton {
    id: root

    readonly property var limits: ({
            "gain": 12,
            "step": 0.5
        })
    readonly property var frequencies: [60, 95, 250, 1000, 3200, 10000]
    readonly property var profiles: ["musical", "flat", "bass", "voice", "game", "custom"]
    readonly property var state: Macd.equalizer
    readonly property bool on: state?.on ?? false
    readonly property string profile: state?.profile ?? ""
    readonly property var curve: state?.curve ?? []
    property var gains: [0, 0, 0, 0, 0, 0]

    function setGain(band: int, gain: real): void {
        if (band < 0 || band >= gains.length)
            return;
        const rounded = Math.round(Math.max(-limits.gain, Math.min(limits.gain, gain)) * 10) / 10;
        if (gains[band] === rounded)
            return;
        gains = gains.map((old, index) => index === band ? rounded : old);
        keep.restart();
        if (!live.running)
            live.start();
    }

    function cancelPending(): void {
        live.stop();
        keep.stop();
    }

    onStateChanged: {
        // Late answers must not move the band being dragged, unless a profile change replaced it.
        if (state && (!keep.running || state.profile !== "custom")) {
            if (state.profile !== "custom")
                cancelPending();
            gains = state.gains;
        }
    }

    // A drag moves many times a second: this is enough for the ear.
    Timer {
        id: live

        interval: 40

        onTriggered: Macd.send("set_equalizer_gains", {
            gains: root.gains,
            keep: false
        })
    }

    Timer {
        id: keep

        interval: 400

        onTriggered: Macd.send("set_equalizer_gains", {
            gains: root.gains,
            keep: true
        })
    }
}
