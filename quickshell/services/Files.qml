pragma Singleton
import Quickshell
import Quickshell.Io

// The file dialog of the desktop. Our windows cover it, so they hide meanwhile.
Singleton {
    id: root

    readonly property bool choosing: dialog.running
    readonly property var images: ["*.png", "*.jpg", "*.jpeg", "*.webp"]
    property var done: null

    function choose(title: string, patterns: var, chosen: var): void {
        if (dialog.running)
            return;
        done = chosen;
        const filter = patterns.length ? [`--file-filter=${I18n.tr("files.images")} | ${patterns.join(" ")}`] : [];
        dialog.command = ["zenity", "--file-selection", `--title=${title}`, ...filter];
        dialog.running = true;
    }

    Process {
        id: dialog

        stdout: StdioCollector {
            // Nothing when it is cancelled.
            onStreamFinished: {
                const path = text.replace(/\n$/, "");
                if (path)
                    root.done(path);
            }
        }
    }
}
