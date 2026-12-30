pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Notifications
import qs.services
import qs.theme

Item {
    id: root

    required property Notification note
    property int padding: Metrics.space3
    readonly property bool critical: note?.urgency === NotificationUrgency.Critical
    readonly property var actions: (note?.actions ?? []).filter(action => action.identifier !== "default" && action.text)
    readonly property string rawImage: note?.image || ""
    readonly property string rawAppIcon: note?.appIcon || ""
    readonly property string fileSource: {
        // `notify-send -i /path/to/img.png` arrives as `appIcon` or `image`, sometimes prefixed with `image://icon/`.
        for (const value of [rawImage, rawAppIcon]) {
            if (!value)
                continue;
            const localPath = value.match(/^(?:image:\/\/icon\/|file:\/\/)?(\/.*)$/)?.[1];
            if (localPath) {
                let decoded = localPath;
                if (value.startsWith("file://")) {
                    try {
                        decoded = decodeURIComponent(localPath);
                    } catch (error) {
                        decoded = localPath;
                    }
                }
                return `file://${decoded.split("/").map(encodeURIComponent).join("/")}`;
            }
            if (/^image:\/\/(?!icon\/)/.test(value))
                return value;
        }
        return "";
    }
    readonly property bool isLocalFile: fileSource.startsWith("file://")
    readonly property string icon: {
        for (const value of [rawAppIcon, rawImage]) {
            const name = value.match(/^(?:image:\/\/icon\/)?([^\/:?]+)$/)?.[1];
            const found = name ? Quickshell.iconPath(name, true) : "";
            if (found)
                return found;
        }
        return note ? Apps.icon(note.desktopEntry || note.appName) : "";
    }
    // Compact 16:9 side thumbnail for screenshots/photos, square thumbnail for small avatars.
    readonly property bool widePreview: {
        if (fileSource === "")
            return false;
        if (isLocalFile)
            return true;
        const w = thumbImage.implicitWidth;
        const h = thumbImage.implicitHeight;
        if (w <= 0 || h <= 0)
            return true;
        return Math.max(w, h) >= 128 || Math.abs(w - h) > Math.max(w, h) * 0.2;
    }

    implicitHeight: layout.implicitHeight + Metrics.space3 * 2

    MouseArea {
        anchors.fill: parent

        onClicked: {
            if (root.note)
                Notifications.activate(root.note);
        }
    }

    ColumnLayout {
        id: layout

        spacing: Metrics.space2

        anchors {
            left: parent.left
            leftMargin: root.padding
            right: parent.right
            rightMargin: root.padding
            top: parent.top
            topMargin: Metrics.space3
        }

        RowLayout {
            spacing: Metrics.space2

            Image {
                Layout.preferredHeight: 20
                Layout.preferredWidth: 20
                asynchronous: true
                source: root.icon
                sourceSize: Qt.size(40, 40)
                visible: status === Image.Ready
            }

            Label {
                Layout.maximumWidth: 180
                color: Colors.textMuted
                font.pixelSize: Typography.small
                text: root.note?.appName || I18n.tr("notifications.system")
            }

            Label {
                Layout.fillWidth: true
                color: Colors.textMuted
                font.features: Typography.tabular
                font.pixelSize: Typography.small
                text: root.note ? Notifications.arrival(root.note) : ""
            }

            IconButton {
                icon: "close"
                iconSize: 12
                implicitHeight: 20
                label: I18n.tr("common.close")

                onClicked: root.note?.dismiss()
            }
        }

        RowLayout {
            spacing: Metrics.space3

            ColumnLayout {
                Layout.alignment: Qt.AlignTop
                Layout.fillWidth: true
                spacing: Metrics.space1

                RowLayout {
                    spacing: Metrics.space2

                    Icon {
                        Layout.alignment: Qt.AlignTop
                        name: "alert"
                        size: 16
                        visible: root.critical
                    }

                    Label {
                        Layout.fillWidth: true
                        font.weight: Font.DemiBold
                        maximumLineCount: 2
                        text: root.note?.summary ?? ""
                        wrapMode: Text.Wrap
                    }
                }

                Label {
                    Layout.fillWidth: true
                    color: Colors.textMuted
                    maximumLineCount: 4
                    text: root.note ? Notifications.body(root.note) : ""
                    visible: text !== ""
                    wrapMode: Text.Wrap
                }
            }

            // Compact uncropped side preview (16:9 for screenshots/photos, square for avatars).
            Rectangle {
                Layout.alignment: Qt.AlignVCenter
                Layout.preferredHeight: root.widePreview ? 54 : 44
                Layout.preferredWidth: root.widePreview ? 96 : 44
                border.color: Colors.line
                border.width: 1
                color: Colors.window
                radius: Metrics.radiusControl
                visible: root.fileSource !== "" && thumbImage.status === Image.Ready

                Image {
                    id: thumbImage

                    anchors.fill: parent
                    anchors.margins: 2
                    asynchronous: true
                    cache: !root.isLocalFile
                    fillMode: Image.PreserveAspectFit
                    source: root.fileSource
                    sourceSize: Qt.size(288, 162)
                }
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: Metrics.space2
            visible: root.actions.length > 0

            Repeater {
                model: root.actions

                TextButton {
                    required property NotificationAction modelData

                    text: modelData?.text ?? ""

                    onClicked: modelData?.invoke()
                }
            }
        }
    }
}
