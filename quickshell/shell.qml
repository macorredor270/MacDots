//@ pragma AppId dev.macorredor.MacDots.Chat
import QtQuick
import Quickshell
import Quickshell.Io
import qs.modules.bar
import qs.modules.chat
import qs.modules.desktop
import qs.modules.home
import qs.modules.notifications
import qs.modules.osd
import qs.modules.passwords
import qs.modules.photo
import qs.modules.popovers
import qs.modules.setup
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

    HomeWindow {}

    Popups {}

    Osd {}

    NightLight {}

    Timezone {}

    Wallpapers {}

    CrashReports {}

    UpdateCheck {}

    ChatNotices {}

    Start {}

    PhotoWindow {}

    ChatWindow {}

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
        // Everything, or only "apps", "windows" or "clipboard".
        function toggle(mode: string): void {
            Home.toggle(mode === "all" ? "" : mode);
        }

        target: "home"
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
        // The task manager opens with the minutes before.
        function history(): string {
            return JSON.stringify(Macd.history);
        }

        target: "metrics"
    }

    IpcHandler {
        // The application of the updates is replacing these files: they are read again when it ends.
        function running(on: bool): void {
            Quickshell.watchFiles = !on;
            Updates.elsewhere = on;
            if (!on)
                Macd.send("get_updates", {});
        }

        target: "updates"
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
