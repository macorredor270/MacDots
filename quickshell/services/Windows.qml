pragma Singleton
import Quickshell

// Large windows of the shell: only one at a time, on the screen in use.
Singleton {
    id: root

    property string current: ""
    property ShellScreen screen: null
    // Kept while the shell runs, to reopen where it was.
    property string settingsPage: "desktop"

    property string photo
    property string previous

    function choosePhoto(): void {
        Files.choose(I18n.tr("lock.face.choose"), Files.images, path => {
            photo = path;
            previous = current;
            show("photo");
        });
    }

    // To the window that opened this one.
    function back(): void {
        current = previous;
        previous = "";
    }

    function show(name: string): void {
        Popovers.close();
        screen = Screens.focused;
        current = name;
    }

    function close(): void {
        current = "";
    }

    function showSettings(page: string): void {
        settingsPage = page;
        show("settings");
    }

    function toggleSettings(page: string): void {
        if (current === "settings" && settingsPage === page)
            close();
        else
            showSettings(page);
    }

    function toggle(name: string): void {
        if (current === name)
            close();
        else
            show(name);
    }
}
