//@ pragma AppId dev.macorredor.MacDots.Settings
import Quickshell
import qs.modules.photo
import qs.modules.settings

ShellRoot {
    SettingsWindow {
        id: settings
    }

    PhotoWindow {
        owner: settings
    }
}
