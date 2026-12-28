pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    readonly property var catalog: JSON.parse(file.text() || "{}")

    // Text in the current language; `{0}`, `{1}`... are replaced by the arguments.
    function tr(key: string, ...args): string {
        const text = catalog[key] ?? key;
        return text.replace(/\{(\d)\}/g, (gap, index) => String(args[index] ?? gap));
    }

    function has(key: string): bool {
        return key in catalog;
    }

    FileView {
        id: file

        path: `${Macd.project}/i18n/${Macd.language}.json`
        // The texts change with the language, not when the new file ends loading.
        blockAllReads: true
        preload: false
    }
}
