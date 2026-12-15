// MacDots · pantalla de inicio de sesión (SDDM, Qt 6).
// La misma pieza que la pantalla de bloqueo: hora arriba, tú y tu contraseña
// abajo en el centro, la sesión a la izquierda y el apagado a la derecha.
import QtQuick

Rectangle {
    id: root
    width: 1920
    height: 1080
    color: "#03060c"

    readonly property real u: Math.max(0.75, Math.min(width / 1920, height / 1080))
    readonly property string idioma: config.idioma || "es"
    readonly property string iconos: "JetBrainsMono Nerd Font"
    // Letra, tamaño y grosor del reloj: los mismos que la pantalla de bloqueo (Ajustes).
    readonly property string fuente: config.fuente || "Inter"
    readonly property int tamanoReloj: Number(config.tamanoReloj) || 160
    readonly property int pesoReloj: Number(config.pesoReloj) || 300
    property int usuario: userModel.lastIndex >= 0 ? userModel.lastIndex : 0
    property int sesion: sessionModel.lastIndex >= 0 ? sessionModel.lastIndex : 0
    property string fallo: ""
    property string confirmar: ""

    Image {
        anchors.fill: parent
        source: config.background || "background.jpg"
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
    }
    // Oscurecido uniforme, como en el bloqueo: se lee bien sobre cualquier fondo.
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: "#7a000000" }
            GradientStop { position: 0.45; color: "#57000000" }
            GradientStop { position: 1.0; color: "#70000000" }
        }
    }

    // Nombres, fotos y sesiones: los modelos de SDDM solo se leen así.
    Instantiator {
        id: usuarios
        model: userModel
        delegate: QtObject {
            property string nombre: model.name
            property string real: model.realName
            property string foto: model.icon
        }
    }
    Instantiator {
        id: sesiones
        model: sessionModel
        delegate: QtObject { property string nombre: model.name }
    }
    function de(lista, i, campo) {
        const o = lista.count > i ? lista.objectAt(i) : null
        return o ? o[campo] : ""
    }
    function entrar() {
        root.fallo = ""
        sddm.login(de(usuarios, root.usuario, "nombre") || userModel.lastUser, clave.text, root.sesion)
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            root.fallo = config.textWrong || "Contraseña incorrecta"
            clave.text = ""
            clave.forceActiveFocus()
            sacudida.restart()
        }
    }

    property date ahora: new Date()
    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: root.ahora = new Date()
    }

    // Botón redondo con un icono (apagar, reiniciar, sesión…).
    component Redondo: Rectangle {
        id: boton
        property alias icono: glifo.text
        signal pulsado
        width: 38 * root.u
        height: width
        radius: width / 2
        color: raton.containsMouse || activeFocus ? "#33ffffff" : "#47000000"
        activeFocusOnTab: true
        Keys.onReturnPressed: boton.pulsado()
        Keys.onSpacePressed: boton.pulsado()
        Text {
            id: glifo
            anchors.centerIn: parent
            font.family: root.iconos
            font.pixelSize: 15 * root.u
            color: "#ededed"
        }
        MouseArea {
            id: raton
            anchors.fill: parent
            hoverEnabled: true
            onClicked: boton.pulsado()
        }
        Behavior on color { ColorAnimation { duration: 120 } }
    }

    // Hora y fecha
    Column {
        anchors.horizontalCenter: parent.horizontalCenter
        y: 96 * root.u
        spacing: 2 * root.u
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Qt.formatDateTime(root.ahora, "HH:mm")
            font.family: root.fuente
            font.pixelSize: root.tamanoReloj * root.u
            font.weight: root.pesoReloj
            font.letterSpacing: -4 * root.u
            color: "#ededed"
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            // «martes, 15 de diciembre» en español y portugués; el resto, el formato de su idioma.
            text: root.ahora.toLocaleDateString(Qt.locale(root.idioma),
                ["es", "pt"].indexOf(root.idioma) >= 0 ? "dddd, d 'de' MMMM" : "dddd, d MMMM")
            font.family: root.fuente
            font.pixelSize: 20 * root.u
            color: "#c7ffffff"
        }
    }

    // Tú y tu contraseña
    Column {
        id: acceso
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 132 * root.u
        spacing: 12 * root.u

        Rectangle {
            id: avatar
            anchors.horizontalCenter: parent.horizontalCenter
            width: 76 * root.u
            height: width
            radius: width / 2
            color: "#1affffff"
            border.color: "#29ffffff"
            clip: true
            Image {
                id: foto
                anchors.fill: parent
                source: de(usuarios, root.usuario, "foto")
                fillMode: Image.PreserveAspectCrop
                visible: status === Image.Ready
            }
            Text {
                anchors.centerIn: parent
                visible: !foto.visible
                text: (de(usuarios, root.usuario, "nombre") || userModel.lastUser || "?").charAt(0).toUpperCase()
                font.family: root.fuente
                font.pixelSize: 30 * root.u
                font.weight: Font.Medium
                color: "#ededed"
            }
        }
        // Con varios usuarios, pulsar el nombre pasa al siguiente.
        Text {
            id: nombre
            anchors.horizontalCenter: parent.horizontalCenter
            text: (de(usuarios, root.usuario, "real") || de(usuarios, root.usuario, "nombre") || userModel.lastUser)
                + (usuarios.count > 1 ? "  " : "")
            font.family: root.fuente
            font.pixelSize: 20 * root.u
            font.weight: Font.Medium
            color: "#ededed"
            MouseArea {
                anchors.fill: parent
                enabled: usuarios.count > 1
                cursorShape: Qt.PointingHandCursor
                onClicked: root.usuario = (root.usuario + 1) % usuarios.count
            }
        }

        Rectangle {
            id: campo
            anchors.horizontalCenter: parent.horizontalCenter
            width: 300 * root.u
            height: 42 * root.u
            radius: height / 2
            color: clave.activeFocus ? "#29ffffff" : "#1fffffff"
            border.color: root.fallo !== "" ? "#b3ff786e" : clave.activeFocus ? "#4dffffff" : "#24ffffff"
            Behavior on color { ColorAnimation { duration: 160 } }
            SequentialAnimation {
                id: sacudida
                NumberAnimation { target: campo; property: "anchors.horizontalCenterOffset"; to: 10; duration: 60 }
                NumberAnimation { target: campo; property: "anchors.horizontalCenterOffset"; to: -10; duration: 60 }
                NumberAnimation { target: campo; property: "anchors.horizontalCenterOffset"; to: 6; duration: 60 }
                NumberAnimation { target: campo; property: "anchors.horizontalCenterOffset"; to: 0; duration: 60 }
            }
            TextInput {
                id: clave
                anchors.left: parent.left
                anchors.right: ir.left
                anchors.verticalCenter: parent.verticalCenter
                anchors.leftMargin: 16 * root.u
                anchors.rightMargin: 8 * root.u
                echoMode: TextInput.Password
                passwordCharacter: "•"
                color: "#ededed"
                selectionColor: "#ededed"
                selectedTextColor: "#0a0a0a"
                font.family: root.fuente
                font.pixelSize: 15 * root.u
                focus: true
                clip: true
                activeFocusOnTab: true
                onAccepted: root.entrar()
                onTextChanged: if (text !== "") root.fallo = ""
                Text {
                    anchors.fill: parent
                    verticalAlignment: Text.AlignVCenter
                    visible: clave.text === ""
                    text: config.textPassword || "Contraseña"
                    font: clave.font
                    color: "#a6ffffff"
                }
            }
            Rectangle {
                id: ir
                anchors.right: parent.right
                anchors.rightMargin: 4 * root.u
                anchors.verticalCenter: parent.verticalCenter
                width: 34 * root.u
                height: width
                radius: width / 2
                color: clave.text !== "" ? "#ffffff" : "#24ffffff"
                Text {
                    anchors.centerIn: parent
                    text: ""
                    font.family: root.iconos
                    font.pixelSize: 14 * root.u
                    color: clave.text !== "" ? "#0b0b0c" : "#bfffffff"
                }
                MouseArea {
                    anchors.fill: parent
                    onClicked: root.entrar()
                }
            }
        }
        // Una sola línea: solo dice algo cuando hay algo que decir.
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            height: 18 * root.u
            text: root.fallo !== "" ? root.fallo
                : keyboard.capsLock ? (config.textCaps || "Bloq Mayús activado") : ""
            font.family: root.fuente
            font.pixelSize: 14 * root.u
            color: root.fallo !== "" ? "#ff9a90" : "#b3ffffff"
        }
    }

    // Sesión (Hyprland, otras): abajo a la izquierda; pulsar pasa a la siguiente.
    Rectangle {
        anchors.left: parent.left
        anchors.bottom: parent.bottom
        anchors.leftMargin: 48 * root.u
        anchors.bottomMargin: 36 * root.u
        height: 38 * root.u
        width: textoSesion.implicitWidth + 32 * root.u
        radius: height / 2
        color: ratonSesion.containsMouse ? "#33ffffff" : "#47000000"
        visible: sesiones.count > 0
        Text {
            id: textoSesion
            anchors.centerIn: parent
            text: de(sesiones, root.sesion, "nombre") + (sesiones.count > 1 ? "  " : "")
            font.family: root.fuente
            font.pixelSize: 14 * root.u
            color: "#d9ffffff"
        }
        MouseArea {
            id: ratonSesion
            anchors.fill: parent
            hoverEnabled: true
            onClicked: root.sesion = (root.sesion + 1) % Math.max(1, sesiones.count)
        }
    }

    // Apagado: abajo a la derecha, con confirmación en el mismo sitio.
    Row {
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.rightMargin: 48 * root.u
        anchors.bottomMargin: 36 * root.u
        spacing: 6 * root.u
        visible: root.confirmar === ""
        Redondo { visible: sddm.canSuspend; icono: ""; onPulsado: sddm.suspend() }
        Redondo { visible: sddm.canReboot; icono: ""; onPulsado: root.confirmar = "reboot" }
        Redondo { visible: sddm.canPowerOff; icono: ""; onPulsado: root.confirmar = "poweroff" }
    }
    Rectangle {
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.rightMargin: 48 * root.u
        anchors.bottomMargin: 36 * root.u
        visible: root.confirmar !== ""
        height: 38 * root.u
        width: filaConfirmar.implicitWidth + 18 * root.u
        radius: height / 2
        color: "#66000000"
        Row {
            id: filaConfirmar
            anchors.verticalCenter: parent.verticalCenter
            anchors.left: parent.left
            anchors.leftMargin: 14 * root.u
            spacing: 8 * root.u
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: root.confirmar === "reboot" ? (config.textReboot || "Reiniciar") + "?" : (config.textPowerOff || "Apagar") + "?"
                font.family: root.fuente
                font.pixelSize: 14 * root.u
                color: "#ededed"
            }
            Rectangle {
                width: 30 * root.u; height: width; radius: width / 2
                color: "#ffffff"
                Text { anchors.centerIn: parent; text: ""; font.family: root.iconos; font.pixelSize: 13 * root.u; color: "#0b0b0c" }
                MouseArea { anchors.fill: parent; onClicked: root.confirmar === "reboot" ? sddm.reboot() : sddm.powerOff() }
            }
            Rectangle {
                width: 30 * root.u; height: width; radius: width / 2
                color: "#29ffffff"
                Text { anchors.centerIn: parent; text: ""; font.family: root.iconos; font.pixelSize: 13 * root.u; color: "#ededed" }
                MouseArea { anchors.fill: parent; onClicked: { root.confirmar = ""; clave.forceActiveFocus() } }
            }
        }
    }

    Keys.onEscapePressed: { root.confirmar = ""; clave.forceActiveFocus() }

    Component.onCompleted: {
        // Sin sesión recordada, Hyprland.
        if (sessionModel.lastIndex < 0 || de(sesiones, root.sesion, "nombre") === "") {
            for (let i = 0; i < sesiones.count; i++) {
                if (de(sesiones, i, "nombre") === "Hyprland") root.sesion = i
            }
        }
        clave.forceActiveFocus()
    }
}
