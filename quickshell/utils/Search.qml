pragma Singleton
import QtQuick

// Finds by name what can be opened. An entry is `{ key, text, detail, words }`.
QtObject {
    // Without capitals or accents: nobody types them to search.
    function plain(text: string): string {
        return text.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
    }

    // How well one typed word fits a text, from 0 to 1.
    function fit(word: string, text: string): real {
        if (text.startsWith(word))
            return text.length === word.length ? 1 : 0.9;
        const parts = text.split(/[\s\-_.,:/()]+/);
        if (parts.some(part => part.startsWith(word)))
            return 0.7;
        if (word.length > 1 && parts.map(part => part[0] ?? "").join("").startsWith(word))
            return 0.6;
        return text.includes(word) ? 0.4 : 0;
    }

    // Every word has to be somewhere; the name counts more than the rest.
    function score(query: string, entry: var): real {
        const name = plain(entry.text);
        const rest = plain(`${entry.detail ?? ""} ${entry.words ?? ""}`);
        const whole = fit(query, name);
        if (whole > 0)
            return whole;
        let total = 0;
        const words = query.split(" ");
        for (const word of words) {
            const found = Math.max(fit(word, name) * 0.8, fit(word, rest) * 0.5);
            if (found === 0)
                return 0;
            total += found;
        }
        return total / words.length;
    }

    // The best first. What is used the most wins between those that fit alike.
    function rank(query: string, entries: var, uses: var): var {
        const wanted = plain(query).trim().replace(/\s+/g, " ");
        if (!wanted)
            return entries;
        return entries.map(entry => ({
                    entry,
                    score: score(wanted, entry)
                })).filter(found => found.score > 0).map(({
                entry,
                score
            }) => ({
                    entry,
                    score: score + Math.min(0.25, Math.log2(1 + (uses[entry.key] ?? 0)) * 0.05)
                })).sort((a, b) => b.score - a.score || a.entry.text.length - b.entry.text.length || a.entry.text.localeCompare(b.entry.text)).map(found => found.entry);
    }
}
