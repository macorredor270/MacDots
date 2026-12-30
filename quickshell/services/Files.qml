pragma Singleton
import Quickshell
import Quickshell.Io

// The file dialog of the desktop. Our windows cover it, so they hide meanwhile.
Singleton {
    id: root

    readonly property bool choosing: dialog.running
    readonly property var images: ["*.png", "*.jpg", "*.jpeg", "*.webp"]
    property var done: null
    property string pickedPath: ""

    function choose(title: string, patterns: var, chosen: var): void {
        if (dialog.running)
            return;
        pickedPath = "";
        done = chosen;
        const filter = patterns?.length ? [`--file-filter=${I18n.tr("files.images")} | ${patterns.join(" ")}`] : [];
        dialog.command = ["zenity", "--file-selection", `--title=${title}`, ...filter];
        dialog.running = true;
    }

    Process {
        id: dialog

        stdout: StdioCollector {
            // Nothing when it is cancelled.
            onStreamFinished: root.pickedPath = text.replace(/\n$/, "")
        }

        onExited: (code, status) => {
            const callback = root.done;
            const path = root.pickedPath;
            root.done = null;
            root.pickedPath = "";
            if (code === 0 && path && typeof callback === "function")
                callback(path);
        }
    }
}
