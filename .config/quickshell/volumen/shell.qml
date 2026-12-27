//@ pragma UseQApplication
//@ pragma Env QS_NO_RELOAD_POPUP=1
// Volumen de cada aplicación: Win+F2. Arrastra, usa la rueda o el teclado.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Services.Pipewire

ShellRoot {
    id: root
    property color acento: "#c1a4f0"
    readonly property color tinta: "#ececf0"
    readonly property color gris: "#a2a2ab"
    readonly property color tenue: "#5c5c66"
    readonly property color borde: "#26262d"
    readonly property string casa: Quickshell.env("HOME")
    readonly property bool prueba: !!Quickshell.env("SALIDA")
    property bool abierto: false
    property int fila: 0
    property var aj: ({ atenuar: true, nivel: 30, musica: ["spotify"] })
    property string solo: ""
    property var callados: []
    Component.onCompleted: abierto = true
    function cerrar(): void { abierto = false; fin.start() }
    Timer { id: fin; interval: 240; onTriggered: Qt.quit() }
    IpcHandler { target: "volumen"; function cerrar(): void { root.cerrar() } }
    FileView { path: root.casa + "/.cache/ascii-desk/theme.json"; blockLoading: true; onLoaded: { try { const a = JSON.parse(text()).acc; root.acento = Qt.rgba(a[0] / 255, a[1] / 255, a[2] / 255, 1) } catch (e) {} } }
    FileView { id: conf; path: root.casa + "/.local/share/ascii-desk/volumen.json"; blockLoading: true; printErrors: false; onLoaded: { try { root.aj = Object.assign({}, root.aj, JSON.parse(text())) } catch (e) {} } }
    function ajusta(k: string, v: var): void { const n = Object.assign({}, aj); n[k] = v; aj = n; conf.setText(JSON.stringify(n) + "\n") }

    readonly property var nodos: Pipewire.nodes.values.filter(n => n.isStream && n.isSink && n.audio)
    PwObjectTracker { objects: root.nodos.concat([Pipewire.defaultAudioSink]) }
    function limpio(n: var): string { const p = n.properties ?? {}; const t = p["application.name"] || n.description || n.name || "Aplicación"; return t.charAt(0).toUpperCase() + t.slice(1) }
    // Una fila por aplicación, aunque tenga varios sonidos abiertos
    readonly property var apps: { const m = {}; for (const n of nodos) { const k = limpio(n); (m[k] = m[k] || []).push(n) } return Object.keys(m).sort().map(k => ({ nombre: k, nodos: m[k] })) }
    readonly property var filas: (Pipewire.defaultAudioSink ? [{ nombre: "Todo el equipo", nodos: [Pipewire.defaultAudioSink], general: true }] : []).concat(apps)
    function pon(f: var, v: real): void { for (const n of f.nodos) if (n.audio) { n.audio.volume = Math.max(0, Math.min(1, v)); if (v > 0) n.audio.muted = false } }
    function calla(f: var): void { const m = !f.nodos[0].audio.muted; for (const n of f.nodos) n.audio.muted = m }
    // «Solo»: silencia las demás; al repetir, vuelven las que se silenciaron
    function soloEsta(f: var): void {
        if (solo) { for (const n of nodos) if (callados.includes(n.id)) n.audio.muted = false; const era = solo; solo = ""; callados = []; if (era === f.nombre) return }
        const c = []; for (const n of nodos) if (limpio(n) !== f.nombre && !n.audio.muted) { n.audio.muted = true; c.push(n.id) }
        for (const n of f.nodos) n.audio.muted = false
        callados = c; solo = f.nombre
    }
    component T: Text { font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 14; color: root.tinta; textFormat: Text.PlainText; renderType: Text.NativeRendering }
    component Barra: Item {
        id: ba
        property real valor: 0
        property bool apagada: false
        signal mover(real v)
        readonly property int celdas: Math.floor(width / 11)
        height: 26
        Row { anchors.verticalCenter: parent.verticalCenter; spacing: 3
            Repeater { model: ba.celdas
                Rectangle { required property int index; readonly property bool llena: index < Math.round(ba.valor * ba.celdas); width: 8; height: llena ? 16 : 6; anchors.verticalCenter: parent?.verticalCenter; color: !llena ? "#232329" : ba.apagada ? root.tenue : Qt.tint(root.tinta, Qt.rgba(root.acento.r, root.acento.g, root.acento.b, index / ba.celdas + .15)); Behavior on height { NumberAnimation { duration: 110 } } } } }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onPressed: m => ba.mover(m.x / width); onPositionChanged: m => ba.mover(m.x / width); onWheel: w => ba.mover(ba.valor + (w.angleDelta.y > 0 ? .05 : -.05)) }
    }
    component Boton: Rectangle {
        id: bo
        property string texto
        property bool activo: false
        signal pulsado()
        width: tb.width + 18; height: 26; radius: 3; color: activo ? root.acento : ma.containsMouse ? "#232329" : "#17171b"; border.width: 1; border.color: activo ? root.acento : "#3a3a43"
        T { id: tb; anchors.centerIn: parent; text: bo.texto; font.pixelSize: 12; color: bo.activo ? "#0b0b0d" : root.gris }
        MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: bo.pulsado() }
    }

    PanelWindow {
        id: win
        anchors { top: true; bottom: true; left: true; right: true }
        exclusionMode: ExclusionMode.Ignore; color: "transparent"
        WlrLayershell.namespace: "volumen"; WlrLayershell.layer: root.prueba ? WlrLayer.Background : WlrLayer.Overlay
        WlrLayershell.keyboardFocus: root.prueba ? WlrKeyboardFocus.None : WlrKeyboardFocus.Exclusive
        FocusScope {
            id: todo
            anchors.fill: parent; focus: true
            Keys.onPressed: e => {
                const f = root.filas[root.fila], v = f?.nodos[0].audio?.volume ?? 0
                if (e.key === Qt.Key_Escape) root.cerrar()
                else if (e.key === Qt.Key_Down) root.fila = Math.min(root.filas.length - 1, root.fila + 1)
                else if (e.key === Qt.Key_Up) root.fila = Math.max(0, root.fila - 1)
                else if (!f) return
                else if (e.key === Qt.Key_Right) root.pon(f, v + .05)
                else if (e.key === Qt.Key_Left) root.pon(f, v - .05)
                else if (e.key === Qt.Key_M) root.calla(f)
                else if (e.key === Qt.Key_S && !f.general) root.soloEsta(f)
            }
            Rectangle { anchors.fill: parent; color: "#050506"; opacity: root.abierto ? .55 : 0; Behavior on opacity { NumberAnimation { duration: 220 } } }
            MouseArea { anchors.fill: parent; onClicked: root.cerrar() }
            Rectangle {
                width: 820; height: Math.min(col.height + 64, win.height - 80); anchors.centerIn: parent; radius: 6; color: "#0b0b0d"; border.width: 1; border.color: root.borde; clip: true
                scale: root.abierto ? 1 : .97; opacity: root.abierto ? 1 : 0
                Behavior on scale { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
                Behavior on opacity { NumberAnimation { duration: 200 } }
                MouseArea { anchors.fill: parent }
                Column {
                    id: col
                    x: 36; y: 30; width: parent.width - 72; spacing: 14
                    T { text: "█ █ █▀█ █   █ █ █▀▄▀█ █▀▀ █▄ █\n▀▄▀ █▄█ █▄▄ █▄█ █ ▀ █ ██▄ █ ▀█"; font.pixelSize: 19; lineHeight: 23; lineHeightMode: Text.FixedHeight; color: root.acento }
                    Rectangle { width: parent.width; height: 1; color: root.borde }
                    Repeater {
                        model: ScriptModel { values: root.filas; objectProp: "nombre" }
                        Item {
                            id: fi
                            required property var modelData
                            required property int index
                            readonly property var au: modelData.nodos[0]?.audio ?? null
                            readonly property bool mudo: au?.muted ?? false
                            width: col.width; height: 40
                            Rectangle { anchors { fill: parent; leftMargin: -12; rightMargin: -12 } radius: 4; color: "#141418"; visible: root.fila === fi.index }
                            HoverHandler { onHoveredChanged: if (hovered) root.fila = fi.index }
                            T { anchors.verticalCenter: parent.verticalCenter; width: 180; elide: Text.ElideRight; text: fi.modelData.nombre; color: fi.mudo ? root.tenue : root.tinta; font.bold: !!fi.modelData.general }
                            Barra { x: 194; width: 330; anchors.verticalCenter: parent.verticalCenter; valor: fi.au?.volume ?? 0; apagada: fi.mudo; onMover: v => root.pon(fi.modelData, v) }
                            T { x: 530; width: 50; anchors.verticalCenter: parent.verticalCenter; horizontalAlignment: Text.AlignRight; text: Math.round((fi.au?.volume ?? 0) * 100) + "%"; color: root.gris; font.pixelSize: 13 }
                            Row { anchors { right: parent.right; verticalCenter: parent.verticalCenter } spacing: 6
                                Boton { visible: !fi.modelData.general; texto: "solo"; activo: root.solo === fi.modelData.nombre; onPulsado: root.soloEsta(fi.modelData) }
                                Boton { texto: "silencio"; activo: fi.mudo; onPulsado: root.calla(fi.modelData) } }
                        }
                    }
                    T { visible: !root.apps.length; text: "Ninguna aplicación está usando el sonido."; color: root.gris }
                    Rectangle { width: parent.width; height: 1; color: root.borde }
                    Item { width: parent.width; height: 44
                        T { y: 2; text: "Bajar la música cuando suene otra aplicación" }
                        T { y: 24; font.pixelSize: 11; color: root.tenue; text: "Spotify vuelve solo a su volumen cuando las demás callan" }
                        Boton { anchors { right: parent.right; verticalCenter: parent.verticalCenter } texto: root.aj.atenuar ? "encendido" : "apagado"; activo: root.aj.atenuar; onPulsado: root.ajusta("atenuar", !root.aj.atenuar) } }
                    Item { width: parent.width; height: 30; opacity: root.aj.atenuar ? 1 : .35; enabled: root.aj.atenuar
                        T { anchors.verticalCenter: parent.verticalCenter; text: "La música baja al"; color: root.gris }
                        Barra { x: 194; width: 330; anchors.verticalCenter: parent.verticalCenter; valor: root.aj.nivel / 100; onMover: v => root.ajusta("nivel", Math.max(0, Math.min(100, Math.round(v * 20) * 5))) }
                        T { x: 530; width: 50; anchors.verticalCenter: parent.verticalCenter; horizontalAlignment: Text.AlignRight; text: root.aj.nivel + "%"; color: root.gris; font.pixelSize: 13 } }
                    T { font.pixelSize: 11; color: root.tenue; text: "↑ ↓ elegir   ← → volumen   M silencio   S solo esta   Esc cerrar" }
                }
            }
        }
        Timer { running: root.prueba; interval: 2000; onTriggered: todo.grabToImage(r => { r.saveToFile(Quickshell.env("SALIDA")); Qt.quit() }) }
    }
}
