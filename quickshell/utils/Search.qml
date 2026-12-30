pragma Singleton
import QtQuick

// Finds by name what can be opened. An entry is `{ key, text, detail, words }`.
QtObject {
    // Without capitals or accents: nobody types them to search.
    function plain(text: string): string {
        if (!text)
            return "";
        return text.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
    }

    // How well one typed word fits a text, from 0 to 1.
    function fit(word: string, text: string): real {
        if (!text)
            return 0;
        if (text.startsWith(word))
            return text.length === word.length ? 1 : 0.9;
        const parts = text.split(/[\s\-_.,:/()]+/);
        for (let i = 0; i < parts.length; i++) {
            if (parts[i].startsWith(word))
                return 0.7;
        }
        if (word.length > 1) {
            let initials = "";
            for (let i = 0; i < parts.length; i++) {
                if (parts[i].length > 0)
                    initials += parts[i][0];
            }
            if (initials.startsWith(word))
                return 0.6;
        }
        return text.includes(word) ? 0.4 : 0;
    }

    // Every word has to be somewhere; the name counts more than the rest.
    function scoreWords(wanted: string, words: var, entry: var): real {
        const name = plain(entry.text);
        const whole = fit(wanted, name);
        if (whole > 0)
            return whole;
        const rest = plain(`${entry.detail ?? ""} ${entry.words ?? ""}`);
        let total = 0;
        for (let i = 0; i < words.length; i++) {
            const word = words[i];
            const found = Math.max(fit(word, name) * 0.8, fit(word, rest) * 0.5);
            if (found === 0)
                return 0;
            total += found;
        }
        return total / words.length;
    }

    function score(query: string, entry: var): real {
        return scoreWords(query, query.split(" "), entry);
    }

    // The best first. What is used the most wins between those that fit alike.
    function rank(query: string, entries: var, uses: var): var {
        const wanted = plain(query).trim().replace(/\s+/g, " ");
        if (!wanted)
            return entries;
        const words = wanted.split(" ");
        const matched = [];
        for (let i = 0; i < entries.length; i++) {
            const entry = entries[i];
            const base = scoreWords(wanted, words, entry);
            if (base <= 0)
                continue;
            const bonus = Math.min(0.25, Math.log2(1 + (uses?.[entry.key] ?? 0)) * 0.05);
            matched.push({
                entry,
                score: base + bonus
            });
        }
        matched.sort((a, b) => b.score - a.score || a.entry.text.length - b.entry.text.length || a.entry.text.localeCompare(b.entry.text));
        const result = new Array(matched.length);
        for (let i = 0; i < matched.length; i++)
            result[i] = matched[i].entry;
        return result;
    }
}
