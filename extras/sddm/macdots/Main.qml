// MacDots login screen (SDDM, Qt 6): the lock screen with the session, the keyboard
// layout and, when there are several, the user.
import QtQuick

Rectangle {
    id: root

    width: 1920
    height: 1080
    color: background

    // The same values as `quickshell/theme`, which is not installed here.
    readonly property color background: "#0e0e0f"
    readonly property color foreground: "#ededed"
    readonly property color critical: "#ff6166"

    // There is no scaling here: everything follows the size of the screen.
    readonly property real u: Math.max(0.75, Math.min(width / 1920, height / 1080))
    readonly property int margin: 64 * u
    readonly property string clockFont: config.fuente || "Inter"

    property int user: Math.max(0, userModel.lastIndex)
    property int session: Math.max(0, sessionModel.lastIndex)
    property bool sessionChosen: false
    property bool wrong: false
    property bool checking: false
    // Waiting for a yes: "suspend", "reboot" or "powerOff".
    property string asking: ""
    property date now: new Date()

    // SDDM only lets its models be read this way.
    Instantiator {
        id: users
        model: userModel
        delegate: QtObject {
            property string name: model.name
            property string realName: model.realName
        }
    }
    Instantiator {
        id: sessions
        model: sessionModel
        delegate: QtObject { property string name: model.name }
        // Hyprland if there is one, unless another is chosen.
        onObjectAdded: (index, object) => {
            if (!root.sessionChosen && /hyprland/i.test(object.name))
                root.session = index
        }
    }
    function field(list, index, name) {
        const object = list.count > index ? list.objectAt(index) : null
        return object ? object[name] : ""
    }
    readonly property string userName: field(users, user, "name") || userModel.lastUser

    function submit() {
        if (checking || password.text === "")
            return
        wrong = false
        checking = true
        sddm.login(userName, password.text, session)
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            root.checking = false
            password.text = ""
            root.wrong = true
            password.forceActiveFocus()
        }
        function onLoginSucceeded() { curtain.opacity = 1 }
    }

    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: root.now = new Date()
    }

    component Txt: Text {
        color: root.foreground
        font.family: "Inter"
        font.pixelSize: 13 * root.u
        textFormat: Text.PlainText
        verticalAlignment: Text.AlignVCenter
    }

    // With an icon or with a text.
    component Button: Rectangle {
        id: button

        property alias icon: image.source
        property alias text: label.text
        property bool primary: false
        signal clicked

        width: text ? label.implicitWidth + 24 * root.u : height
        height: 28 * root.u
        radius: 6 * root.u
        color: primary ? root.foreground : mouse.containsMouse ? "#21ffffff" : text ? "#14ffffff" : "transparent"
        border.color: activeFocus ? root.foreground : "transparent"
        border.width: 2
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: text
        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()

        Image {
            id: image
            anchors.centerIn: parent
            width: 16 * root.u
            height: width
            sourceSize: Qt.size(width * 2, height * 2)
        }
        Txt {
            id: label
            anchors.centerIn: parent
            color: button.primary ? root.background : root.foreground
        }
        MouseArea {
            id: mouse
            anchors.fill: parent
            hoverEnabled: true
            onClicked: button.clicked()
        }
    }

    Image {
        anchors.fill: parent
        source: config.background || "background.jpg"
        fillMode: Image.PreserveAspectCrop
        sourceSize: Qt.size(width, height)
        asynchronous: true
    }
    // The least black that leaves the text readable on a white picture.
    Rectangle {
        anchors.fill: parent
        color: "#99000000"
    }

    Column {
        anchors.left: parent.left
        anchors.bottom: parent.bottom
        anchors.margins: root.margin
        spacing: 4 * root.u

        Txt {
            id: time
            text: Qt.formatTime(root.now, "HH:mm")
            // Every digit leaves its own gap on the left, and at this size it shows.
            leftPadding: -ink.tightBoundingRect.x
            font.family: root.clockFont
            font.pixelSize: (Number(config.tamanoReloj) || 112) * root.u
            font.weight: Number(config.pesoReloj) || Font.DemiBold
            font.features: { "tnum": 1 }

            TextMetrics {
                id: ink
                font: time.font
                text: time.text
            }
        }
        Txt {
            text: root.now.toLocaleDateString(Qt.locale(config.idioma || "es"), Locale.LongFormat)
            bottomPadding: 24 * root.u
            font.family: root.clockFont
            font.pixelSize: 18 * root.u
        }

        Item {
            width: 300 * root.u
            height: 40 * root.u

            TextInput {
                id: password
                anchors.left: parent.left
                anchors.right: enter.left
                anchors.verticalCenter: parent.verticalCenter
                Accessible.name: hint.text
                Accessible.passwordEdit: true
                activeFocusOnTab: true
                clip: true
                color: root.foreground
                echoMode: TextInput.Password
                focus: true
                font.family: "Inter"
                font.pixelSize: 15 * root.u
                opacity: root.checking ? 0.6 : 1
                readOnly: root.checking
                onTextEdited: root.wrong = false
                onAccepted: root.submit()

                Txt {
                    id: hint
                    anchors.verticalCenter: parent.verticalCenter
                    font.pixelSize: 15 * root.u
                    text: config.textPassword || "Password"
                    visible: password.text === ""
                }
            }
            Button {
                id: enter
                anchors.right: parent.right
                anchors.rightMargin: -8 * root.u
                anchors.verticalCenter: parent.verticalCenter
                icon: "chevron-right.svg"
                Accessible.name: config.textUnlock || "Enter"
                onClicked: root.submit()
            }
            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: 1
                color: root.wrong ? root.critical : password.activeFocus ? root.foreground : "#40ffffff"
            }
            // In the margin, so nothing moves when there is something to say.
            Txt {
                anchors.top: parent.bottom
                anchors.topMargin: 8 * root.u
                text: root.wrong ? config.textWrong || "Wrong password" : keyboard.capsLock ? config.textCaps || "Caps Lock is on" : ""
            }
        }
    }

    Row {
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: root.margin
        // The last icon ends at the margin, not its button.
        anchors.rightMargin: root.margin - (root.asking ? 0 : 8 * root.u)
        spacing: 8 * root.u

        Button {
            text: root.field(users, root.user, "realName") || root.userName
            visible: users.count > 1
            onClicked: {
                root.user = (root.user + 1) % users.count
                password.text = ""
                password.forceActiveFocus()
            }
        }
        Button {
            text: root.field(sessions, root.session, "name")
            visible: sessions.count > 1
            onClicked: {
                root.sessionChosen = true
                root.session = (root.session + 1) % sessions.count
            }
        }
        Button {
            text: String(keyboard.layouts[keyboard.currentLayout]?.shortName ?? "").toUpperCase()
            visible: keyboard.layouts.length > 1
            onClicked: keyboard.currentLayout = (keyboard.currentLayout + 1) % keyboard.layouts.length
        }

        Txt {
            height: 28 * root.u
            leftPadding: 16 * root.u
            text: ({
                suspend: config.textSuspend || "Suspend?",
                reboot: config.textReboot || "Restart?",
                powerOff: config.textPowerOff || "Power off?"
            })[root.asking] ?? ""
        }
        Button {
            primary: true
            text: config.textYes || "Yes"
            visible: root.asking !== ""
            onClicked: {
                const action = root.asking
                root.asking = ""
                sddm[action]()
            }
        }
        Button {
            text: config.textNo || "No"
            visible: root.asking !== ""
            onClicked: root.asking = ""
        }
        Button {
            icon: "moon.svg"
            Accessible.name: config.textSuspend || "Suspend?"
            visible: !root.asking && sddm.canSuspend
            onClicked: root.asking = "suspend"
        }
        Button {
            icon: "refresh.svg"
            Accessible.name: config.textReboot || "Restart?"
            visible: !root.asking && sddm.canReboot
            onClicked: root.asking = "reboot"
        }
        Button {
            icon: "power.svg"
            Accessible.name: config.textPowerOff || "Power off?"
            visible: !root.asking && sddm.canPowerOff
            onClicked: root.asking = "powerOff"
        }
    }

    Rectangle {
        id: curtain
        anchors.fill: parent
        color: "black"
        opacity: 0
        Behavior on opacity { NumberAnimation { duration: 150 } }
    }

    Keys.onEscapePressed: {
        asking = ""
        password.text = ""
        password.forceActiveFocus()
    }
    Component.onCompleted: password.forceActiveFocus()
}
