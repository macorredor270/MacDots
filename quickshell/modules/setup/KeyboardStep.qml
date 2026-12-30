pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import qs.services
import qs.theme
import qs.widgets

Step {
    id: root

    // Without the English that goes along with layouts that have no Latin letters.
    readonly property string chosen: (Macd.settings.kbLayout ?? "").replace(/^us,/, "")
    readonly property var layouts: [
        {
            id: "",
            name: I18n.tr("settings.kbLayout.system")
        },
        ...Macd.layouts]

    about: I18n.tr("setup.keyboard.about")
    title: I18n.tr("setup.keyboard")

    Component.onCompleted: Macd.send("get_keyboard_layouts", {})

    ColumnLayout {
        spacing: Metrics.space3

        Field {
            id: search

            Layout.fillWidth: true
            implicitHeight: Metrics.sceneButton
            placeholder: I18n.tr("common.search")

            onTextChanged: list.positionViewAtBeginning()
        }

        ListView {
            id: list

            Layout.fillWidth: true
            Layout.preferredHeight: Metrics.row * 6
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            model: {
                const wanted = search.text.trim().toLowerCase();
                return root.layouts.filter(({
                        id,
                        name
                    }) => `${name} ${id}`.toLowerCase().includes(wanted));
            }

            delegate: ListRow {
                required property var modelData

                marked: modelData.id === root.chosen
                meta: modelData.id
                ruled: true
                text: modelData.name
                trailingIcons: marked ? ["check"] : []
                // Beside the bar that shows where the list is.
                width: Math.max(0, (ListView.view?.width ?? 0) - Metrics.space3)

                onClicked: Macd.set("kbLayout", modelData.id)
            }

            // Once, where the one in use is.
            onCountChanged: {
                if (!search.text)
                    positionViewAtIndex(Math.max(0, model.findIndex(layout => layout.id === root.chosen) - 2), ListView.Beginning);
            }

            ScrollMark {
                parent: list
                view: list
            }
        }

        Field {
            Layout.fillWidth: true
            Layout.topMargin: Metrics.space3
            implicitHeight: Metrics.sceneButton
            placeholder: I18n.tr("setup.keyboard.try")
        }
    }
}
