import QtQuick
import QtTest
import qs.utils

TestCase {
    name: "Search"

    readonly property var entries: [
        {
            key: "code",
            text: "Visual Studio Code",
            detail: "Editor de textos"
        },
        {
            key: "firefox",
            text: "Firefox",
            detail: "Navegador web"
        },
        {
            key: "chromium",
            text: "Chromium",
            detail: "Navegador web"
        },
        {
            key: "session",
            text: "Energía y sesión",
            detail: "Ajustes"
        },
        {
            key: "about",
            text: "Acerca de",
            detail: "Ajustes"
        }
    ]

    function found(query: string, uses: var): var {
        return Search.rank(query, entries, uses ?? {}).map(entry => entry.key);
    }

    function test_nothing_typed_keeps_the_order(): void {
        compare(found("  ").length, entries.length);
    }

    function test_accents_and_capitals(): void {
        compare(found("ENERGIA"), ["session"]);
        compare(found("sesión"), ["session"]);
    }

    function test_initials(): void {
        compare(found("vsc"), ["code"]);
    }

    function test_what_it_is_for(): void {
        compare(found("navegador"), ["firefox", "chromium"]);
        compare(found("ajustes acerca"), ["about"]);
    }

    function test_use_breaks_a_tie(): void {
        compare(found("navegador", {
            chromium: 5
        })[0], "chromium");
        // But it does not pass over a better match.
        compare(found("fi", {
            session: 9999,
            code: 9999
        })[0], "firefox");
    }

    function test_no_match(): void {
        compare(found("zzz"), []);
        compare(found("firefox zzz"), []);
    }
}
