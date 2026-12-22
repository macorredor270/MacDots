import QtQuick
import QtTest
import qs.utils
import qs.theme

TestCase {
    name: "Units"

    function test_speed(): void {
        compare(Units.speed(0), "0 B/s");
        compare(Units.speed(2048), "2 KB/s");
        compare(Units.speed(5 * 1048576), "5 MB/s");
        compare(Units.speed(1.5 * 1073741824), "1.5 GB/s");
    }

    function test_duration(): void {
        compare(Units.duration(0), "0:00");
        compare(Units.duration(75.9), "1:15");
        compare(Units.duration(3675), "1:01:15");
    }

    function test_month(): void {
        // December 2026 starts on a Tuesday; February 2027 fills exactly four weeks.
        const december = Month.days(2026, 11);
        compare(december.length, 35);
        compare(december[0].getDate(), 30);
        compare(december[1].getDate(), 1);
        compare(Month.days(2027, 1).length, 28);
        verify(Month.days(2028, 0).every((day, index) => day.getDay() === (index + 1) % 7));
    }

    // Same values as the 1.x curve.
    function test_volume(): void {
        compare(Units.volumeToPercent(0), 0);
        compare(Units.volumeToPercent(0.001), 1);
        compare(Units.volumeToPercent(1.4), 100);
        for (let percent = 0; percent <= 100; percent += 5)
            compare(Units.volumeToPercent(Units.percentToVolume(percent)), percent);
    }

    function test_level(): void {
        compare(Colors.level(79, 80, 95), Colors.text);
        compare(Colors.level(80, 80, 95), Colors.warning);
        compare(Colors.level(95, 80, 95), Colors.critical);
    }
}
