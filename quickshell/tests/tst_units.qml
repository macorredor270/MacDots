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

    function test_minutes_locked(): void {
        compare(Units.minutesLocked("(2 minutes left to unlock)"), 2);
        compare(Units.minutesLocked("(quedan 10 minutos para desbloquear)"), 10);
        compare(Units.minutesLocked("The account is locked due to 5 failed logins."), 0);
        compare(Units.minutesLocked("Password: "), 0);
    }

    function test_size(): void {
        compare(Units.size(0), "0 B");
        compare(Units.size(1023), "1023 B");
        compare(Units.size(250 * 1048576), "250 MB");
        compare(Units.size(1.5 * 1073741824), "1.5 GB");
    }

    function test_battery_warns_once_per_level(): void {
        compare(Units.batteryLevel(21, 0), 0);
        compare(Units.batteryLevel(20, 0), 20);
        compare(Units.batteryLevel(19, 20), 0);
        compare(Units.batteryLevel(4, 20), 5);
        compare(Units.batteryLevel(12, 10), 0);
    }

    function test_ceiling(): void {
        compare(Units.ceiling([]), 10);
        compare(Units.ceiling([3, 8]), 10);
        compare(Units.ceiling([9, 2]), 20);
        compare(Units.ceiling([30]), 50);
        compare(Units.ceiling([60]), 100);
    }

    function test_speed_ceiling(): void {
        compare(Units.speedCeiling([]), 10 * 1024);
        compare(Units.speedCeiling([642]), 10 * 1024);
        compare(Units.speedCeiling([30 * 1024]), 40 * 1024);
        compare(Units.speedCeiling([1048576, 0]), 2 * 1048576);
        compare(Units.speedCeiling([800 * 1024]), 1024 * 1024);
    }

    function test_program(): void {
        compare(Units.program("mac shell start"), "mac");
        compare(Units.program("/usr/bin/kitty --single-instance"), "kitty");
        compare(Units.program("wl-paste --type text --watch cliphist store"), "cliphist");
        compare(Units.program("sh -c 'exec hypridle -c x; exec hypridle'"), "hypridle");
        compare(Units.program(""), "");
    }

    function test_equalizer(): void {
        compare(Units.frequency(95), "95");
        compare(Units.frequency(3200), "3.2k");
        compare(Units.decibels(2.5), "+2.5");
        compare(Units.decibels(-0.04), "0.0");
        compare(Units.decibels(-6), "−6.0");
    }

    function test_address(): void {
        compare(Units.address("/a b/c#1.png"), "file:///a%20b/c%231.png");
        compare(Units.address(""), "");
    }

    function test_square(): void {
        // Twice as wide as high: the square takes half the width.
        const part = Square.part(2, 1);
        compare(part, Qt.size(0.5, 1));
        compare(Square.inside(Qt.point(0.1, 0.9), part), Qt.point(0.25, 0.5));
        compare(Square.inside(Qt.point(0.6, 0.6), Square.part(2, 2)), Qt.point(0.6, 0.6));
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
