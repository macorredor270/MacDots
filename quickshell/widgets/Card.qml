import QtQuick
import qs.theme

// What floats over everything else: menus, notifications and dialogs.
Rectangle {
    id: root

    border.color: Colors.line
    color: Colors.raised
    radius: Metrics.radiusMenu

    Shadow {
        under: root
    }
}
