pragma Singleton
import Quickshell

// Large windows of the shell: only one at a time, on the screen in use.
Singleton {
    id: root

    property string current: ""
    property ShellScreen screen: null

    function show(name: string): void {
        Popovers.close();
        screen = Screens.focused;
        current = name;
    }

    function close(): void {
        current = "";
    }

    function toggle(name: string): void {
        if (current === name)
            close();
        else
            show(name);
    }
}
