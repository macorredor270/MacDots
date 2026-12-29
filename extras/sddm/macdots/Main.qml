pragma ComponentBehavior: Bound
// The login screen (SDDM, Qt 6): the lock screen, piece by piece and with the same times.
// The shell is not installed here, so the values of `quickshell/theme` and the layout of
// `quickshell/modules/lock` are repeated: a change there goes here too.
import QtQuick
import QtQuick.Effects

Rectangle {
    id: screen

    // There is no scaling here: everything follows the size of the screen.
    readonly property real unit: Math.max(0.75, Math.min(width / 1920, height / 1080))

    color: "#0e0e0f"
    height: 1080
    width: 1920

    FocusScope {
        id: root

        readonly property color window: "#0e0e0f"
        readonly property color raised: "#141415"
        readonly property color line: "#14ffffff"
        readonly property color control: "#14ffffff"
        readonly property color hover: "#0fffffff"
        readonly property color pressed: "#21ffffff"
        readonly property color text: "#ededed"
        readonly property color critical: "#ff6166"
        readonly property color criticalText: "#ff8a8e"
        readonly property color danger: "#c4373d"
        readonly property color warning: "#f5a623"
        readonly property color cursor: "#d0d0d4"

        // `config/macdots/animations.json`.
        readonly property bool animated: config.animaciones !== "false"
        readonly property int fast: animated ? 130 : 0
        readonly property int normal: animated ? 220 : 0
        readonly property int glide: animated ? 360 : 0
        readonly property int margin: 40

        property string password
        property bool revealed
        property bool wrong
        // Minutes until PAM takes a password again, after too many wrong ones.
        property int locked
        property bool checking
        property bool leaving
        property string asking
        readonly property bool typing: password !== "" || wrong || checking
        readonly property bool resting: !typing && !leaving
        // On leaving, everything goes from where it is.
        readonly property bool gathered: typing || leaving
        // The first frame is only the picture; then the rest comes in.
        property bool arrived

        property int user: Math.max(0, userModel.lastIndex)
        property int session: Math.max(0, sessionModel.lastIndex)
        property bool sessionChosen
        readonly property string userName: field(users, user, "name") || userModel.lastUser

        function field(list: Instantiator, index: int, name: string): string {
            const object = list.count > index ? list.objectAt(index) : null;
            return object ? object[name] : "";
        }

        // An empty password is tried too: it is PAM who decides.
        function submit(): void {
            if (checking)
                return;
            checking = true;
            locked = 0;
            wrong = false;
            sddm.login(userName, password, session);
        }

        function clear(): void {
            password = "";
            revealed = false;
            wrong = false;
        }

        focus: true
        height: screen.height / screen.unit
        scale: screen.unit
        transformOrigin: Item.TopLeft
        width: screen.width / screen.unit

        Component.onCompleted: input.forceActiveFocus()
        Keys.onEscapePressed: {
            if (power.open) {
                power.close();
                return;
            }
            clear();
            input.forceActiveFocus();
        }
        onPasswordChanged: {
            if (password)
                wrong = false;
        }

        // SDDM only lets its models be read this way.
        Instantiator {
            id: users

            model: userModel

            delegate: QtObject {
                required property string name
                required property string realName
            }
        }

        Instantiator {
            id: sessions

            model: sessionModel

            delegate: QtObject {
                required property string name
            }

            // Hyprland if there is one, unless another is chosen.
            onObjectAdded: (index, object) => {
                if (!root.sessionChosen && /hyprland/i.test(object.name))
                    root.session = index;
            }
        }

        // Counts down, and takes the notice away when it is time to try again.
        Timer {
            interval: 60000
            repeat: true
            running: root.locked > 0

            onTriggered: {
                root.locked--;
                if (!root.locked)
                    root.wrong = false;
            }
        }

        Connections {
            function onLoginFailed(): void {
                root.checking = false;
                root.password = "";
                root.revealed = false;
                root.wrong = true;
                input.forceActiveFocus();
                if (root.animated)
                    shake.restart();
            }

            // "(2 minutes left to unlock)", in the language of the system.
            function onInformationMessage(message: string): void {
                root.locked = Number(message.match(/[(（]\D*(\d+)\D*[)）]/)?.[1] ?? 0) || root.locked;
            }

            function onLoginSucceeded(): void {
                root.leaving = true;
                root.checking = false;
            }

            target: sddm
        }

        Rectangle {
            anchors.fill: parent
            color: root.window
        }

        // Always there, under the sharp one, so that the first letter has nothing to prepare.
        // A quarter of the size: blurred it looks the same and costs a sixteenth.
        Item {
            anchors.centerIn: parent
            height: Math.ceil(root.height / 4)
            // The blur fades towards the edges of the picture.
            scale: 4.16
            width: Math.ceil(root.width / 4)

            Image {
                id: small

                anchors.fill: parent
                asynchronous: true
                fillMode: Image.PreserveAspectCrop
                source: picture.source
                sourceSize: Qt.size(480, 270)
                visible: false
            }

            MultiEffect {
                anchors.fill: parent
                autoPaddingEnabled: false
                blur: 1
                blurEnabled: true
                blurMax: 16
                source: small
            }
        }

        Image {
            id: picture

            // The software renderer has no effects: there it just stays sharp.
            readonly property bool plain: GraphicsInfo.api === GraphicsInfo.Software

            anchors.fill: parent
            fillMode: Image.PreserveAspectCrop
            opacity: root.gathered && !plain ? 0 : 1
            source: config.background || "background.jpg"
            sourceSize: Qt.size(screen.width, screen.height)

            Behavior on opacity {
                Glide {}
            }
        }

        // As dark as the time needs to be read on this picture, no more.
        Rectangle {
            readonly property real rest: Math.min(0.56, Math.max(0.24, sky.glare * 0.8 - 0.22))

            anchors.fill: parent
            color: root.window
            opacity: root.arrived ? root.gathered ? Math.max(0.52, rest) : rest : 0

            Behavior on opacity {
                Glide {}
            }
        }

        // The light of what the time stands on.
        Canvas {
            id: sky

            property real glare: 0.6

            height: 32
            opacity: 0
            width: 32

            Component.onCompleted: loadImage(picture.source)
            onImageLoaded: requestPaint()
            onPaint: {
                if (!isImageLoaded(picture.source) || root.arrived)
                    return;
                const context = getContext("2d");
                // The whole picture, so large that only that part of it falls inside.
                context.drawImage(picture.source, -width * 0.3 / 0.4, -height * 0.08 / 0.28, width / 0.4, height / 0.28);
                const pixels = context.getImageData(0, 0, width, height).data;
                const sums = [0, 0, 0];
                for (let i = 0; i < pixels.length; i++) {
                    if (i % 4 < 3)
                        sums[i % 4] += pixels[i] / 255;
                }
                const mean = sums.map(sum => sum * 4 / pixels.length);
                glare = (Math.max(...mean) + Math.min(...mean)) / 2;
                root.arrived = true;
            }
        }

        // Without a picture there is nothing to measure.
        Timer {
            interval: 250
            running: true

            onTriggered: root.arrived = true
        }

        MouseArea {
            anchors.fill: parent

            onClicked: {
                power.close();
                input.forceActiveFocus();
            }
        }

        Item {
            anchors.fill: parent
            opacity: root.arrived ? 1 : 0

            Behavior on opacity {
                Glide {}
            }

            Column {
                id: time

                readonly property int size: Math.round(Math.min(Number(config.tamanoReloj) || 248, root.height * 0.23))
                readonly property string family: config.fuente || "Inter"
                readonly property bool own: family === "Inter"
                readonly property real unit: root.height / 1080
                property date now: new Date()

                anchors.horizontalCenter: parent.horizontalCenter
                // On leaving it goes where the bar has its own.
                opacity: root.leaving ? 0 : 1
                scale: root.leaving ? 13 / size : root.typing ? 0.62 : root.arrived ? 1 : 1.06
                topPadding: Math.round(92 * unit)
                transformOrigin: Item.Top
                y: root.leaving ? 0 : root.typing ? Math.round(236 * unit) : 0

                Behavior on opacity {
                    Glide {
                        easing.type: Easing.InQuad
                    }
                }

                Behavior on scale {
                    Glide {}
                }

                Behavior on y {
                    Glide {}
                }

                Timer {
                    interval: 1000
                    repeat: true
                    running: true

                    onTriggered: time.now = new Date()
                }

                Label {
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 26
                    font.weight: Font.DemiBold
                    height: 32
                    text: time.now.toLocaleDateString(Qt.locale(config.idioma || "en"), config.textDate || "dddd d MMMM")
                }

                Label {
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.family: time.own ? "Inter Display" : time.family
                    font.features: ({})
                    font.letterSpacing: time.own ? -0.03 * time.size : 0
                    font.pixelSize: time.size
                    font.weight: Number(config.pesoReloj) || Font.DemiBold
                    height: time.size
                    // The spacing also goes after the last digit.
                    rightPadding: -font.letterSpacing
                    text: Qt.formatTime(time.now, config.reloj24h === "false" ? "h:mm" : "HH:mm")
                }
            }

            // On every screen, since any of them may have the keyboard.
            Column {
                id: entry

                anchors.horizontalCenter: parent.horizontalCenter
                opacity: primaryScreen && !root.leaving ? 1 : 0
                width: Math.min(760, root.width - root.margin * 2)
                y: root.gathered ? Math.round(548 * time.unit) : root.height - height - 64

                Behavior on opacity {
                    NumberAnimation {
                        duration: root.fast
                    }
                }

                Behavior on y {
                    enabled: root.arrived

                    Glide {}
                }

                Icon {
                    anchors.horizontalCenter: parent.horizontalCenter
                    name: "mac"
                    size: 64
                }

                Item {
                    height: 72
                    width: parent.width

                    // Only for the keyboard. Its cursor stays at the end, where the bar is.
                    TextInput {
                        id: input

                        Accessible.name: config.textPassword || "Password"
                        Accessible.passwordEdit: true
                        Accessible.role: Accessible.EditableText
                        activeFocusOnTab: true
                        anchors.fill: parent
                        cursorVisible: false
                        echoMode: TextInput.Password
                        focus: true
                        inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
                        opacity: 0
                        readOnly: root.checking
                        selectByMouse: false

                        onAccepted: root.submit()
                        onCursorPositionChanged: {
                            if (cursorPosition !== length)
                                cursorPosition = length;
                        }
                        onTextEdited: root.password = text

                        // Typing breaks the binding of `text`.
                        Binding {
                            property: "text"
                            target: input
                            value: root.password
                        }
                    }

                    Row {
                        id: letters

                        property real offset
                        readonly property int count: root.password.length
                        readonly property real cell: Math.min(24, (parent.width - 16) / Math.max(1, count))

                        anchors.centerIn: parent
                        anchors.horizontalCenterOffset: offset
                        height: 32
                        opacity: input.selectedText ? 0.5 : 1

                        Label {
                            anchors.verticalCenter: parent.verticalCenter
                            font.pixelSize: 24
                            text: root.password
                            visible: root.revealed
                            width: Math.min(implicitWidth, entry.width - 16)
                        }

                        // A list and not a number: with a number, one more letter would make them all again.
                        Repeater {
                            model: ListModel {
                                id: dots
                            }

                            Item {
                                // While it is checked, the bar swallows them.
                                readonly property bool shown: ready && !root.checking && !root.leaving
                                property bool ready

                                height: parent.height
                                opacity: shown ? 1 : 0
                                visible: !root.revealed
                                width: shown ? letters.cell : 0

                                Component.onCompleted: ready = true

                                Behavior on opacity {
                                    NumberAnimation {
                                        duration: root.normal
                                    }
                                }

                                Behavior on width {
                                    NumberAnimation {
                                        duration: root.normal
                                        easing.type: Easing.OutQuint
                                    }
                                }

                                Rectangle {
                                    anchors.centerIn: parent
                                    color: root.text
                                    height: width
                                    radius: width / 2
                                    width: Math.min(12, letters.cell * 0.7)
                                }
                            }
                        }

                        Connections {
                            function onPasswordChanged(): void {
                                while (dots.count > root.password.length)
                                    dots.remove(dots.count - 1);
                                while (dots.count < root.password.length)
                                    dots.append({});
                            }

                            target: root
                        }

                        Item {
                            height: parent.height
                            width: 16

                            Rectangle {
                                id: bar

                                anchors.centerIn: parent
                                color: root.wrong ? root.critical : root.cursor
                                height: parent.height
                                radius: 3
                                width: 6

                                Behavior on color {
                                    ColorAnimation {
                                        duration: root.fast
                                    }
                                }

                                // While the password is checked, it breathes.
                                SequentialAnimation {
                                    loops: Animation.Infinite
                                    running: root.animated && root.checking

                                    onStopped: bar.opacity = 1

                                    Breath {
                                        duration: 450
                                        to: 0.35
                                    }

                                    Breath {
                                        duration: 450
                                        to: 1
                                    }
                                }

                                // A few seconds and it stays lit: nothing is drawn while nobody is there.
                                SequentialAnimation {
                                    id: blink

                                    loops: 12
                                    running: root.animated && !root.checking

                                    onStopped: bar.opacity = 1

                                    PauseAnimation {
                                        duration: 600
                                    }

                                    Breath {
                                        to: 0
                                    }

                                    PauseAnimation {
                                        duration: 260
                                    }

                                    Breath {
                                        to: 1
                                    }
                                }

                                Connections {
                                    function onPasswordChanged(): void {
                                        bar.opacity = 1;
                                        if (root.animated)
                                            blink.restart();
                                    }

                                    target: root
                                }
                            }
                        }
                    }
                }

                Row {
                    id: notes

                    // What it says; when it changes, the new text fades in instead of jumping.
                    readonly property string says: [root.wrong, root.locked, keyboard.capsLock, root.checking, root.typing, input.length > 0].join()

                    anchors.horizontalCenter: parent.horizontalCenter
                    height: 28
                    spacing: 16

                    onSaysChanged: fresh.restart()

                    NumberAnimation {
                        id: fresh

                        duration: root.glide
                        from: 0
                        property: "opacity"
                        target: notes
                        to: 1
                    }

                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        font.pixelSize: 15
                        text: config.textHint || "Type your password"
                        visible: !root.typing && !root.leaving && !keyboard.capsLock
                    }

                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        color: root.criticalText
                        font.pixelSize: 15
                        text: root.locked ? (config.textLocked || "Too many attempts: wait {0} min").replace("{0}", root.locked) : config.textWrong || "Wrong password"
                        visible: root.wrong
                    }

                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        color: root.warning
                        font.pixelSize: 15
                        text: config.textCaps || "Caps Lock is on"
                        visible: keyboard.capsLock && !root.checking
                    }

                    Pressable {
                        id: show

                        color: down ? "#2effffff" : over ? root.pressed : root.control
                        implicitHeight: 28
                        implicitWidth: showText.implicitWidth + 24
                        label: showText.text
                        visible: input.length > 0 && !root.checking

                        onClicked: {
                            root.revealed = !root.revealed;
                            input.forceActiveFocus();
                        }

                        Label {
                            id: showText

                            anchors.centerIn: parent
                            text: root.revealed ? config.textHide || "Hide" : config.textShow || "Show"
                        }
                    }
                }

                SequentialAnimation {
                    id: shake

                    Nudge {
                        to: -10
                    }

                    Nudge {
                        to: 8
                    }

                    Nudge {
                        to: -4
                    }

                    Nudge {
                        to: 0
                    }
                }
            }

            Item {
                anchors.fill: parent
                enabled: root.resting
                opacity: root.resting ? 1 : 0
                visible: primaryScreen && opacity > 0

                Behavior on opacity {
                    NumberAnimation {
                        duration: root.fast
                    }
                }

                // Where the lock screen has the music: who comes in and to what, if there is a choice.
                Row {
                    anchors.bottom: parent.bottom
                    anchors.left: parent.left
                    anchors.margins: root.margin
                    spacing: 8

                    Pick {
                        text: root.field(users, root.user, "realName") || root.userName
                        visible: users.count > 1

                        onClicked: {
                            root.user = (root.user + 1) % users.count;
                            input.forceActiveFocus();
                        }
                    }

                    Pick {
                        text: root.field(sessions, root.session, "name")
                        visible: sessions.count > 1

                        onClicked: {
                            root.sessionChosen = true;
                            root.session = (root.session + 1) % sessions.count;
                            input.forceActiveFocus();
                        }
                    }

                    Pick {
                        text: String(keyboard.layouts[keyboard.currentLayout]?.shortName ?? "").toUpperCase()
                        visible: keyboard.layouts.length > 1

                        onClicked: {
                            keyboard.currentLayout = (keyboard.currentLayout + 1) % keyboard.layouts.length;
                            input.forceActiveFocus();
                        }
                    }
                }

                // One button; what cannot be undone is pressed twice.
                Column {
                    id: power

                    property bool open

                    function close(): void {
                        open = false;
                        root.asking = "";
                    }

                    function press(action: string): void {
                        if (action !== "suspend" && root.asking !== action) {
                            root.asking = action;
                            return;
                        }
                        close();
                        sddm[action]();
                    }

                    anchors.bottom: parent.bottom
                    anchors.margins: root.margin
                    anchors.right: parent.right
                    spacing: 8

                    Rectangle {
                        anchors.right: parent.right
                        border.color: root.line
                        color: root.raised
                        height: options.height + 12
                        opacity: power.open ? 1 : 0
                        radius: 10
                        visible: opacity > 0
                        width: options.width + 12

                        Behavior on opacity {
                            NumberAnimation {
                                duration: root.animated ? power.open ? 320 : 220 : 0
                            }
                        }

                        Column {
                            id: options

                            x: 6
                            y: 6

                            Option {
                                action: "suspend"
                                icon: "moon"
                                text: config.textSuspend || "Suspend"
                                visible: sddm.canSuspend
                            }

                            Option {
                                action: "reboot"
                                again: config.textRebootAgain || "Press again to restart"
                                icon: "refresh"
                                text: config.textReboot || "Restart"
                                visible: sddm.canReboot
                            }

                            Option {
                                action: "powerOff"
                                again: config.textPowerOffAgain || "Press again to shut down"
                                icon: "power"
                                text: config.textPowerOff || "Shut down"
                                visible: sddm.canPowerOff
                            }
                        }
                    }

                    Rectangle {
                        anchors.right: parent.right
                        border.color: root.line
                        color: Qt.alpha(root.raised, 0.86)
                        height: 44
                        radius: 10
                        width: 44

                        Pressable {
                            anchors.centerIn: parent
                            color: down ? root.pressed : over || power.open ? root.control : "transparent"
                            implicitHeight: 36
                            implicitWidth: 36
                            label: config.textPower || "Power"

                            onClicked: {
                                if (power.open)
                                    power.close();
                                else
                                    power.open = true;
                            }

                            Icon {
                                anchors.centerIn: parent
                                name: "power"
                                opacity: power.open || parent.over ? 1 : 0.7
                                size: 18

                                Behavior on opacity {
                                    NumberAnimation {
                                        duration: root.fast
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    component Glide: NumberAnimation {
        duration: root.glide
        easing.type: Easing.OutQuint
    }

    component Breath: NumberAnimation {
        duration: 250
        easing.type: Easing.InOutSine
        property: "opacity"
        target: bar
    }

    component Nudge: NumberAnimation {
        duration: 70
        easing.type: Easing.InOutQuad
        property: "offset"
        target: letters
    }

    component Label: Text {
        color: root.text
        elide: Text.ElideRight
        font.family: "Inter"
        font.features: ({
                "tnum": 1
            })
        font.pixelSize: 13
        textFormat: Text.PlainText
        verticalAlignment: Text.AlignVCenter
    }

    component Icon: Image {
        required property string name
        property int size: 16

        fillMode: Image.PreserveAspectFit
        height: size
        source: `${name}.svg`
        // Twice the size, for screens with more pixels.
        sourceSize: Qt.size(size * 2, size * 2)
        width: size
    }

    component Pressable: Rectangle {
        id: pressable

        required property string label
        readonly property bool over: mouse.containsMouse
        readonly property bool down: mouse.pressed

        signal clicked

        Accessible.name: label
        Accessible.role: Accessible.Button
        Accessible.onPressAction: clicked()
        activeFocusOnTab: true
        border.color: activeFocus ? root.text : "transparent"
        border.width: 2
        radius: 6
        scale: down ? 0.94 : 1

        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()

        Behavior on scale {
            Glide {
                duration: root.normal
            }
        }

        Behavior on color {
            ColorAnimation {
                duration: root.fast
            }
        }

        MouseArea {
            id: mouse

            anchors.fill: parent
            hoverEnabled: true

            onClicked: pressable.clicked()
        }
    }

    component Pick: Rectangle {
        id: pick

        property alias text: pickText.text

        signal clicked

        border.color: root.line
        color: Qt.alpha(root.raised, 0.86)
        height: 44
        radius: 10
        width: button.width + 8

        Pressable {
            id: button

            anchors.centerIn: parent
            color: down ? root.pressed : over ? root.control : "transparent"
            height: 36
            label: pickText.text
            width: pickText.implicitWidth + 24

            onClicked: pick.clicked()

            Label {
                id: pickText

                anchors.centerIn: parent
                font.pixelSize: 15
            }
        }
    }

    component Option: Rectangle {
        id: option

        required property string action
        required property string icon
        required property string text
        property string again: text
        readonly property bool asked: root.asking === action

        Accessible.name: optionText.text
        Accessible.role: Accessible.Button
        Accessible.onPressAction: power.press(action)
        activeFocusOnTab: true
        border.color: activeFocus ? root.text : "transparent"
        border.width: 2
        color: asked ? root.danger : optionMouse.pressed ? root.pressed : optionMouse.containsMouse ? root.hover : "transparent"
        height: 44
        radius: 6
        width: 292

        Keys.onReturnPressed: power.press(action)
        Keys.onSpacePressed: power.press(action)

        Behavior on color {
            ColorAnimation {
                duration: root.fast
            }
        }

        Icon {
            id: optionIcon

            anchors.verticalCenter: parent.verticalCenter
            name: option.icon
            size: 18
            x: 12
        }

        Label {
            id: optionText

            anchors.left: optionIcon.right
            anchors.leftMargin: 12
            anchors.right: parent.right
            anchors.rightMargin: 12
            anchors.verticalCenter: parent.verticalCenter
            font.pixelSize: 15
            text: option.asked ? option.again : option.text
        }

        MouseArea {
            id: optionMouse

            anchors.fill: parent
            hoverEnabled: true

            onClicked: power.press(option.action)
        }
    }
}
