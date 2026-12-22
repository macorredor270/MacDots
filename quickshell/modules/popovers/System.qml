import QtQuick
import qs.services
import qs.theme
import qs.utils
import qs.widgets

Column {
    id: root

    readonly property var metrics: Macd.metrics
    readonly property real memoryPercent: metrics ? metrics.memory_used / metrics.memory_total * 100 : 0

    spacing: Metrics.space3
    width: 260

    component Gauge: Column {
        id: gauge

        required property string name
        required property string value
        property real percent
        property alias fill: meter.fill

        spacing: Metrics.space2 - 2
        width: root.width

        Item {
            height: label.implicitHeight
            width: parent.width

            Label {
                id: label

                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: gauge.name
            }

            Label {
                anchors.right: parent.right
                font.family: Typography.mono
                font.pixelSize: Typography.small
                text: gauge.value
            }
        }

        Meter {
            id: meter

            percent: gauge.percent
            width: parent.width
        }
    }

    Label {
        font.weight: Font.DemiBold
        text: I18n.tr("system.title")
    }

    Gauge {
        fill: Colors.level(percent, 80, 95)
        name: "CPU"
        percent: root.metrics?.cpu_percent ?? 0
        value: `${percent}%`
    }

    Gauge {
        fill: Colors.level(percent, 75, 85)
        name: I18n.tr("system.temperature")
        percent: root.metrics?.temperature ?? 0
        value: `${percent}°`
        visible: (root.metrics?.temperature ?? null) !== null
    }

    Gauge {
        fill: Colors.level(percent, 80, 92)
        name: I18n.tr("system.memory")
        percent: root.memoryPercent
        value: `${Units.gigabytes(root.metrics?.memory_used ?? 0).toFixed(1)} / ${Units.gigabytes(root.metrics?.memory_total ?? 0).toFixed(1)} GB`
    }

    Gauge {
        fill: Colors.level(percent, 85, 95)
        name: I18n.tr("system.disk")
        percent: root.metrics?.disk_percent ?? 0
        value: `${percent}%`
    }
}
