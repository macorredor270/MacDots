import QtQuick
import QtTest
import qs.widgets

Item {
    height: 100
    width: 200

    Slider {
        id: slider

        label: "slider"
        value: 50
        width: 200
    }

    Switch {
        id: toggle

        label: "switch"
        y: 40
    }

    SignalSpy {
        id: moved

        signalName: "moved"
        target: slider
    }

    SignalSpy {
        id: toggled

        signalName: "toggled"
        target: toggle
    }

    TestCase {
        name: "Widgets"
        when: windowShown

        function init(): void {
            moved.clear();
            toggled.clear();
        }

        function test_slider_follows_the_pointer_inside_its_range(): void {
            mouseClick(slider, 40, 9);
            compare(moved.signalArguments[0][0], 20);
            mousePress(slider, 100, 9);
            mouseMove(slider, 500, 9);
            compare(slider.shown, 1);
            mouseRelease(slider, 500, 9);
            compare(slider.shown, 0.5);
        }

        function test_slider_leaves_the_wheel_to_a_page_that_scrolls(): void {
            slider.wheel = false;
            mouseWheel(slider, 100, 9, 0, 120);
            compare(moved.count, 0);
            slider.wheel = true;
        }

        function test_slider_wheel_moves_one_step(): void {
            mouseWheel(slider, 100, 9, 0, 60);
            compare(moved.count, 0);
            mouseWheel(slider, 100, 9, 0, 60);
            compare(moved.signalArguments[0][0], 55);
        }

        function test_switch_asks_but_does_not_change_itself(): void {
            mouseClick(toggle);
            compare(toggled.signalArguments[0][0], true);
            compare(toggle.checked, false);
        }
    }
}
