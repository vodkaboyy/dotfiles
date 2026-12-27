pragma ComponentBehavior: Bound
// Pantalla de bloqueo ASCII (propia). La contraseña la comprueba LockContext de iNiR; aquí solo se dibuja.
import qs
import qs.services
import qs.services.deferred
import qs.modules.common
import qs.modules.common.functions
import qs.modules.shared.lock
import QtQuick
import QtQuick.Effects
import QtQuick.Shapes
import Quickshell
import Quickshell.Io
import Quickshell.Services.Mpris
import "luna.js" as Luna

FocusScope {
    id: root
    required property LockContext context
    property string screenName: ""
    focus: true

    property color acento: Appearance.colors.colPrimary
    property string papel: ""
    readonly property color tinta: "#ececf0"
    readonly property color gris: "#a2a2ab"
    readonly property color tenue: "#5c5c66"
    readonly property color borde: "#26262d"
    readonly property color ficha: "#121216"
    readonly property string mono: "JetBrainsMono Nerd Font Mono"
    readonly property real k: Math.min(width / 1920, height / 1080)
    readonly property MprisPlayer musica: MprisController.activePlayer
    readonly property bool hayMusica: musica !== null && (MprisController.titleOf(musica) ?? "").length > 0
    property bool listo: false
    property bool tecla: false

    function enfocar(): void { campo.forceActiveFocus() }
    Component.onCompleted: {
        GlobalStates.screenUnlockFailed = false
        ResourceUsage.keepAlive(root)
        listo = true
        Qt.callLater(root.enfocar)
    }
    onActiveFocusChanged: if (activeFocus) enfocar()
    Connections { target: root.context; function onShouldReFocus(): void { root.enfocar() } }
    Timer { interval: 150; running: root.visible && !campo.activeFocus; repeat: true; onTriggered: root.enfocar() }
    MouseArea { anchors.fill: parent; onPressed: root.enfocar() }

    component T: Text {
        font.family: root.mono; font.pixelSize: 14; color: root.tinta; renderType: Text.NativeRendering; textFormat: Text.PlainText
    }
    component Tarjeta: Rectangle {
        id: tj
        property string titulo: ""
        color: root.ficha; radius: 18; border.width: 1; border.color: root.borde
        T {
            visible: tj.titulo.length > 0
            x: 18; y: -Math.round(height / 2); z: 3
            text: " " + tj.titulo + " "; color: root.acento; font.pixelSize: 13
            Rectangle { z: -1; anchors.fill: parent; anchors.topMargin: 3; anchors.bottomMargin: 3; color: "#0b0b0d"; radius: 4 }
        }
    }

    // mismo acento y fondo que el escritorio
    FileView { path: Quickshell.env("HOME") + "/.cache/ascii-desk/theme.json"; blockLoading: true; watchChanges: true; onFileChanged: reload()
        onLoaded: { try { const a = JSON.parse(text()).acc; root.acento = Qt.rgba(a[0] / 255, a[1] / 255, a[2] / 255, 1) } catch (e) {} } }
    FileView { path: Quickshell.env("HOME") + "/.local/state/quickshell/user/generated/wallpaper/path.txt"; blockLoading: true; watchChanges: true; onFileChanged: reload(); onLoaded: root.papel = text().trim() }

    // ── fondo ──
    Rectangle { anchors.fill: parent; color: "#050506" }
    Image {
        id: fondo
        anchors.fill: parent; source: root.papel.length > 0 ? Wallpapers.stillUrlFor(root.papel) : ""
        fillMode: Image.PreserveAspectCrop; sourceSize.width: 1920; asynchronous: true; visible: false
    }
    MultiEffect { anchors.fill: parent; source: fondo; blurEnabled: true; blur: .3; blurMax: 24; brightness: -.08; saturation: -1; opacity: fondo.status === Image.Ready ? .62 : 0; Behavior on opacity { NumberAnimation { duration: 500 } } }

    // ── panel ──
    Item {
        id: lienzo
        width: 1480; height: 800; anchors.centerIn: parent
        scale: root.k * (root.listo ? 1 : .96); opacity: root.listo && !salida.running && !root.fuera ? 1 : 0
        Behavior on scale { NumberAnimation { duration: 420; easing.type: Easing.OutCubic } }
        Behavior on opacity { NumberAnimation { duration: 320; easing.type: Easing.OutCubic } }

        Rectangle { anchors.fill: parent; radius: 30; color: "#0b0b0d"; opacity: .93; border.width: 1; border.color: root.borde }

        // ══ izquierda ══
        Column {
            x: 26; y: 30; width: 400; spacing: 22

            Tarjeta {
                titulo: "clima"; width: parent.width; height: 178
                readonly property bool hay: Weather.enabled && !String(Weather.data.temp ?? "--").startsWith("--")
                readonly property int c: parseInt(Weather.data.wCode ?? 113)
                readonly property string dibujo: {
                    const sol = "    \\   /    \n     .-.     \n  - (   ) -  \n     `-'     \n    /   \\    ", luna = "     _.._    \n   .' .-'`   \n  /  /       \n  |  |       \n   '._'-._.' "
                    const nube = "             \n     .--.    \n  .-(    ).  \n (___.__)__) \n             ", algo = "   \\  /      \n _ /\"\".-.    \n   \\_(   ).  \n   /(___(__) \n             "
                    const lluvia = "     .-.     \n    (   ).   \n   (___(__)  \n   ' ' ' '   \n  ' ' ' '    ", rayo = "     .-.     \n    (   ).   \n   (___(__)  \n    /_ /_    \n     / /     "
                    const nieve = "     .-.     \n    (   ).   \n   (___(__)  \n    *  *  *  \n   *  *  *   ", niebla = "             \n _ - _ - _ - \n  _ - _ - _  \n _ - _ - _ - \n             "
                    if (c === 113) return Weather.isNightNow() ? luna : sol
                    if (c === 116) return algo
                    if (c === 119 || c === 122) return nube
                    if ([143, 248, 260].includes(c)) return niebla
                    if ([200, 386, 389, 392, 395].includes(c)) return rayo
                    if ([179, 182, 185, 227, 230, 320, 323, 326, 329, 332, 335, 338, 350, 368, 371, 374, 377].includes(c)) return nieve
                    return lluvia
                }
                T { x: 20; y: 30; text: parent.dibujo; font.pixelSize: 17; color: root.acento; visible: parent.hay }
                Column {
                    visible: parent.hay; x: 176; y: 28; spacing: 5
                    T { text: String(Weather.data.temp ?? ""); font.pixelSize: 42; font.weight: Font.ExtraBold }
                    T { text: String(Weather.data.description || ""); width: 206; elide: Text.ElideRight; color: root.gris }
                    T { text: "se siente " + Weather.data.tempFeelsLike; color: root.gris; font.pixelSize: 13 }
                    T { visible: String(Weather.data.tempMax ?? "").length > 0; text: "↑ " + Weather.data.tempMax + "  ↓ " + Weather.data.tempMin; color: root.tenue; font.pixelSize: 13 }
                }
                T { visible: !parent.hay; anchors.centerIn: parent; text: "sin datos del clima"; color: root.tenue }
            }

            Tarjeta {
                titulo: "sistema"; width: parent.width; height: 260
                T {
                    x: 16; y: 22; font.pixelSize: 10; color: root.tinta; lineHeightMode: Text.FixedHeight; lineHeight: 12
                    property int n: 0
                    text: Luna.cuadros[n % Luna.cuadros.length]
                    Timer { interval: root.context.unlockInProgress ? 35 : root.tecla ? 60 : 150; running: root.visible; repeat: true; onTriggered: parent.n++ }
                }
                Column {
                    x: 212; y: 28; spacing: 9
                    Repeater {
                        model: [["so", "CachyOS"], ["wm", "niri"], ["user", SystemInfo.username], ["up", DateTime.uptimeDisplay], ["pkgs", root.paquetes]]
                        Row {
                            required property var modelData
                            spacing: 8
                            T { text: modelData[0].padEnd(4); color: root.acento; font.pixelSize: 13 }
                            T { text: modelData[1]; font.pixelSize: 13; width: 124; elide: Text.ElideRight }
                        }
                    }
                }
                Row {
                    x: 20; y: 217; spacing: 0
                    Repeater {
                        model: ["#2a2a31", "#4a4a54", "#73737e", "#a2a2ab", "#d2d2d9", "#ffffff", root.acento, Qt.darker(root.acento, 1.5), Qt.darker(root.acento, 2.4)]
                        Rectangle { required property var modelData; width: 40; height: 22; color: modelData }
                    }
                }
            }

            Tarjeta {
                id: tm
                titulo: root.hayMusica && root.musica.isPlaying ? "sonando" : "música"; width: parent.width; height: 256; clip: false
                Image {
                    id: caratula; anchors.fill: parent; anchors.margins: 1; source: root.hayMusica ? MprisController.artUrlOf(root.musica) : ""; fillMode: Image.PreserveAspectCrop; sourceSize.width: 400; asynchronous: true; visible: false
                }
                Rectangle { id: mc; anchors.fill: caratula; radius: 17; visible: false; layer.enabled: true }
                MultiEffect { z: -0; anchors.fill: caratula; source: caratula; saturation: -1; brightness: -.3; contrast: .1; maskEnabled: true; maskSource: mc; opacity: caratula.status === Image.Ready ? .75 : 0; Behavior on opacity { NumberAnimation { duration: 400 } } }
                Rectangle { anchors.fill: caratula; radius: 17; visible: root.hayMusica; gradient: Gradient { GradientStop { position: 0; color: "#200b0b0d" } GradientStop { position: .45; color: "#900b0b0d" } GradientStop { position: 1; color: "#f20b0b0d" } } }
                Column {
                    visible: root.hayMusica; anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 20 }
                    spacing: 8
                    T { width: parent.width; text: root.hayMusica ? MprisController.titleOf(root.musica) : ""; font.pixelSize: 20; font.weight: Font.ExtraBold; elide: Text.ElideRight }
                    T { width: parent.width; text: root.hayMusica ? MprisController.artistOf(root.musica) : ""; color: "#c9c9d1"; elide: Text.ElideRight }
                    T {
                        id: barra
                        property real p: 0
                        readonly property int n: 40
                        Timer { interval: 500; running: root.hayMusica; repeat: true; triggeredOnStart: true; onTriggered: { const l = MprisController.lengthOf(root.musica); barra.p = l > 0 ? Math.max(0, Math.min(1, MprisController.positionOf(root.musica) / l)) : 0 } }
                        readonly property int m: Math.round(p * (n - 1))
                        textFormat: Text.StyledText
                        text: `<font color="${root.acento}">${"━".repeat(m)}●</font><font color="#73737e">${"─".repeat(n - 1 - m)}</font>`
                        font.pixelSize: 15
                    }
                    Row {
                        anchors.horizontalCenter: parent.horizontalCenter; spacing: 12
                        Repeater {
                            model: ["󰒮", root.hayMusica && root.musica.isPlaying ? "󰏤" : "󰐊", "󰒭"]
                            Rectangle {
                                id: bm
                                required property string modelData
                                required property int index
                                width: index === 1 ? 76 : 48; height: 42; radius: 21
                                color: index === 1 ? (zm.containsMouse ? Qt.lighter(root.acento, 1.1) : root.acento) : zm.containsMouse ? "#3a3a43" : "#26262d"
                                Behavior on color { ColorAnimation { duration: 150 } }
                                T { anchors.centerIn: parent; text: bm.modelData; font.pixelSize: 24; color: bm.index === 1 ? "#0b0b0d" : root.tinta }
                                MouseArea { id: zm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                    onClicked: { if (bm.index === 0) root.musica.previous(); else if (bm.index === 1) root.musica.togglePlaying(); else root.musica.next(); root.enfocar() } }
                            }
                        }
                    }
                }
                T { visible: !root.hayMusica; anchors.centerIn: parent; color: root.tenue; horizontalAlignment: Text.AlignHCenter; text: "  ♪\n\nnada sonando" }
            }
        }

        // ══ centro ══
        Item {
            x: 452; y: 50; width: 576; height: 740

            Row {
                id: reloj
                anchors.horizontalCenter: parent.horizontalCenter; y: 6; spacing: 2
                readonly property var g: ({
                    "0": [" ██████╗ ","██╔═████╗","██║██╔██║","████╔╝██║","╚██████╔╝"," ╚═════╝ "], "1": [" ██╗","███║","╚██║"," ██║"," ██║"," ╚═╝"],
                    "2": ["██████╗ ","╚════██╗"," █████╔╝","██╔═══╝ ","███████╗","╚══════╝"], "3": ["██████╗ ","╚════██╗"," █████╔╝"," ╚═══██╗","██████╔╝","╚═════╝ "],
                    "4": ["██╗  ██╗","██║  ██║","███████║","╚════██║","     ██║","     ╚═╝"], "5": ["███████╗","██╔════╝","███████╗","╚════██║","███████║","╚══════╝"],
                    "6": [" ██████╗ ","██╔════╝ ","███████╗ ","██╔═══██╗","╚██████╔╝"," ╚═════╝ "], "7": ["███████╗","╚════██║","    ██╔╝","   ██╔╝ ","   ██║  ","   ╚═╝  "],
                    "8": [" █████╗ ","██╔══██╗","╚█████╔╝","██╔══██╗","╚█████╔╝"," ╚════╝ "], "9": [" █████╗ ","██╔══██╗","╚██████║"," ╚═══██║"," █████╔╝"," ╚════╝ "],
                    ":": ["   ","██╗","╚═╝","██╗","╚═╝","   "] })
                readonly property string hora: { const t = DateTime.clock.date, a = /a/i.test(Config.options?.time?.format ?? ""), h = a ? (t.getHours() % 12 || 12) : t.getHours(); return String(h).padStart(2, "0") + ":" + String(t.getMinutes()).padStart(2, "0") }
                Repeater {
                    model: 5
                    Item {
                        id: cifra
                        required property int index
                        readonly property var f: reloj.g[reloj.hora[index]]
                        readonly property color c: index > 2 ? root.acento : index === 2 ? root.gris : root.tinta
                        width: f[0].length * 12; height: 156
                        Repeater {      // cada fila: los bloques son rectángulos (sin rayitas) y el borde, letras
                            model: { const o = []; cifra.f.forEach((l, y) => { const e = /█+/g; let m; while ((m = e.exec(l)) !== null) o.push([m.index, y, m[0].length]) }); return o }
                            Rectangle { required property var modelData; x: modelData[0] * 12; y: modelData[1] * 26; width: modelData[2] * 12; height: 26; color: cifra.c; antialiasing: false }
                        }
                        Repeater {
                            model: 6
                            T { required property int index; y: index * 26; height: 26; verticalAlignment: Text.AlignVCenter; text: cifra.f[index].replace(/█/g, " "); font.pixelSize: 20; color: cifra.c; opacity: .75 }
                        }
                    }
                }
            }
            T {
                id: fecha
                anchors { horizontalCenter: parent.horizontalCenter; top: reloj.bottom; topMargin: 6 }
                text: "── " + Translation.locale.toString(DateTime.clock.date, "dddd · d 'de' MMMM").toLowerCase() + " ──"
                font.pixelSize: 17; color: root.gris
            }

            // retrato: el astronauta, dentro de un hexágono
            Item {
                id: retrato
                width: 380; height: 352; anchors { horizontalCenter: parent.horizontalCenter; top: fecha.bottom; topMargin: 20 }
                readonly property var p: { const w = width, h = height, a = w * .24; return [Qt.point(a, 1), Qt.point(w - a, 1), Qt.point(w - 1, h / 2), Qt.point(w - a, h - 1), Qt.point(a, h - 1), Qt.point(1, h / 2), Qt.point(a, 1)] }
                Image { id: foto; anchors.fill: parent; source: Qt.resolvedUrl("astronauta.png"); fillMode: Image.PreserveAspectCrop; mipmap: true; visible: false }
                Shape { id: hex; anchors.fill: parent; visible: false; layer.enabled: true; ShapePath { fillColor: "white"; strokeColor: "transparent"; PathPolyline { path: retrato.p } } }
                MultiEffect { anchors.fill: parent; source: foto; maskEnabled: true; maskSource: hex; maskThresholdMin: .5; maskSpreadAtMin: 1; brightness: .06 }
                Shape {
                    anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
                    ShapePath {
                        fillColor: "transparent"; strokeWidth: 2; joinStyle: ShapePath.RoundJoin
                        strokeColor: GlobalStates.screenUnlockFailed ? "#ff8a9a" : campo.text.length > 0 || root.context.unlockInProgress ? root.acento : root.borde
                        Behavior on strokeColor { ColorAnimation { duration: 250 } }
                        PathPolyline { path: retrato.p }
                    }
                }
            }

            // contraseña
            Rectangle {
                id: caja
                property real dx: 0
                width: 380; height: 54; radius: 27; anchors { horizontalCenter: parent.horizontalCenter; horizontalCenterOffset: dx; top: retrato.bottom; topMargin: 24 }
                color: root.ficha; border.width: 1; border.color: GlobalStates.screenUnlockFailed ? "#ff8a9a" : campo.text.length > 0 ? root.acento : "#34343d"
                Behavior on border.color { ColorAnimation { duration: 200 } }
                T { id: cand; x: 22; anchors.verticalCenter: parent.verticalCenter; text: root.context.authenticationAccepted ? "󰌿" : "󰌾"; font.pixelSize: 22; color: root.acento }
                TextInput {
                    id: campo
                    anchors { left: cand.right; leftMargin: 14; right: ir.left; rightMargin: 10; top: parent.top; bottom: parent.bottom }
                    verticalAlignment: TextInput.AlignVCenter; clip: true; focus: true; activeFocusOnTab: false
                    echoMode: TextInput.Password; passwordCharacter: "*"; passwordMaskDelay: 0
                    inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
                    font.family: root.mono; font.pixelSize: 22; font.letterSpacing: 3; color: root.tinta; selectionColor: root.acento; selectedTextColor: "#0b0b0d"
                    readOnly: root.context.unlockInProgress || root.context.authenticationAccepted
                    onTextChanged: { if (root.context.currentText !== text) root.context.currentText = text; if (text.length > 0) { root.tecla = true; suelta.restart() } }
                    onAccepted: root.context.tryUnlock(false)
                    cursorDelegate: Rectangle {
                        width: 10; color: root.acento; visible: campo.activeFocus && !campo.readOnly
                        SequentialAnimation on opacity { loops: Animation.Infinite; running: true; PropertyAction { value: 1 } PauseAnimation { duration: 550 } PropertyAction { value: 0 } PauseAnimation { duration: 450 } }
                    }
                    Keys.onPressed: event => {
                        if (Brightness.asleep) { Brightness.restoreAfterWake(); event.accepted = true; return }
                        root.context.resetClearTimer()
                        if (event.key === Qt.Key_Escape) { root.context.currentText = ""; root.context.resetTargetAction(); event.accepted = true }
                    }
                    Connections { target: root.context; function onCurrentTextChanged(): void { if (campo.text !== root.context.currentText) campo.text = root.context.currentText } }
                    T { visible: campo.text.length === 0; x: 16; anchors.verticalCenter: parent.verticalCenter; text: "contraseña"; color: root.tenue; font.pixelSize: 16 }
                }
                Timer { id: suelta; interval: 700; onTriggered: root.tecla = false }
                T {
                    id: ir; anchors { right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter }
                    readonly property string giro: "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"
                    property int n: 0
                    text: root.context.unlockInProgress ? giro[n % 10] : "→"; font.pixelSize: 20; color: campo.text.length > 0 ? root.acento : root.tenue
                    Timer { interval: 80; repeat: true; running: root.context.unlockInProgress; onTriggered: ir.n++ }
                    MouseArea { anchors.fill: parent; anchors.margins: -12; cursorShape: Qt.PointingHandCursor; onClicked: { root.context.tryUnlock(false); root.enfocar() } }
                }
                SequentialAnimation {
                    id: tiembla
                    NumberAnimation { target: caja; property: "dx"; to: -16; duration: 50 }
                    NumberAnimation { target: caja; property: "dx"; to: 16; duration: 70 }
                    NumberAnimation { target: caja; property: "dx"; to: -8; duration: 60 }
                    NumberAnimation { target: caja; property: "dx"; to: 0; duration: 60 }
                }
                Connections { target: GlobalStates; function onScreenUnlockFailedChanged(): void { if (GlobalStates.screenUnlockFailed) tiembla.restart() } }
            }
            T {
                anchors { horizontalCenter: parent.horizontalCenter; top: caja.bottom; topMargin: 12 }
                text: root.context.unlockInProgress ? "comprobando…" : GlobalStates.screenUnlockFailed ? "contraseña incorrecta, intenta otra vez"
                    : KeyboardIndicators.capsLock ? "mayúsculas activadas" : root.context.fingerprintsConfigured ? "o usa tu huella" : "hola, " + SystemInfo.username
                color: GlobalStates.screenUnlockFailed ? "#ff8a9a" : root.gris
            }
        }

        // ══ derecha ══
        Column {
            x: 1054; y: 30; width: 400; spacing: 22
            Tarjeta {
                titulo: "recursos"; width: parent.width; height: 178
                Column {
                    x: 20; y: 28; spacing: 12
                    Repeater {
                        model: [["cpu", ResourceUsage.cpuUsage, ResourceUsage.cpuTemp], ["gpu", ResourceUsage.gpuUsage, ResourceUsage.gpuTemp], ["ram", ResourceUsage.memoryUsedPercentage, 0], ["disco", ResourceUsage.diskUsedPercentage, 0]]
                        T {
                            required property var modelData
                            readonly property real v: Math.max(0, Math.min(1, modelData[1] || 0))
                            readonly property int m: Math.round(v * 20)
                            textFormat: Text.StyledText; font.pixelSize: 15
                            text: `<font color="${root.gris}">${modelData[0].padEnd(6).replace(/ /g, "&nbsp;")}</font><font color="${root.acento}">${"█".repeat(m)}</font><font color="#2a2a31">${"█".repeat(20 - m)}</font>${(Math.round(v * 100) + "%").padStart(5).replace(/ /g, "&nbsp;")}<font color="#73737e">${modelData[2] > 0 ? "&nbsp;" + Math.round(modelData[2]) + "°" : ""}</font>`
                        }
                    }
                }
            }
            Tarjeta {
                id: tn
                readonly property var lista: { const l = Array.from(Notifications.list ?? []); l.sort((a, b) => b.time - a.time); return l }
                readonly property var grupos: { const g = [], m = {}; for (const n of lista) { const c = n.appName + "|" + n.summary; if (m[c]) m[c].veces++; else { m[c] = { appName: n.appName, summary: n.summary, time: n.time, veces: 1 }; g.push(m[c]) } } return g }
                titulo: lista.length === 1 ? "1 notificación" : lista.length + " notificaciones"; width: parent.width; height: 462
                Column {
                    x: 14; y: 24; width: parent.width - 28; spacing: 10
                    Repeater {
                        model: tn.grupos.slice(0, tn.grupos.length > 5 ? 4 : 5)
                        Rectangle {
                            id: nt
                            required property var modelData
                            width: parent.width; height: 76; radius: 14; color: "#1a1a20"
                            Rectangle { x: 14; anchors.verticalCenter: parent.verticalCenter; width: 42; height: 42; radius: 21; color: "#26262d"; border.width: 1; border.color: root.acento
                                T { anchors.centerIn: parent; text: (nt.modelData.appName || "?")[0].toUpperCase(); font.pixelSize: 19; font.weight: Font.Bold; color: root.acento } }
                            T { x: 70; y: 15; width: 200; text: nt.modelData.appName || "aviso"; elide: Text.ElideRight; font.weight: Font.Bold }
                            T { anchors { right: parent.right; rightMargin: 14 } y: 16; font.pixelSize: 12; color: root.tenue
                                text: { const m = Math.max(0, Math.floor((DateTime.clock.date.getTime() - nt.modelData.time) / 60000)); return m < 1 ? "ahora" : m < 60 ? m + " min" : m < 1440 ? Math.floor(m / 60) + " h" : Math.floor(m / 1440) + " d" } }
                            T { x: 70; y: 40; width: parent.width - 84; text: (nt.modelData.veces > 1 ? "×" + nt.modelData.veces + "  " : "") + nt.modelData.summary; elide: Text.ElideRight; maximumLineCount: 1; color: root.gris; font.pixelSize: 13 }
                        }
                    }
                }
                T { visible: tn.lista.length === 0; anchors.centerIn: parent; horizontalAlignment: Text.AlignHCenter; color: root.tenue; text: "   .  *  .   \n *  ( ˘ ᵕ ˘ )  .\n  .   zZ   * \n\n todo tranquilo" }
                T { visible: tn.grupos.length > 5; anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 26 } text: "y " + (tn.grupos.length - 4) + " más"; color: root.tenue; font.pixelSize: 13 }
            }
            Row {
                spacing: 14
                Repeater {
                    model: [["󰤄", "suspender"], ["󰜉", "reiniciar"], ["󰐥", "apagar"]]
                    Rectangle {
                        id: be
                        required property var modelData
                        required property int index
                        property bool seguro: false
                        width: 124; height: 56; radius: 18; color: seguro ? root.acento : ze.containsMouse ? "#26262d" : root.ficha; border.width: 1; border.color: root.borde
                        Behavior on color { ColorAnimation { duration: 150 } }
                        Column { anchors.centerIn: parent
                            T { anchors.horizontalCenter: parent.horizontalCenter; text: be.modelData[0]; font.pixelSize: 20; color: be.seguro ? "#0b0b0d" : root.tinta }
                            T { anchors.horizontalCenter: parent.horizontalCenter; text: be.seguro ? "¿seguro?" : be.modelData[1]; font.pixelSize: 11; color: be.seguro ? "#0b0b0d" : root.gris } }
                        Timer { id: olvida; interval: 3000; onTriggered: be.seguro = false }
                        MouseArea { id: ze; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                root.enfocar()
                                if (be.index === 0) { Session.suspend(); return }
                                if (!be.seguro) { be.seguro = true; olvida.restart(); return }      // dos clics para no apagar sin querer
                                root.context.unlocked(be.index === 1 ? LockContext.ActionEnum.Reboot : LockContext.ActionEnum.Poweroff)
                            } }
                    }
                }
            }
        }
    }

    property string paquetes: "…"
    Process { running: true; command: ["sh", "-c", "pacman -Qq | wc -l"]; stdout: StdioCollector { onStreamFinished: root.paquetes = text.trim() } }

    property bool fuera: false
    Timer { id: salida; interval: 1 }
    Connections { target: root.context; function onUnlocked(a): void { root.fuera = true } }
}
