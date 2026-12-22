// MacDots · pantalla de inicio de sesión (SDDM, Qt 6).
// La misma pieza que la pantalla de bloqueo: reloj fino y fecha arriba, tú y tu
// contraseña abajo en el centro, la sesión a la izquierda y la energía a la derecha.
// Entrada escalonada: el fondo baja de un desenfoque fuerte al final con un zoom
// lento y cada bloque sube y aparece. Solo el fondo se anima a pantalla completa.
import QtQuick
import QtQuick.Effects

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
    readonly property var curva: [0.16, 1, 0.3, 1, 1, 1]
    property int usuario: userModel.lastIndex >= 0 ? userModel.lastIndex : 0
    property int sesion: sessionModel.lastIndex >= 0 ? sessionModel.lastIndex : 0
    property bool sesionElegida: false
    property string fallo: ""
    property string confirmar: ""
    property bool entrando: false
    property bool comprobando: false

    // Fondo: del desenfoque fuerte al final, con un zoom lento (Ken Burns muy sutil).
    Image {
        id: fondo
        anchors.fill: parent
        source: config.background || "background.jpg"
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        visible: false
        layer.enabled: true
    }
    MultiEffect {
        id: fondoFx
        source: fondo
        anchors.fill: parent
        autoPaddingEnabled: false
        blurEnabled: true
        blurMax: 48
        blur: 1.0
        transformOrigin: Item.Center
        scale: 1.08
        NumberAnimation on blur {
            running: fondo.status === Image.Ready
            from: 1.0; to: 0.35; duration: 1500
            easing.type: Easing.OutCubic
        }
        NumberAnimation on scale {
            running: fondo.status === Image.Ready
            from: 1.08; to: 1.0; duration: 9000
            easing.type: Easing.OutQuad
        }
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
        // Hyprland por defecto si existe, salvo que el usuario elija otra.
        onObjectAdded: (i, o) => {
            if (!root.sesionElegida && /hyprland/i.test(o.nombre)) root.sesion = i
        }
    }
    function de(lista, i, campo) {
        const o = lista.count > i ? lista.objectAt(i) : null
        return o ? o[campo] : ""
    }
    readonly property string nombreUsuario: de(usuarios, usuario, "nombre") || userModel.lastUser
    readonly property string nombreMostrado: de(usuarios, usuario, "real") || nombreUsuario
    function entrar() {
        if (root.comprobando || clave.text.length === 0) return
        root.fallo = ""
        root.comprobando = true
        sddm.login(root.nombreUsuario, clave.text, root.sesion)
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            root.comprobando = false
            root.fallo = config.textWrong || "Contraseña incorrecta"
            clave.text = ""
            clave.forceActiveFocus()
            sacudida.restart()
        }
        function onLoginSucceeded() { salida.start() }
    }

    property date ahora: new Date()
    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: root.ahora = new Date()
    }

    // Bloque que sube y aparece con un retraso propio.
    component Sube: Item {
        id: bloque
        property int retraso: 0
        property real t: 0
        opacity: t * (root.entrando ? 0 : 1)
        transform: Translate { y: (1 - bloque.t) * 34 * root.u }
        SequentialAnimation {
            running: true
            PauseAnimation { duration: bloque.retraso }
            NumberAnimation {
                target: bloque; property: "t"; from: 0; to: 1; duration: 900
                easing.type: Easing.BezierSpline; easing.bezierCurve: root.curva
            }
        }
    }

    // Botón redondo con un icono (apagar, reiniciar, sesión…).
    component Redondo: Rectangle {
        id: boton
        property alias icono: glifo.text
        property bool activo: false
        signal pulsado
        width: 38 * root.u
        height: width
        radius: width / 2
        color: activo ? "#ffffff" : raton.containsMouse || activeFocus ? "#33ffffff" : "#47000000"
        activeFocusOnTab: true
        Keys.onReturnPressed: boton.pulsado()
        Keys.onSpacePressed: boton.pulsado()
        Text {
            id: glifo
            anchors.centerIn: parent
            font.family: root.iconos
            font.pixelSize: 15 * root.u
            color: boton.activo ? "#0b0b0c" : "#ededed"
        }
        MouseArea {
            id: raton
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: boton.pulsado()
        }
        Behavior on color { ColorAnimation { duration: 120 } }
    }

    // Todo el contenido, para poder desvanecerlo al entrar.
    Item {
        id: escena
        anchors.fill: parent

        // Hora y fecha
        Sube {
            retraso: 250
            anchors.horizontalCenter: parent.horizontalCenter
            y: 96 * root.u
            width: reloj.width
            height: reloj.height + fecha.height
            Text {
                id: reloj
                anchors.horizontalCenter: parent.horizontalCenter
                text: Qt.formatTime(root.ahora, "hh:mm")
                color: "#ffffff"
                font.family: root.fuente
                font.pixelSize: root.tamanoReloj * root.u
                font.weight: root.pesoReloj
                font.letterSpacing: -4 * root.u
                font.features: { "tnum": 1 }
                style: Text.Outline
                styleColor: "#10000000"
            }
            Text {
                id: fecha
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.top: reloj.bottom
                anchors.topMargin: -8 * root.u
                text: Qt.locale(root.idioma).toString(root.ahora,
                    root.idioma === "es" ? "dddd, d 'de' MMMM" : "dddd, d MMMM")
                color: "#c7ffffff"
                font.family: root.fuente
                font.pixelSize: 18 * root.u
            }
        }

        // Usuario, contraseña y estado
        Sube {
            id: centro
            retraso: 520
            anchors.horizontalCenter: parent.horizontalCenter
            y: parent.height - height - 150 * root.u
            width: 300 * root.u
            height: columna.height

            Column {
                id: columna
                width: parent.width
                spacing: 10 * root.u

                Item {
                    id: avatar
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 78 * root.u
                    height: width
                    Rectangle {
                        id: marco
                        anchors.fill: parent
                        radius: width / 2
                        color: "#1affffff"
                        border.color: "#29ffffff"
                    }
                    Image {
                        id: foto
                        anchors.fill: parent
                        source: root.de(usuarios, root.usuario, "foto")
                        fillMode: Image.PreserveAspectCrop
                        sourceSize: Qt.size(width * 2, height * 2)
                        visible: false
                        layer.enabled: status === Image.Ready
                    }
                    Rectangle {
                        id: mascara
                        anchors.fill: parent
                        radius: width / 2
                        visible: false
                        layer.enabled: true
                    }
                    MultiEffect {
                        anchors.fill: parent
                        source: foto
                        visible: foto.status === Image.Ready
                        maskEnabled: true
                        maskSource: mascara
                    }
                    Text {
                        anchors.centerIn: parent
                        visible: foto.status !== Image.Ready
                        text: (root.nombreMostrado || "?").charAt(0).toUpperCase()
                        color: "#ffffff"
                        font.family: root.fuente
                        font.pixelSize: 30 * root.u
                        font.weight: Font.Medium
                    }
                    MouseArea {
                        anchors.fill: parent
                        enabled: usuarios.count > 1
                        cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                        onClicked: { root.usuario = (root.usuario + 1) % usuarios.count; clave.forceActiveFocus() }
                    }
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: root.nombreMostrado
                    color: "#ffffff"
                    font.family: root.fuente
                    font.pixelSize: 18 * root.u
                    font.weight: Font.Medium
                }

                // Campo en píldora translúcida con el botón flecha.
                Rectangle {
                    id: pildora
                    width: parent.width
                    height: 42 * root.u
                    radius: height / 2
                    color: clave.activeFocus ? "#29ffffff" : "#1fffffff"
                    border.width: 1
                    border.color: root.fallo ? "#b3ff786e" : clave.activeFocus ? "#4dffffff" : "#24ffffff"
                    opacity: root.comprobando ? 0.7 : 1
                    Behavior on color { ColorAnimation { duration: 160 } }
                    Behavior on border.color { ColorAnimation { duration: 160 } }
                    transform: Translate { id: temblor }
                    SequentialAnimation {
                        id: sacudida
                        NumberAnimation { target: temblor; property: "x"; to: -14 * root.u; duration: 50 }
                        NumberAnimation { target: temblor; property: "x"; to: 14 * root.u; duration: 80 }
                        NumberAnimation { target: temblor; property: "x"; to: -9 * root.u; duration: 80 }
                        NumberAnimation { target: temblor; property: "x"; to: 5 * root.u; duration: 70 }
                        NumberAnimation { target: temblor; property: "x"; to: 0; duration: 60 }
                    }
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        x: 16 * root.u
                        visible: clave.text.length === 0
                        text: config.textPassword || "Contraseña"
                        color: "#8cffffff"
                        font.family: root.fuente
                        font.pixelSize: 14 * root.u
                    }
                    TextInput {
                        id: clave
                        anchors.verticalCenter: parent.verticalCenter
                        x: 16 * root.u
                        width: parent.width - 62 * root.u
                        echoMode: TextInput.Password
                        passwordCharacter: "•"
                        color: "#ffffff"
                        selectionColor: "#66ffffff"
                        font.family: root.fuente
                        font.pixelSize: 14 * root.u
                        clip: true
                        focus: true
                        enabled: !root.comprobando
                        onTextChanged: if (text.length) root.fallo = ""
                        onAccepted: root.entrar()
                    }
                    Rectangle {
                        id: ir
                        readonly property bool listo: clave.text.length > 0
                        anchors.right: parent.right
                        anchors.rightMargin: 4 * root.u
                        anchors.verticalCenter: parent.verticalCenter
                        width: 34 * root.u
                        height: width
                        radius: width / 2
                        color: listo ? "#ffffff" : "#24ffffff"
                        scale: listo ? 1.0 : 0.94
                        Behavior on color { ColorAnimation { duration: 160 } }
                        Behavior on scale { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
                        Text {
                            anchors.centerIn: parent
                            text: "→"
                            color: ir.listo ? "#0b0b0c" : "#bfffffff"
                            font.family: root.fuente
                            font.pixelSize: 17 * root.u
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.entrar()
                        }
                    }
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    height: 18 * root.u
                    text: root.fallo ? root.fallo : keyboard.capsLock ? (config.textCaps || "Bloq Mayús activado") : ""
                    color: root.fallo ? "#ff9a90" : "#b3ffffff"
                    font.family: root.fuente
                    font.pixelSize: 13 * root.u
                }
            }
        }

        // Abajo a la izquierda: sesión y teclado, discretos.
        Sube {
            retraso: 800
            anchors.left: parent.left
            anchors.bottom: parent.bottom
            anchors.leftMargin: 36 * root.u
            anchors.bottomMargin: 32 * root.u
            width: abajoIzq.width
            height: 38 * root.u
            Row {
                id: abajoIzq
                spacing: 8 * root.u
                anchors.verticalCenter: parent.verticalCenter
                Rectangle {
                    visible: sesiones.count > 1
                    width: txtSesion.width + 28 * root.u
                    height: 30 * root.u
                    radius: height / 2
                    color: rSesion.containsMouse ? "#33ffffff" : "#47000000"
                    Behavior on color { ColorAnimation { duration: 120 } }
                    Text {
                        id: txtSesion
                        anchors.centerIn: parent
                        text: root.de(sesiones, root.sesion, "nombre")
                        color: "#d9ffffff"
                        font.family: root.fuente
                        font.pixelSize: 12 * root.u
                    }
                    MouseArea {
                        id: rSesion
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: { root.sesionElegida = true; root.sesion = (root.sesion + 1) % sesiones.count }
                    }
                }
                Rectangle {
                    visible: keyboard.layouts.length > 1
                    width: txtTeclado.width + 24 * root.u
                    height: 30 * root.u
                    radius: height / 2
                    color: rTeclado.containsMouse ? "#33ffffff" : "#47000000"
                    Behavior on color { ColorAnimation { duration: 120 } }
                    Text {
                        id: txtTeclado
                        anchors.centerIn: parent
                        text: keyboard.layouts.length > keyboard.currentLayout && keyboard.currentLayout >= 0
                            ? String(keyboard.layouts[keyboard.currentLayout].shortName).toUpperCase() : ""
                        color: "#d9ffffff"
                        font.family: root.fuente
                        font.pixelSize: 12 * root.u
                    }
                    MouseArea {
                        id: rTeclado
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: keyboard.currentLayout = (keyboard.currentLayout + 1) % keyboard.layouts.length
                    }
                }
            }
        }

        // Abajo a la derecha: energía con confirmación.
        Sube {
            retraso: 800
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            anchors.rightMargin: 36 * root.u
            anchors.bottomMargin: 32 * root.u
            width: abajoDer.width
            height: 38 * root.u
            Row {
                id: abajoDer
                spacing: 8 * root.u
                anchors.verticalCenter: parent.verticalCenter
                Rectangle {
                    visible: root.confirmar !== ""
                    height: 38 * root.u
                    width: confFila.width + 8 * root.u
                    radius: height / 2
                    color: "#66000000"
                    Row {
                        id: confFila
                        anchors.centerIn: parent
                        spacing: 8 * root.u
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            leftPadding: 8 * root.u
                            text: root.confirmar === "suspender" ? (config.textSuspend || "Suspender")
                                : root.confirmar === "reiniciar" ? (config.textReboot || "Reiniciar")
                                : (config.textPowerOff || "Apagar")
                            color: "#ffffff"
                            font.family: root.fuente
                            font.pixelSize: 13 * root.u
                        }
                        Redondo {
                            icono: ""; activo: true
                            onPulsado: {
                                const q = root.confirmar
                                root.confirmar = ""
                                if (q === "suspender") sddm.suspend()
                                else if (q === "reiniciar") sddm.reboot()
                                else sddm.powerOff()
                            }
                        }
                        Redondo { icono: ""; onPulsado: root.confirmar = "" }
                    }
                }
                Redondo {
                    visible: sddm.canSuspend
                    icono: ""
                    onPulsado: root.confirmar = "suspender"
                }
                Redondo {
                    visible: sddm.canReboot
                    icono: ""
                    onPulsado: root.confirmar = "reiniciar"
                }
                Redondo {
                    visible: sddm.canPowerOff
                    icono: ""
                    onPulsado: root.confirmar = "apagar"
                }
            }
        }
    }

    Keys.onEscapePressed: root.confirmar = ""

    // Al entrar: la escena se desvanece y se aleja un poco, y el fondo se oscurece.
    Rectangle {
        id: telon
        anchors.fill: parent
        color: "#000000"
        opacity: 0
    }
    ParallelAnimation {
        id: salida
        NumberAnimation { target: escena; property: "opacity"; to: 0; duration: 320; easing.type: Easing.InCubic }
        NumberAnimation { target: escena; property: "scale"; to: 1.04; duration: 420; easing.type: Easing.InCubic }
        NumberAnimation { target: telon; property: "opacity"; to: 1; duration: 450; easing.type: Easing.InOutQuad }
    }

    Component.onCompleted: clave.forceActiveFocus()
}
