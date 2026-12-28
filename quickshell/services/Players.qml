pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Services.Mpris

Singleton {
    id: root

    property MprisPlayer chosen: null
    readonly property var all: Mpris.players.values
    // The one picked by hand; otherwise what is playing or, if nothing is, the first with a track.
    readonly property MprisPlayer current: {
        if (chosen && all.includes(chosen))
            return chosen;
        return all.find(player => player.isPlaying) ?? all.find(player => player.trackTitle) ?? null;
    }
    readonly property string icon: current ? Apps.icon(current.desktopEntry || current.identity) : ""
    readonly property bool inBrowser: current !== null && Apps.isBrowser(current.desktopEntry || current.identity)
}
