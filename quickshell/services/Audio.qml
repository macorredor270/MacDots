pragma Singleton
import Quickshell
import Quickshell.Services.Pipewire
import qs.utils

Singleton {
    id: root

    readonly property PwNode sink: Pipewire.defaultAudioSink
    // Quickshell gives no `audio` to some virtual devices.
    readonly property bool ready: (sink?.ready && sink.audio) ? true : false
    readonly property bool muted: sink?.audio?.muted ?? false
    readonly property int percent: Units.volumeToPercent(sink?.audio?.volume ?? 0)

    readonly property PwNode source: Pipewire.defaultAudioSource
    readonly property bool micReady: (source?.ready && source.audio) ? true : false
    readonly property bool micMuted: source?.audio?.muted ?? false
    readonly property int micPercent: Units.volumeToPercent(source?.audio?.volume ?? 0)

    // The equalizer puts itself in the way: it is neither an output to choose nor an application.
    readonly property var nodes: Pipewire.nodes.values.filter(node => node.audio && !node.name.startsWith("mac_eq"))
    readonly property var devices: nodes.filter(node => !node.isStream)
    readonly property var sinks: devices.filter(node => node.isSink)
    readonly property var sources: devices.filter(node => !node.isSink)
    // Applications that are playing something.
    readonly property var streams: nodes.filter(node => node.isStream && node.isSink)

    // Those that are using the microphone.
    readonly property var listeners: [...new Set(Pipewire.linkGroups.values.filter(link => link.source === source && link.target?.isStream).map(link => link.target.properties?.["application.name"] || nameOf(link.target)).filter(Boolean))]

    function nameOf(node: PwNode): string {
        return node ? (node.description || node.nickname || node.name || "") : "";
    }

    function setPercent(value: real): void {
        if (!ready)
            return;
        sink.audio.muted = false;
        sink.audio.volume = Units.percentToVolume(Math.max(0, Math.min(100, value)));
    }

    function setMicPercent(value: real): void {
        if (!micReady)
            return;
        source.audio.muted = false;
        source.audio.volume = Units.percentToVolume(Math.max(0, Math.min(100, value)));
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
        objects: {
            const set = new Set();
            if (root.sink)
                set.add(root.sink);
            if (root.source)
                set.add(root.source);
            for (const link of Pipewire.linkGroups.values) {
                if (link.source === root.source && link.target?.isStream)
                    set.add(link.target);
            }
            return [...set];
        }
    }
}
