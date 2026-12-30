pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Templates as T
import qs.services
import qs.theme

// The value of a setting; its menu opens over the window with the others.
Rectangle {
    id: root

    required property string label
    // `{ value, text }`; `meta` and `font` are optional.
    required property var options
    property var value
    // What to show when the value is none of them.
    property string other
    readonly property bool searchable: options.length > 14
    readonly property int chosenIndex: options.findIndex(option => option.value === value)
    readonly property var chosen: options[chosenIndex] ?? null
    readonly property bool hasText: shown.text !== ""

    signal picked(value: var)

    function pick(option: var): void {
        menu.close();
        if (option && option.value !== value)
            picked(option.value);
    }

    Accessible.name: `${label}: ${shown.text}`
    Accessible.role: Accessible.ComboBox
    Accessible.onPressAction: {
        if (enabled)
            menu.open();
    }
    activeFocusOnTab: true
    border.color: activeFocus ? Colors.accent : "transparent"
    border.width: 2
    color: mouse.pressed || menu.visible ? Colors.track : mouse.containsMouse ? Colors.pressed : Colors.control
    Behavior on color {
        ColorAnimation {
            duration: Motion.fast
        }
    }
    implicitHeight: Metrics.control
    implicitWidth: hasText ? Math.min(260, shown.implicitWidth + arrow.size + Metrics.space3 * 2 + Metrics.space2 - 2) : Metrics.control
    opacity: enabled ? 1 : 0.4
    radius: Metrics.radiusControl

    Keys.onDownPressed: menu.open()
    Keys.onReturnPressed: menu.open()
    Keys.onSpacePressed: menu.open()
    Keys.onUpPressed: menu.open()

    Label {
        id: shown

        font.family: root.chosen?.font ?? Typography.family
        text: root.chosen?.text ?? root.other
        visible: root.hasText

        anchors {
            left: parent.left
            leftMargin: Metrics.space3
            right: arrow.left
            rightMargin: Metrics.space2
            verticalCenter: parent.verticalCenter
        }
    }

    Icon {
        id: arrow

        anchors.horizontalCenter: root.hasText ? undefined : parent.horizontalCenter
        anchors.right: root.hasText ? parent.right : undefined
        anchors.rightMargin: Metrics.space3 - 2
        anchors.verticalCenter: parent.verticalCenter
        name: "chevron-down"
        opacity: 0.72
        rotation: menu.opened ? 180 : 0
        size: 14

        Behavior on rotation {
            Glide {}
        }
    }

    MouseArea {
        id: mouse

        anchors.fill: parent
        hoverEnabled: true

        onClicked: menu.open()
    }

    T.Popup {
        id: menu

        // Room to the edges of the window.
        margins: Metrics.space2
        closePolicy: T.Popup.CloseOnEscape | T.Popup.CloseOnPressOutside
        focus: true
        modal: true
        height: Math.max(0, Math.min(contentHeight + padding * 2, 400, (root.Window?.height ?? 400) - margins * 2))
        padding: Metrics.space1
        transformOrigin: T.Popup.TopRight
        width: Math.max(root.width, Math.min(320, widest.width + Metrics.space3 * 5))
        x: root.width - width
        y: root.height + Metrics.space1

        contentHeight: list.contentHeight + (root.searchable ? search.height + Metrics.space1 : 0)

        background: Card {}

        enter: Transition {
            NumberAnimation {
                duration: Motion.fast
                easing.type: Motion.popoverEasing
                from: 0
                property: "opacity"
                to: 1
            }

            NumberAnimation {
                duration: Motion.popoverOpen
                easing.type: Motion.popoverEasing
                from: 0.94
                property: "scale"
                to: 1
            }
        }
        exit: Transition {
            NumberAnimation {
                duration: Motion.popoverClose
                easing.type: Motion.popoverEasing
                property: "opacity"
                to: 0
            }

            NumberAnimation {
                duration: Motion.popoverClose
                easing.type: Motion.popoverEasing
                property: "scale"
                to: 0.97
            }
        }

        onAboutToShow: {
            search.text = "";
            list.currentIndex = root.chosenIndex;
            list.positionViewAtIndex(Math.max(0, root.chosenIndex), ListView.Center);
            if (root.searchable)
                search.focusInput();
        }

        contentItem: FocusScope {
            focus: true

            Keys.onDownPressed: list.incrementCurrentIndex()
            Keys.onReturnPressed: root.pick(list.model[list.currentIndex])
            Keys.onUpPressed: list.decrementCurrentIndex()

            Field {
                id: search

                placeholder: I18n.tr("common.search")
                visible: root.searchable
                width: parent.width

                onAccepted: root.pick(list.model[Math.max(0, list.currentIndex)])
                onCancelled: menu.close()
                onTextChanged: list.currentIndex = text ? 0 : root.chosenIndex
            }

            ListView {
                id: list

                boundsBehavior: Flickable.StopAtBounds
                clip: true
                highlightMoveDuration: 0
                model: {
                    if (!menu.visible)
                        return [];
                    const wanted = search.text.trim().toLowerCase();
                    return wanted ? root.options.filter(option => `${option.text} ${option.meta ?? ""}`.toLowerCase().includes(wanted)) : root.options;
                }

                delegate: ListRow {
                    required property var modelData

                    activeFocusOnTab: false
                    current: ListView.isCurrentItem
                    fontFamily: modelData.font ?? Typography.family
                    marked: modelData.value === root.value
                    meta: modelData.meta ?? ""
                    text: modelData.text
                    width: ListView.view?.width ?? 0

                    onClicked: root.pick(modelData)
                }

                anchors {
                    bottom: parent.bottom
                    left: parent.left
                    right: parent.right
                    top: root.searchable ? search.bottom : parent.top
                    topMargin: root.searchable ? Metrics.space1 : 0
                }
            }
        }
    }

    // The longest of the first ones is enough to give the menu its width.
    TextMetrics {
        id: widest

        font: shown.font
        text: root.options.slice(0, 40).reduce((longest, option) => {
            const own = option.text + (option.meta ?? "");
            return own.length > longest.length ? own : longest;
        }, "")
    }
}
