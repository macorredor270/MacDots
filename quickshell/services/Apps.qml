pragma Singleton
import Quickshell

Singleton {
    // Name an application gives itself, or "".
    function title(name: string): string {
        if (!name || DesktopEntries.applications.values.length === 0)
            return "";
        return DesktopEntries.heuristicLookup(name)?.name ?? "";
    }

    // Image of an application, or "" if the system has none.
    function icon(name: string): string {
        // Applications are read in the background: this repeats the lookup once they are there.
        if (!name || DesktopEntries.applications.values.length === 0)
            return "";
        const entry = DesktopEntries.heuristicLookup(name);
        return entry?.icon ? Quickshell.iconPath(entry.icon, true) : "";
    }

    function isBrowser(name: string): bool {
        if (!name || DesktopEntries.applications.values.length === 0)
            return false;
        return DesktopEntries.heuristicLookup(name)?.categories.includes("WebBrowser") ?? false;
    }
}
