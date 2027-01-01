//@ pragma UseQApplication
//@ pragma Env QS_NO_RELOAD_POPUP=1
// Chuleta de atajos: Win+F1. Para cambiar textos, edita la lista de abajo.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland

ShellRoot {
    id: root
    property color acento: "#c1a4f0"
    readonly property color tinta: "#ececf0"
    readonly property color gris: "#a2a2ab"
    readonly property color tenue: "#5c5c66"
    readonly property color borde: "#26262d"
    readonly property string mono: "JetBrainsMono Nerd Font Mono"
    readonly property bool prueba: !!Quickshell.env("SALIDA")
    property bool abierto: false
    property string busca: Quickshell.env("BUSCA") ?? ""
    Component.onCompleted: abierto = true
    function cerrar(): void { abierto = false; fin.start() }
    Timer { id: fin; interval: 240; onTriggered: Qt.quit() }
    IpcHandler { target: "chuleta"; function cerrar(): void { root.cerrar() } }
    readonly property var grupos: [
        ["ABRIR", [["Win", "Shift", "Espacio", "ver todas las apps"], ["Win", "Espacio", "buscar y abrir"], ["Win", "Enter", "terminal"], ["Win", "E", "archivos"], ["Win", "W", "navegador"], ["Win", "J", "todos tus juegos"], ["Win", "M", "monitor del equipo en grande"], ["Win", "I", "ajustes"], ["Ctrl", "Shift", "Esc", "administrador de tareas"]]],
        ["VENTANAS", [["Alt", "F4", "cerrar"], ["F11", "pantalla completa"], ["Win", "X", "agrandar / restaurar"], ["Win", "← →", "ir a la de al lado"], ["Ctrl", "Tab", "siguiente ventana"], ["Win", "Z", "cambiar el ancho"], ["Win", "Alt", "Espacio", "ventana flotante"], ["Win", "Tab", "ver todo desde lejos"]]],
        ["ESCRITORIOS", [["Win", "↑ ↓", "cambiar de escritorio"], ["Alt", "Tab", "siguiente escritorio"], ["Win", "1…9", "ir a uno concreto"], ["Win", "Ctrl", "N", "crear uno nuevo"], ["Win", "Ctrl", "Shift", "N", "llevar la ventana a uno nuevo"], ["Win", "Ctrl", "1…9", "mover la ventana a uno"]]],
        ["WIDGETS Y ASPECTO", [["Win", "F3", "widgets: elegir, mover, agrandar"], ["Ctrl", "Alt", "T", "carrusel: fondos y color"], ["Ctrl", "Alt", "→", "fondo siguiente"], ["Ctrl", "Alt", "←", "fondo anterior"], ["Win", "P", "ficha del equipo"], ["Win", "F1", "esta chuleta"]]],
        ["CAPTURAS", [["Win", "Shift", "S", "recortar pantalla"], ["ImprPant", "captura normal"], ["Alt", "ImprPant", "solo la ventana"], ["Win", "Shift", "R", "grabar con sonido"], ["Win", "Shift", "X", "copiar texto de la pantalla"]]],
        ["MÚSICA Y SONIDO", [["Win", "F2", "volumen de cada aplicación"], ["Win", "Shift", "P", "pausa / seguir"], ["Win", "Shift", "N", "siguiente canción"], ["Win", "Shift", "B", "canción anterior"], ["Win", "Shift", "M", "silenciar"]]],
        ["SISTEMA", [["Win", "L", "bloquear"], ["Win", "V", "historial de copiado"], ["Win", "A", "sonido, red y avisos"], ["Ctrl", "Alt", "Supr", "apagar, reiniciar, salir"], ["Win", "Shift", "Q", "lo mismo"]]],
        ["EN LOS JUEGOS", [["F10", "ver / ocultar el panel de FPS"], ["F12", "captura en juegos de Steam"], ["Win", "F", "pantalla completa"]]]]
    function vale(f: var): bool { return !busca || f.join(" ").toLowerCase().includes(busca.toLowerCase()) }
    FileView { path: Quickshell.env("HOME") + "/.cache/ascii-desk/theme.json"; blockLoading: true; onLoaded: { try { const a = JSON.parse(text()).acc; root.acento = Qt.rgba(a[0] / 255, a[1] / 255, a[2] / 255, 1) } catch (e) {} } }
    component T: Text { font.family: root.mono; font.pixelSize: 14; color: root.tinta; textFormat: Text.PlainText; renderType: Text.NativeRendering }

    PanelWindow {
        id: win
        anchors { top: true; bottom: true; left: true; right: true }
        exclusionMode: ExclusionMode.Ignore; color: "transparent"
        WlrLayershell.namespace: "chuleta"; WlrLayershell.layer: root.prueba ? WlrLayer.Background : WlrLayer.Overlay
        WlrLayershell.keyboardFocus: root.prueba ? WlrKeyboardFocus.None : WlrKeyboardFocus.Exclusive
        FocusScope {
            id: todo
            anchors.fill: parent; focus: true
            Keys.onPressed: e => {
                if (e.key === Qt.Key_Escape) { if (root.busca) root.busca = ""; else root.cerrar() }
                else if (e.key === Qt.Key_Backspace) root.busca = root.busca.slice(0, -1)
                else if (e.text && e.text >= " " && !(e.modifiers & (Qt.ControlModifier | Qt.MetaModifier))) root.busca += e.text
            }
            Rectangle { anchors.fill: parent; color: "#050506"; opacity: root.abierto ? .62 : 0; Behavior on opacity { NumberAnimation { duration: 220 } } }
            MouseArea { anchors.fill: parent; onClicked: root.cerrar() }
            Rectangle {
                width: 1560; height: 880; anchors.centerIn: parent; radius: 6; color: "#0b0b0d"; border.width: 1; border.color: root.borde; clip: true
                scale: Math.min(1, win.width / 1640, win.height / 940) * (root.abierto ? 1 : .97); opacity: root.abierto ? 1 : 0
                Behavior on scale { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
                Behavior on opacity { NumberAnimation { duration: 200 } }
                MouseArea { anchors.fill: parent }
                T { x: 44; y: 32; text: "▄▀█ ▀█▀ ▄▀█   █ █▀█ █▀\n█▀█  █  █▀█ █▄█ █▄█ ▄█"; font.pixelSize: 19; lineHeight: 23; lineHeightMode: Text.FixedHeight; color: root.acento }
                T { x: 330; y: 40; text: "❯ " + root.busca; font.pixelSize: 16; color: root.busca ? root.tinta : root.acento
                    T { visible: !root.busca; x: 24; text: "escribe para buscar un atajo"; font.pixelSize: 16; color: root.tenue } }
                T { x: 330; y: 64; text: "Win es la tecla con el logotipo de Windows"; font.pixelSize: 11; color: root.tenue }
                T { anchors { right: parent.right; rightMargin: 50 } y: 24; font.pixelSize: 11; lineHeight: 13; lineHeightMode: Text.FixedHeight; color: root.tenue
                    text: " ___ ___ ___ ___ ___ ___ ___ _____ \n|_Q_|_W_|_E_|_R_|_T_|_Y_|_U_|_<--_|\n |_A_|_S_|_D_|_F_|_G_|_H_|_J_|_ENT_|\n|_WIN_|_ALT_|_______________|_CTRL_|" }
                Rectangle { x: 44; y: 100; width: parent.width - 88; height: 1; color: root.borde }
                Flow {
                    x: 44; y: 122; width: 1500; height: 740; flow: Flow.TopToBottom; spacing: 24
                    Repeater {
                        model: root.grupos
                        Column {
                            id: gr
                            required property var modelData
                            readonly property var filas: modelData[1].filter(f => root.vale(f))
                            visible: filas.length > 0; width: 468; spacing: 7
                            T { text: "── " + gr.modelData[0] + " " + "─".repeat(Math.max(0, 46 - gr.modelData[0].length)); font.pixelSize: 12; color: root.acento; width: 468; clip: true; bottomPadding: 4 }
                            Repeater {
                                model: gr.filas
                                Item {
                                    id: fi
                                    required property var modelData
                                    width: 468; height: 27
                                    Row { spacing: 5; anchors.verticalCenter: parent.verticalCenter
                                        Repeater { model: fi.modelData.slice(0, -1)
                                            Rectangle { required property string modelData; width: te.width + 16; height: 25; radius: 3; color: "#17171b"; border.width: 1; border.color: "#3a3a43"; T { id: te; anchors.centerIn: parent; text: parent.modelData; font.pixelSize: 12 } } } }
                                    T { x: fi.modelData.length > 4 ? 230 : 190; anchors.verticalCenter: parent.verticalCenter; text: fi.modelData[fi.modelData.length - 1]; font.pixelSize: 13; color: root.gris }
                                }
                            }
                        }
                    }
                }
            }
        }
        Timer { running: root.prueba; interval: 2000; onTriggered: todo.grabToImage(r => { r.saveToFile(Quickshell.env("SALIDA")); Qt.quit() }) }
    }
}
