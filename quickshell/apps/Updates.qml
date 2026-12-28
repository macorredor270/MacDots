//@ pragma AppId dev.macorredor.MacDots.Updates
import QtQuick
import Quickshell
import qs.modules.updater

ShellRoot {
    // The update replaces these very files.
    Component.onCompleted: Quickshell.watchFiles = false

    UpdatesWindow {}
}
