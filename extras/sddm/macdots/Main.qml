// MacDots · pantalla de inicio de sesión (SDDM, Qt 6).
// Mismo lenguaje que la shell: negro, texto claro y blanco lo que está elegido.
// La M del fondo queda a la derecha; todo lo demás va a la izquierda.
import QtQuick

Rectangle {
    id: root
    width: 1920
    height: 1080
    color: "#03060c"

    readonly property real u: Math.max(0.75, Math.min(width / 1920, height / 1080))
    readonly property string idioma: config.idioma || "es"
    property int usuario: userModel.lastIndex >= 0 ? userModel.lastIndex : 0
    property int sesion: sessionModel.lastIndex >= 0 ? sessionModel.lastIndex : 0
    property string fallo: ""

    Image {
        anchors.fill: parent
        source: config.background || "background.jpg"
        fillMode: Image.PreserveAspectCrop
        horizontalAlignment: Image.AlignRight
        asynchronous: true
    }
    Rectangle {
        width: parent.width * 0.55
        height: parent.height
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0.0; color: "#e603060c" }
            GradientStop { position: 1.0; color: "#0003060c" }
        }
    }

    // Nombres de usuarios y sesiones: los modelos de SDDM solo se leen así.
    Instantiator {
        id: usuarios
        model: userModel
        delegate: QtObject { property string nombre: model.name }
    }
    Instantiator {
        id: sesiones
        model: sessionModel
        delegate: QtObject { property string nombre: model.name }
    }
    function nombreDe(lista, i) {
        const o = lista.count > i ? lista.objectAt(i) : null
        return o ? o.nombre : ""
    }
    function entrar() {
        root.fallo = ""
        sddm.login(nombreDe(usuarios, root.usuario) || userModel.lastUser, clave.text, root.sesion)
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            root.fallo = config.textWrong || "Contraseña incorrecta"
            clave.text = ""
            clave.forceActiveFocus()
        }
    }

    property date ahora: new Date()
    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: root.ahora = new Date()
    }

    component Boton: Rectangle {
        id: boton
        property alias texto: etiqueta.text
        signal pulsado
        width: Math.max(110 * root.u, etiqueta.implicitWidth + 32 * root.u)
        height: 40 * root.u
        radius: 10 * root.u
        color: raton.containsMouse || activeFocus ? "#ededed" : "#e60d0d10"
        border.color: "#1fffffff"
        activeFocusOnTab: true
        Keys.onReturnPressed: boton.pulsado()
        Keys.onSpacePressed: boton.pulsado()
        Text {
            id: etiqueta
            anchors.centerIn: parent
            font.family: "Inter"
            font.pixelSize: 15 * root.u
            color: raton.containsMouse || boton.activeFocus ? "#0a0a0a" : "#d4d4d4"
        }
        MouseArea {
            id: raton
            anchors.fill: parent
            hoverEnabled: true
            onClicked: boton.pulsado()
        }
    }

    Column {
        x: parent.width * 0.08
        anchors.verticalCenter: parent.verticalCenter
        width: 380 * root.u
        spacing: 18 * root.u

        Text {
            text: Qt.formatDateTime(root.ahora, "HH:mm")
            font.family: "Inter"
            font.pixelSize: 110 * root.u
            font.weight: Font.Light
            color: "#ededed"
        }
        Text {
            text: root.ahora.toLocaleDateString(Qt.locale(root.idioma), Locale.LongFormat)
            font.family: "Inter"
            font.pixelSize: 18 * root.u
            color: "#a0a0a0"
        }
        Item { width: 1; height: 20 * root.u }
        Image {
            source: config.logo || "logo.png"
            width: 84 * root.u
            height: width
        }
        // Con varios usuarios, el nombre cambia al pulsarlo.
        Boton {
            texto: nombreDe(usuarios, root.usuario) || userModel.lastUser
            onPulsado: if (usuarios.count > 1) root.usuario = (root.usuario + 1) % usuarios.count
        }
        Rectangle {
            width: parent.width
            height: 46 * root.u
            radius: 10 * root.u
            color: "#f20d0d10"
            border.color: clave.activeFocus ? "#ededed" : "#1fffffff"
            TextInput {
                id: clave
                anchors.fill: parent
                anchors.margins: 14 * root.u
                verticalAlignment: TextInput.AlignVCenter
                echoMode: TextInput.Password
                passwordCharacter: "•"
                color: "#ededed"
                selectionColor: "#ededed"
                selectedTextColor: "#0a0a0a"
                font.family: "Inter"
                font.pixelSize: 16 * root.u
                focus: true
                clip: true
                activeFocusOnTab: true
                onAccepted: root.entrar()
                Text {
                    anchors.fill: parent
                    verticalAlignment: Text.AlignVCenter
                    visible: clave.text === ""
                    text: config.textPassword || "Introduce tu contraseña"
                    font: clave.font
                    color: "#6b6b6b"
                }
            }
        }
        Text {
            height: 18 * root.u
            text: root.fallo !== "" ? root.fallo
                : keyboard.capsLock ? (config.textCaps || "Bloq Mayús activado") : ""
            font.family: "Inter"
            font.pixelSize: 14 * root.u
            color: root.fallo !== "" ? "#e5484d" : "#d4a72c"
        }
    }

    Row {
        x: parent.width * 0.08
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 48 * root.u
        spacing: 10 * root.u
        Boton {
            texto: nombreDe(sesiones, root.sesion)
            onPulsado: root.sesion = (root.sesion + 1) % Math.max(1, sesiones.count)
        }
        Boton {
            visible: sddm.canSuspend
            texto: config.textSuspend || "Suspender"
            onPulsado: sddm.suspend()
        }
        Boton {
            visible: sddm.canReboot
            texto: config.textReboot || "Reiniciar"
            onPulsado: sddm.reboot()
        }
        Boton {
            visible: sddm.canPowerOff
            texto: config.textPowerOff || "Apagar"
            onPulsado: sddm.powerOff()
        }
    }

    Component.onCompleted: {
        // Sin sesión recordada, Hyprland.
        if (sessionModel.lastIndex < 0 || nombreDe(sesiones, root.sesion) === "") {
            for (let i = 0; i < sesiones.count; i++) {
                if (nombreDe(sesiones, i) === "Hyprland") root.sesion = i
            }
        }
        clave.forceActiveFocus()
    }
}
