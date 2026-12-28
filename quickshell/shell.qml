import QtQuick
import Quickshell
import Quickshell.Io
import qs.modules.bar
import qs.modules.chat
import qs.modules.desktop
import qs.modules.notifications
import qs.modules.osd
import qs.modules.passwords
import qs.modules.photo
import qs.modules.popovers
import qs.modules.setup
import qs.modules.taskmanager
import qs.modules.updater
import qs.modules.wallpapers
import qs.modules.welcome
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

    CrashReports {}

    UpdateCheck {}

    ChatNotices {}

    Start {}

    WallpapersWindow {}

    TaskManagerWindow {}

    PhotoWindow {}

    UpdaterWindow {}

    ChatWindow {}

    WelcomeWindow {}

    SetupWindow {}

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

        // For the application menu: a second click must not close it.
        function open(name: string): void {
            Windows.show(name);
        }

        target: "windows"
    }

    IpcHandler {
        function toggle(page: string): void {
            Windows.openApp("settings", page);
        }

        // The application of the settings has saved something.
        function refresh(): void {
            Macd.send("get_settings", {});
        }

        target: "settings"
    }

    IpcHandler {
        // `mac fondo` has changed it.
        function refresh(): void {
            Macd.send("get_palette", {});
        }

        function random(): void {
            Macd.send("random_wallpaper", {});
        }

        target: "wallpapers"
    }

    IpcHandler {
        function dismiss(id: int): void {
            Notifications.dismiss(id);
        }

        function clear(): void {
            Notifications.clear();
        }

        target: "notifications"
    }

    IpcHandler {
        function mic(): void {
            Audio.toggleMic();
        }

        target: "sound"
    }

    IpcHandler {
        // For the brightness keys, once the new value is set. Not "show": `quickshell ipc` keeps that word.
        function refresh(): void {
            Macd.send("get_brightness", {});
        }

        target: "brightness"
    }
}
