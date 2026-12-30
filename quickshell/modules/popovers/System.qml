import QtQuick
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Column {
    id: root

    readonly property var metrics: Macd.metrics
    readonly property real memoryPercent: metrics && metrics.memory_total > 0 ? metrics.memory_used / metrics.memory_total * 100 : 0

    spacing: Metrics.space2
    width: 260

    component Figure: Item {
        id: figure

        required property string name
        required property string value
        property alias tint: reading.color

        implicitHeight: reading.implicitHeight
        width: root.width

        Label {
            anchors.baseline: reading.baseline
            color: Colors.textMuted
            font.pixelSize: Typography.small
            text: figure.name
        }

        Label {
            id: reading

            anchors.right: parent.right
            font.pixelSize: Typography.small
            text: figure.value
        }
    }

    Label {
        bottomPadding: Metrics.space1
        font.weight: Font.DemiBold
        text: I18n.tr("system.title")
    }

    Figure {
        name: "CPU"
        tint: Colors.level(root.metrics?.cpu_percent ?? 0, 80, 95)
        value: `${root.metrics?.cpu_percent ?? 0}%`
    }

    Graph {
        grid: true
        height: 48
        values: Macd.history.cpu
        width: root.width
    }

    Figure {
        name: I18n.tr("system.memory")
        tint: Colors.level(root.memoryPercent, 80, 92)
        value: `${Units.gigabytes(root.metrics?.memory_used ?? 0).toFixed(1)} / ${Units.gigabytes(root.metrics?.memory_total ?? 0).toFixed(1)} GB`
    }

    Graph {
        grid: true
        height: 48
        values: Macd.history.memory
        width: root.width
    }

    Figure {
        name: I18n.tr("system.temperature")
        tint: Colors.level(root.metrics?.temperature ?? 0, 75, 85)
        value: `${root.metrics?.temperature ?? 0}°`
        visible: (root.metrics?.temperature ?? null) !== null
    }

    Figure {
        name: I18n.tr("system.disk")
        tint: Colors.level(root.metrics?.disk_percent ?? 0, 85, 95)
        value: `${root.metrics?.disk_percent ?? 0}%`
    }

    Separator {
        width: root.width
    }

    TextButton {
        text: I18n.tr("tasks.title")
        width: root.width

        onClicked: {
            Popovers.close();
            Windows.show("tasks");
        }
    }
}
