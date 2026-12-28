pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    readonly property var catalog: JSON.parse(file.text() || "{}")

    // The ones there are, each in its own words.
    readonly property var languages: [["es", "Español", "Hola"], ["en", "English", "Hello"], ["pt", "Português", "Olá"], ["fr", "Français", "Bonjour"], ["de", "Deutsch", "Hallo"], ["it", "Italiano", "Ciao"], ["ru", "Русский", "Привет"], ["pl", "Polski", "Cześć"], ["tr", "Türkçe", "Merhaba"], ["zh", "中文", "你好"], ["ja", "日本語", "こんにちは"], ["ko", "한국어", "안녕하세요"]].map(([id, name, greeting]) => ({
                id,
                name,
                greeting
            }))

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
