pragma ComponentBehavior: Bound
import QtQuick
import qs.services

// The mode and the scale of a screen.
Group {
    id: root

    required property var modelData

    function readable(mode: string): string {
        const [size, rate] = mode.split("@");
        return `${size.replace("x", " × ")}, ${Number(rate)} Hz`;
    }

    // One change at a time: there is a single question.
    enabled: Displays.previous === null || Displays.previous.name === modelData.name
    note: modelData.description
    title: modelData.name

    SettingRow {
        title: I18n.tr("displays.mode")

        Select {
            label: `${I18n.tr("displays.mode")}, ${root.modelData.name}`
            options: root.modelData.modes.map(value => ({
                        value,
                        text: root.readable(value)
                    }))
            other: root.readable(root.modelData.mode)
            value: root.modelData.mode

            onPicked: mode => Displays.change(root.modelData.name, mode, root.modelData.scale)
        }
    }

    SettingRow {
        title: I18n.tr("displays.scale")

        Select {
            label: `${I18n.tr("displays.scale")}, ${root.modelData.name}`
            options: root.modelData.scales.map(value => ({
                        value,
                        text: `${Math.round(value * 100)} %`
                    }))
            other: `${Math.round(root.modelData.scale * 100)} %`
            value: root.modelData.scale

            onPicked: scale => Displays.change(root.modelData.name, root.modelData.mode, scale)
        }
    }
}
