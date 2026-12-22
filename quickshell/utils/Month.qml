pragma Singleton
import QtQuick

QtObject {
    // Whole weeks, from Monday to Sunday, that cover the month (0-11).
    function days(year: int, month: int): var {
        const offset = (new Date(year, month, 1).getDay() + 6) % 7;
        const length = new Date(year, month + 1, 0).getDate();
        const total = Math.ceil((offset + length) / 7) * 7;
        return Array.from({
            length: total
        }, (_, index) => new Date(year, month, index - offset + 1));
    }
}
