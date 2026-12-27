//@ pragma UseQApplication
//@ pragma Env QS_NO_RELOAD_POPUP=1
// Ficha del equipo: se abre con Win+P y se cierra con Esc, Win+P o un clic fuera.
import QtQuick
import QtQuick.Shapes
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
    readonly property string casa: Quickshell.env("HOME")
    property var d: ({})
    property var anclas: ({})
    property var hist: []
    property bool abierto: false
    Component.onCompleted: abierto = true
    function cerrar(): void { abierto = false; fin.start() }
    Timer { id: fin; interval: 240; onTriggered: Qt.quit() }
    IpcHandler { target: "ficha"; function cerrar(): void { root.cerrar() } }
    function hacer(c: var): void { Quickshell.execDetached(c); cerrar() }
    function red(b: real): string { return b === undefined ? "…" : b > 1048576 ? (b / 1048576).toFixed(1) + " MB/s" : b > 1024 ? Math.round(b / 1024) + " KB/s" : Math.round(b) + " B/s" }

    FileView { path: root.casa + "/.cache/ascii-desk/theme.json"; blockLoading: true; onLoaded: { try { const a = JSON.parse(text()).acc; root.acento = Qt.rgba(a[0] / 255, a[1] / 255, a[2] / 255, 1) } catch (e) {} } }
    FileView { path: Quickshell.shellPath("arte/anclas.json"); blockLoading: true; onLoaded: root.anclas = JSON.parse(text()) }
    Process {
        running: true; command: ["python3", Quickshell.shellPath("datos.py")]
        stdout: SplitParser { onRead: l => { try { root.d = JSON.parse(l); root.hist = root.hist.concat([root.d.cpu]).slice(-46) } catch (e) {} } }
    }

    component T: Text { font.family: root.mono; font.pixelSize: 14; color: root.tinta; textFormat: Text.PlainText; renderType: Text.NativeRendering }

    PanelWindow {
        id: win
        anchors { top: true; bottom: true; left: true; right: true }
        exclusionMode: ExclusionMode.Ignore; color: "transparent"
        WlrLayershell.namespace: "ficha"; WlrLayershell.layer: Quickshell.env("SALIDA") ? WlrLayer.Background : WlrLayer.Overlay
        WlrLayershell.keyboardFocus: Quickshell.env("SALIDA") ? WlrKeyboardFocus.None : WlrKeyboardFocus.Exclusive

        FocusScope {
            id: todo
            anchors.fill: parent; focus: true
            Keys.onEscapePressed: root.cerrar()
            Keys.onUpPressed: menu.paso(-1)
            Keys.onDownPressed: menu.paso(1)
            Keys.onReturnPressed: menu.usar()
            Keys.onEnterPressed: menu.usar()
            Rectangle { anchors.fill: parent; color: "#050506"; opacity: root.abierto ? .62 : 0; Behavior on opacity { NumberAnimation { duration: 220 } } }
            MouseArea { anchors.fill: parent; onClicked: root.cerrar() }

            Rectangle {
                id: hoja
                width: 1500; height: 860; anchors.centerIn: parent; radius: 28; color: "#0b0b0d"; border.width: 1; border.color: root.borde; clip: true
                scale: Math.min(1, win.width / 1600, win.height / 920) * (root.abierto ? 1 : .97); opacity: root.abierto ? 1 : 0
                Behavior on scale { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
                Behavior on opacity { NumberAnimation { duration: 200 } }
                MouseArea { anchors.fill: parent }

                // palabra gigante detrás
                T { x: 560; y: 4; text: "VODKABOY"; font.pixelSize: 188; font.weight: Font.ExtraBold; font.letterSpacing: -6; color: "#141418"; renderType: Text.QtRendering }

                // ── menú ──
                Rectangle { width: 268; height: parent.height; color: "#0f0f12"; radius: 28; Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: root.borde } }
                Row { x: 26; y: 28; spacing: 14
                    Rectangle { width: 44; height: 44; radius: 12; color: "transparent"; border.width: 1; border.color: root.acento; T { anchors.centerIn: parent; text: "月"; font.pixelSize: 22; color: root.acento } }
                    Column { spacing: 3; T { text: "CACHYOS"; font.weight: Font.ExtraBold; font.pixelSize: 16 } T { text: "ficha del equipo"; font.pixelSize: 11; color: root.gris } } }
                Column {
                    id: menu
                    x: 18; y: 100; width: 232; spacing: 3
                    property int sel: 0
                    readonly property string inir: root.casa + "/.local/bin/inir"
                    readonly property var filas: [
                        ["", "01 ASPECTO"], ["Fondos", "壁紙", [inir, "wallpaperSelector", "toggle"]], ["Otro fondo", "次", [root.casa + "/.local/bin/fondo", "siguiente"]], ["Bloquear", "施錠", [inir, "lock", "activate"]],
                        ["", "02 EQUIPO"], ["Sonido y red", "音", [inir, "sidebarRight", "toggle"]], ["Tareas", "作業", ["missioncenter"]], ["Archivos", "書類", ["dolphin"]], ["Terminal", "端末", [inir, "terminal"]],
                        ["", "03 AYUDA"], ["Atajos", "鍵盤", [root.casa + "/.local/bin/chuleta"]], ["Juegos", "遊戯", [root.casa + "/.local/bin/juegos"]], ["Ajustes", "設定", [inir, "settings"]], ["Apagar…", "電源", [inir, "session", "toggle"]]]
                    readonly property var utiles: filas.map((f, i) => f[0] ? i : -1).filter(i => i >= 0)
                    function paso(n: int): void { sel = (sel + n + utiles.length) % utiles.length }
                    function usar(): void { root.hacer(filas[utiles[sel]][2]) }
                    Repeater {
                        model: menu.filas
                        Item {
                            id: fi
                            required property var modelData
                            required property int index
                            readonly property bool cab: modelData[0] === ""
                            readonly property bool act: menu.utiles[menu.sel] === index
                            width: 232; height: cab ? 44 : 42
                            T { visible: fi.cab; x: 10; anchors.bottom: parent.bottom; anchors.bottomMargin: 8; text: fi.modelData[1]; font.pixelSize: 11; color: root.tenue; font.letterSpacing: 1 }
                            Rectangle {
                                visible: !fi.cab; anchors.fill: parent; radius: 10; color: fi.act ? root.tinta : "transparent"; Behavior on color { ColorAnimation { duration: 130 } }
                                T { x: 14; anchors.verticalCenter: parent.verticalCenter; text: (fi.act ? "// " : "") + fi.modelData[0]; color: fi.act ? "#0b0b0d" : root.tinta; font.pixelSize: 15 }
                                T { anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } text: fi.modelData[1]; font.pixelSize: 12; color: fi.act ? "#5c5c66" : root.tenue }
                                MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onEntered: menu.sel = menu.utiles.indexOf(fi.index); onClicked: menu.usar() }
                            }
                        }
                    }
                }
                T { x: 28; anchors.bottom: parent.bottom; anchors.bottomMargin: 24; text: "↑↓ mover   ↵ abrir   esc salir"; font.pixelSize: 11; color: root.tenue }

                // ── datos ──
                Item {
                    id: datos
                    x: 310; y: 0; width: 380; height: parent.height
                    T { y: 34; text: "■ REGISTRO DEL SISTEMA"; font.pixelSize: 11; color: root.tenue; font.letterSpacing: 1 }
                    T { y: 58; text: "vodkaboy"; font.pixelSize: 62; font.weight: Font.Bold; font.letterSpacing: -2; renderType: Text.QtRendering }
                    T { y: 144; text: (root.d.niri ?? "niri") + " · " + (root.d.up ?? "…") + " encendido"; font.pixelSize: 13; color: root.gris }
                    T { y: 166; text: "una pieza única, dibujada en ascii"; font.pixelSize: 12; font.italic: true; color: root.tenue }
                    T { y: 218; text: "■■ EN VIVO"; font.pixelSize: 11; color: root.acento; font.letterSpacing: 1 }
                    Column {
                        id: lista; y: 246; spacing: 0
                        Repeater {
                            model: [["PROCESADOR", (root.d.cpu_t ?? "…") + "°C", (root.d.cpu ?? 0) + "% · " + (root.d.cpu_n ?? "")], ["GRÁFICA", (root.d.gpu ?? "…") + "%", (root.d.gpu_t ?? 0) + "°C · " + (root.d.vram ?? 0) + "/" + (root.d.vram_t ?? 0) + " GB"],
                                    ["MEMORIA", root.d.ram_t ? Math.round(100 * root.d.ram / root.d.ram_t) + "%" : "…", (root.d.ram ?? 0) + "/" + (root.d.ram_t ?? 0) + " GB"], ["DISCO", root.d.disco_t ? Math.round(100 * root.d.disco / root.d.disco_t) + "%" : "…", (root.d.disco ?? 0) + "/" + (root.d.disco_t ?? 0) + " GB · " + (root.d.disco_c ?? 0) + "°C"], ["RED", "↓ " + root.red(root.d.baja), "↑ " + root.red(root.d.sube)]]
                            Column {
                                required property var modelData
                                height: 82
                                T { text: modelData[0]; font.pixelSize: 10; color: root.tenue; font.letterSpacing: 1 }
                                T { text: modelData[1]; font.pixelSize: 32; font.weight: Font.Medium }
                                T { text: modelData[2]; font.pixelSize: 11; color: root.gris }
                            }
                        }
                    }
                }
                Column {
                    x: 310; y: 668; width: 380; spacing: 5
                    Repeater {
                        model: [["PANTALLA", root.d.pantalla], ["KERNEL", root.d.kernel], ["PAQUETES", (root.d.exp ?? "…") + " tuyos · " + (root.d.paq ?? "…") + " total · " + (root.d.flat ?? 0) + " flatpak"]]
                        Item { required property var modelData; width: 380; height: 17
                            T { id: izq; text: modelData[0]; font.pixelSize: 11; color: root.tenue }
                            T { id: der; anchors.right: parent.right; text: modelData[1] ?? "…"; font.pixelSize: 11; color: root.tinta }
                            T { anchors { left: izq.right; right: der.left; margins: 6 } clip: true; text: ".".repeat(60); font.pixelSize: 11; color: "#34343d" } }
                    }
                    T { text: "~".repeat(54); font.pixelSize: 12; width: 380; clip: true; color: root.gris }
                    Row { Repeater { model: ["#1c1c21", "#3a3a43", "#73737e", "#a2a2ab", "#ececf0", root.acento, Qt.darker(root.acento, 1.7)]; Rectangle { required property var modelData; width: 380 / 7; height: 14; color: modelData } } }
                    Row {     // código de barras hecho con el nombre
                        height: 26
                        Repeater { model: { let b = ""; for (const c of "VODKABOY-CACHYOS") b += c.charCodeAt(0).toString(2).padStart(8, "0"); return b.slice(0, 126).split("") }
                            Rectangle { required property string modelData; width: 3; height: 26; color: modelData === "1" ? root.tinta : "transparent" } }
                    }
                    T { text: "VDKBY-5600G-6700XT-2026"; font.pixelSize: 9; color: root.tenue; font.letterSpacing: 2 }
                }

                // ── plano ──
                Item {
                    id: plano
                    x: 745; y: 92; width: 700; height: 700
                    Image { anchors.fill: parent; source: Qt.resolvedUrl("arte/plano.png"); mipmap: true; smooth: true; opacity: root.abierto ? .92 : 0; Behavior on opacity { NumberAnimation { duration: 700 } } }
                    T { x: 10; y: 60; text: "Fig. 1"; font.italic: true; font.pixelSize: 22; font.weight: Font.Bold }
                    T { x: 10; y: 90; text: "despiece del equipo"; font.pixelSize: 11; color: root.gris }
                }
                Shape {     // líneas de los datos a su pieza
                    anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
                    opacity: root.abierto ? 1 : 0; Behavior on opacity { NumberAnimation { duration: 900 } }
                    component L: ShapePath { id: l
                        property int fila; property string pieza; readonly property var a: root.anclas[pieza] ?? [0, 0]
                        strokeColor: Qt.alpha(root.acento, .5); strokeWidth: 1; fillColor: "transparent"; strokeStyle: ShapePath.DashLine; dashPattern: [6, 4]
                        startX: 510; startY: 246 + fila * 82 + 34
                        PathLine { x: 700; y: 246 + l.fila * 82 + 34 }
                        PathLine { x: plano.x + l.a[0] * plano.width; y: plano.y + l.a[1] * plano.height } }
                    L { fila: 0; pieza: "cpu" }
                    L { fila: 1; pieza: "gpu" }
                    L { fila: 2; pieza: "ram" }
                    L { fila: 3; pieza: "disco" }
                    L { fila: 4; pieza: "red" }
                }
                Repeater {
                    model: [["cpu", "1"], ["gpu", "2"], ["ram", "3"], ["disco", "4"], ["red", "5"]]
                    Rectangle { required property var modelData; readonly property var a: root.anclas[modelData[0]] ?? [0, 0]
                        x: plano.x + a[0] * plano.width - 10; y: plano.y + a[1] * plano.height - 10; width: 20; height: 20; radius: 10; color: "#0b0b0d"; border.width: 1; border.color: root.acento
                        T { anchors.centerIn: parent; text: modelData[1]; font.pixelSize: 11; color: root.acento } }
                }

                // ── señal: uso del procesador ──
                Column {
                    anchors { right: parent.right; rightMargin: 40; bottom: parent.bottom; bottomMargin: 26 } spacing: 4
                    T { anchors.right: parent.right; text: "Fig. 2  señal del procesador"; font.italic: true; font.pixelSize: 12; color: root.gris }
                    T { anchors.right: parent.right; font.pixelSize: 20; color: root.acento; text: root.hist.map(v => "▁▂▃▄▅▆▇█"[Math.min(7, Math.floor(Math.sqrt(v / 100) * 8))]).join("").padStart(46, "▁") }
                }
                T { anchors { right: parent.right; rightMargin: 40 } y: 34; text: new Date().toLocaleString(Qt.locale("es_MX"), "d MMM yyyy").replace(".", "").toUpperCase() + "   HOJA 1 DE 1"; font.pixelSize: 11; color: root.gris }
            }
        }
        Timer { running: !!Quickshell.env("SALIDA"); interval: 5000; onTriggered: todo.grabToImage(r => { r.saveToFile(Quickshell.env("SALIDA")); Qt.quit() }) }
    }
}
