pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Services.Pipewire
import qs.utils

Singleton {
    id: root

    readonly property PwNode sink: Pipewire.defaultAudioSink
    readonly property bool ready: sink?.ready ?? false
    readonly property bool muted: sink?.audio?.muted ?? false
    readonly property int percent: Units.volumeToPercent(sink?.audio?.volume ?? 0)

    readonly property PwNode source: Pipewire.defaultAudioSource
    readonly property bool micReady: source?.ready ?? false
    readonly property bool micMuted: source?.audio?.muted ?? false
    readonly property int micPercent: Units.volumeToPercent(source?.audio?.volume ?? 0)

    function setPercent(value: real): void {
        if (!ready)
            return;
        sink.audio.muted = false;
        sink.audio.volume = Units.percentToVolume(Math.max(0, Math.min(100, value)));
    }

    function step(delta: int): void {
        setPercent(percent + delta);
    }

    function toggleMute(): void {
        if (ready)
            sink.audio.muted = !sink.audio.muted;
    }

    function toggleMic(): void {
        if (micReady)
            source.audio.muted = !source.audio.muted;
    }

    // PipeWire only reports the volume of the nodes being tracked.
    PwObjectTracker {
        objects: [root.sink, root.source]
    }
}
