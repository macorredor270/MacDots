//@ pragma AppId dev.macorredor.MacDots.Chat
import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import qs.modules.bar
import qs.modules.chat
import qs.modules.cube
import qs.modules.desktop
import qs.modules.help
import qs.modules.home
import qs.modules.notifications
import qs.modules.osd
import qs.modules.passwords
import qs.modules.photo
import qs.modules.popovers
import qs.modules.settings
import qs.modules.setup
import qs.modules.taskmanager
import qs.modules.tour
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

    HomeWindow {}

    // Without the graphics card `mac shell` opens it apart.
    LazyLoader {
        active: Quickshell.env("QT_QUICK_BACKEND") !== "software"

        CubeWindow {}
    }

    // The keys of Hyprland come straight here, with no program in between.
    GlobalShortcut {
        appid: "macdots"
        name: "home"

        onPressed: Home.toggle("")
    }

    GlobalShortcut {
        appid: "macdots"
        name: "windows"

        onPressed: Home.toggle("windows")
    }

    GlobalShortcut {
        appid: "macdots"
        name: "clipboard"

        onPressed: Home.toggle("clipboard")
    }

    GlobalShortcut {
        appid: "macdots"
        name: "notifications"

        onPressed: Popovers.toggleOn("notifications", Screens.focused)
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

    PhotoWindow {}

    ChatWindow {}

    SetupWindow {}

    TourWindow {}

    LazyLoader {
        active: Boolean(Windows.openWindows.settings)

        SettingsWindow {
            initialPage: Windows.pages.settings ?? ""
            windowKey: "settings"
        }
    }

    LazyLoader {
        active: Boolean(Windows.openWindows.help)

        HelpWindow {
            initialPage: Windows.pages.help ?? ""
            windowKey: "help"
        }
    }

    LazyLoader {
        active: Boolean(Windows.openWindows.tasks)

        TasksWindow {
            initialPage: Windows.pages.tasks ?? ""
            windowKey: "tasks"
        }
    }

    LazyLoader {
        active: Boolean(Windows.openWindows.wallpapers)

        WallpapersWindow {
            windowKey: "wallpapers"
        }
    }

    Polkit {}

    Askpass {}

    IpcHandler {
        function toggle(name: string): void {
            Popovers.toggleOn(name, Screens.focused);
        }

        target: "popovers"
    }

    IpcHandler {
        // Everything ("all"), or only "windows" or "clipboard".
        function toggle(mode: string): void {
            if (mode === "all" || mode === "")
                Home.toggle("");
            else if (mode === "windows" || mode === "clipboard")
                Home.toggle(mode);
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

        // Fast in-shell opening for hosted apps (`mac app <name> [page]`).
        function openPage(name: string, page: string): void {
            Windows.openInShell(name, page);
        }

        target: "windows"
    }

    IpcHandler {
        function toggle(page: string): void {
            if (page)
                Windows.openApp("settings", page);
            else
                Windows.toggle("settings");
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
        function tab(name: string): void {
            if (["calendar", "timer", "stopwatch", "alarms"].includes(name))
                ClockTools.activeTab = name;
            if (Popovers.current === "calendar")
                return;
            Popovers.toggleOn("calendar", Screens.focused);
        }

        function startTimer(seconds: int, label: string): void {
            ClockTools.startTimer(seconds, label);
        }

        target: "clock"
    }

    IpcHandler {
        // For the brightness keys, once the new value is set. Not "show": `quickshell ipc` keeps that word.
        function refresh(): void {
            Macd.send("get_brightness", {});
        }

        target: "brightness"
    }
}
