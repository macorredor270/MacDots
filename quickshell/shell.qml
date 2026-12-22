//@ pragma Env QT_QUICK_BACKEND=software
import QtQuick
import Quickshell
import Quickshell.Io
import qs.modules.bar
import qs.modules.desktop
import qs.modules.notifications
import qs.modules.osd
import qs.modules.passwords
import qs.modules.popovers
import qs.modules.settings
import qs.modules.wallpapers
import qs.services

ShellRoot {
    Variants {
        model: Quickshell.screens

        Bar {}
    }

    Variants {
        model: Quickshell.screens

        PopoverHost {}
    }

    Popups {}

    Osd {}

    NightLight {}

    Timezone {}

    Wallpapers {}

    SettingsWindow {}

    WallpapersWindow {}

    Polkit {}

    Askpass {}

    IpcHandler {
        function toggle(name: string): void {
            Popovers.toggleOn(name, Screens.focused);
        }

        target: "popovers"
    }

    IpcHandler {
        function toggle(name: string): void {
            Windows.toggle(name);
        }

        target: "windows"
    }

    IpcHandler {
        // For the brightness keys, once the new value is set. Not "show": `quickshell ipc` keeps that word.
        function refresh(): void {
            Macd.send("get_brightness", {});
        }

        target: "brightness"
    }
}
