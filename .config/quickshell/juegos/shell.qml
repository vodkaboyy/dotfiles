//@ pragma UseQApplication
//@ pragma Env QS_NO_RELOAD_POPUP=1
// Todos los juegos en un mismo lugar (Steam + Epic/GOG/Amazon por Heroic). Win+J.
import QtQuick
import QtQuick.Effects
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
    readonly property bool prueba: !!Quickshell.env("SALIDA")
    property var todos: []
    property var favs: ({})
    property string filtro: "Todos"
    property string busca: ""
    property bool abierto: false
    property string aviso: ""
    readonly property var filtros: ["Todos", "Instalados", "Favoritos", "Más jugados"].concat([...new Set(todos.map(g => g.tienda))].sort())
    readonly property var lista: {
        const q = busca.toLowerCase(); let L = todos.filter(g => (!q || g.nombre.toLowerCase().includes(q)) && (filtro === "Todos" || filtro === "Más jugados" && g.minutos > 0 || filtro === "Instalados" && g.instalado || filtro === "Favoritos" && favs[g.id] || g.tienda === filtro));
        return filtro === "Más jugados" ? L.sort((a, b) => b.minutos - a.minutos) : L }
    readonly property var act: lista[rejilla.currentIndex] ?? null
    Component.onCompleted: { abierto = true; if (Quickshell.env("FILTRO")) filtro = Quickshell.env("FILTRO"); if (Quickshell.env("BUSCA")) busca = Quickshell.env("BUSCA") }
    function cerrar(): void { abierto = false; fin.start() }
    Timer { id: fin; interval: 240; onTriggered: Qt.quit() }
    IpcHandler { target: "juegos"; function cerrar(): void { root.cerrar() } }
    function horas(m: int): string { return m >= 60 ? Math.round(m / 60) + " h jugadas" : m > 0 ? m + " min jugados" : "sin jugar" }
    function jugar(): void { if (!act || espera.running) return; aviso = (act.instalado ? "abriendo " : "instalar ") + act.nombre + " …"; Quickshell.execDetached([casa + "/.local/bin/jugar", act.abrir]); espera.start() }
    Timer { id: espera; interval: 900; onTriggered: root.cerrar() }
    function fav(): void { if (!act) return; const f = Object.assign({}, favs); if (f[act.id]) delete f[act.id]; else f[act.id] = 1; favs = f; fvFav.setText(JSON.stringify(f)) }
    function cambia(n: int): void { filtro = filtros[(filtros.indexOf(filtro) + n + filtros.length) % filtros.length]; rejilla.currentIndex = 0 }

    FileView { path: root.casa + "/.cache/ascii-desk/theme.json"; blockLoading: true; onLoaded: { try { const a = JSON.parse(text()).acc; root.acento = Qt.rgba(a[0] / 255, a[1] / 255, a[2] / 255, 1) } catch (e) {} } }
    FileView { id: fvFav; path: root.casa + "/.config/quickshell/juegos/favoritos.json"; blockLoading: true; printErrors: false; onLoaded: { try { root.favs = JSON.parse(text()) } catch (e) {} } }
    FileView { id: fvJ; path: root.casa + "/.cache/juegos/juegos.json"; blockLoading: true; onLoaded: { try { root.todos = JSON.parse(text()) } catch (e) {} } }
    // primero lo que hay en el equipo; luego busca nombres y carátulas nuevas sin estorbar
    Process { running: true; command: ["python3", Quickshell.shellPath("datos.py")]; onExited: { fvJ.reload(); if (!root.prueba) Quickshell.execDetached(["python3", Quickshell.shellPath("datos.py"), "poner-al-dia"]) } }

    component T: Text { font.family: root.mono; font.pixelSize: 14; color: root.tinta; textFormat: Text.PlainText; renderType: Text.NativeRendering }

    PanelWindow {
        id: win
        anchors { top: true; bottom: true; left: true; right: true }
        exclusionMode: ExclusionMode.Ignore; color: "transparent"
        WlrLayershell.namespace: "juegos"; WlrLayershell.layer: root.prueba ? WlrLayer.Background : WlrLayer.Overlay
        WlrLayershell.keyboardFocus: root.prueba ? WlrKeyboardFocus.None : WlrKeyboardFocus.Exclusive

        FocusScope {
            id: todo
            anchors.fill: parent; focus: true
            Keys.onPressed: e => {
                const k = e.key; e.accepted = true
                if (k === Qt.Key_Escape) { if (root.busca) root.busca = ""; else root.cerrar() }
                else if (k === Qt.Key_Right) rejilla.moveCurrentIndexRight()
                else if (k === Qt.Key_Left) rejilla.moveCurrentIndexLeft()
                else if (k === Qt.Key_Down) rejilla.moveCurrentIndexDown()
                else if (k === Qt.Key_Up) rejilla.moveCurrentIndexUp()
                else if (k === Qt.Key_Return || k === Qt.Key_Enter) root.jugar()
                else if (k === Qt.Key_Tab) root.cambia(1)
                else if (k === Qt.Key_Backtab) root.cambia(-1)
                else if (k === Qt.Key_F2) root.fav()
                else if (k === Qt.Key_Backspace) root.busca = root.busca.slice(0, -1)
                else if (e.text && e.text >= " " && !(e.modifiers & (Qt.ControlModifier | Qt.MetaModifier))) { root.busca += e.text; rejilla.currentIndex = 0 }
                else e.accepted = false
            }
            Rectangle { anchors.fill: parent; color: "#050506"; opacity: root.abierto ? .62 : 0; Behavior on opacity { NumberAnimation { duration: 220 } } }
            MouseArea { anchors.fill: parent; onClicked: root.cerrar() }

            Rectangle {
                id: hoja
                width: 1640; height: 940; anchors.centerIn: parent; radius: 6; color: "#0b0b0d"; border.width: 1; border.color: root.borde; clip: true
                scale: Math.min(1, win.width / 1700, win.height / 980) * (root.abierto ? 1 : .97); opacity: root.abierto ? 1 : 0
                Behavior on scale { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
                Behavior on opacity { NumberAnimation { duration: 200 } }
                MouseArea { anchors.fill: parent }

                // ── columna izquierda ──
                T { x: 34; y: 30; text: "   █ █ █ █▀▀ █▀▀ █▀█ █▀\n █▄█ █▄█ ██▄ █▄█ █▄█ ▄█"; font.pixelSize: 17; lineHeight: 21; lineHeightMode: Text.FixedHeight; color: root.acento }
                T { x: 42; y: 84; text: root.todos.length + " juegos · " + root.todos.filter(g => g.instalado).length + " instalados"; font.pixelSize: 12; color: root.gris }
                Column {
                    x: 26; y: 126; width: 268; spacing: 3
                    Repeater {
                        model: root.filtros
                        Rectangle {
                            required property string modelData
                            readonly property bool sel: root.filtro === modelData
                            readonly property int n: modelData === "Todos" ? root.todos.length : root.todos.filter(g => modelData === "Instalados" ? g.instalado : modelData === "Favoritos" ? !!root.favs[g.id] : modelData === "Más jugados" ? g.minutos > 0 : g.tienda === modelData).length
                            width: 268; height: 38; color: sel ? root.acento : fm.containsMouse ? "#17171b" : "transparent"; Behavior on color { ColorAnimation { duration: 120 } }
                            T { x: 14; anchors.verticalCenter: parent.verticalCenter; text: (parent.sel ? "> " : "  ") + parent.modelData; color: parent.sel ? "#0b0b0d" : root.tinta }
                            T { anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } text: parent.n; font.pixelSize: 12; color: parent.sel ? "#0b0b0d" : root.tenue }
                            MouseArea { id: fm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { root.filtro = parent.modelData; rejilla.currentIndex = 0 } }
                        }
                    }
                }
                // mando ASCII
                T { x: 40; y: 520; font.pixelSize: 12; lineHeight: 14; lineHeightMode: Text.FixedHeight; color: root.tenue
                    text: "      .-=====-.   .-=====-.\n   .-'   _   '---'         '-.\n  /    _| |_    ___     (Y)    \\\n |    |_   _|  [___]  (X) (B)   |\n |      |_|   .-. .-.   (A)     |\n |           (   ) (   )        |\n  \\    .------'-'---'-'------.  /\n   '--'                      '-'" }
                Column {
                    x: 40; anchors.bottom: parent.bottom; anchors.bottomMargin: 26; spacing: 5
                    Repeater { model: ["escribe    buscar", "flechas    mover", "enter      jugar / instalar", "tab        cambiar lista", "F2         favorito", "esc        salir"]
                        T { required property string modelData; text: modelData; font.pixelSize: 11; color: root.tenue } }
                }
                Rectangle { x: 318; width: 1; height: parent.height; color: root.borde }

                // ── buscador ──
                T { x: 350; y: 34; font.pixelSize: 18; text: "❯ " + root.busca; color: root.busca ? root.tinta : root.acento
                    Rectangle { x: parent.width + 2; y: 2; width: 10; height: 20; color: root.acento; SequentialAnimation on opacity { loops: Animation.Infinite; NumberAnimation { to: 0; duration: 100 } PauseAnimation { duration: 450 } NumberAnimation { to: 1; duration: 100 } PauseAnimation { duration: 450 } } }
                    T { visible: !root.busca; x: 40; y: 3; text: "escribe el nombre de un juego"; color: root.tenue } }
                T { anchors { right: parent.right; rightMargin: 34 } y: 40; text: root.lista.length ? (rejilla.currentIndex + 1) + "/" + root.lista.length : "0"; font.pixelSize: 12; color: root.gris }
                Rectangle { x: 350; y: 72; width: 1256; height: 1; color: root.borde }

                GridView {
                    id: rejilla
                    x: 342; y: 84; width: 1274; height: 760; clip: true; cellWidth: 212; cellHeight: 312; model: root.lista; cacheBuffer: 640; boundsBehavior: Flickable.StopAtBounds; keyNavigationWraps: true; highlightMoveDuration: 160
                    delegate: Item {
                        id: c
                        required property var modelData
                        required property int index
                        readonly property bool sel: GridView.isCurrentItem
                        width: 212; height: 312
                        Rectangle {
                            x: 8; y: 8; width: 196; height: 274; color: "#111114"; border.width: c.sel ? 2 : 1; border.color: c.sel ? root.acento : root.borde
                            Image { id: im; anchors { fill: parent; margins: 2 } source: c.modelData.caratula ? "file://" + c.modelData.caratula : ""; sourceSize.width: 300; fillMode: Image.PreserveAspectCrop; asynchronous: true; visible: false }
                            MultiEffect { anchors.fill: im; source: im; visible: im.status === Image.Ready; saturation: c.sel ? 0 : -1; brightness: c.sel ? 0 : -.08; opacity: c.modelData.instalado || c.sel ? 1 : .62; Behavior on saturation { NumberAnimation { duration: 220 } } Behavior on opacity { NumberAnimation { duration: 220 } } }
                            T { visible: im.status !== Image.Ready; anchors { fill: parent; margins: 14 } text: c.modelData.nombre; wrapMode: Text.Wrap; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; color: root.gris }
                            Rectangle { visible: c.modelData.instalado; anchors { left: parent.left; top: parent.top; margins: 8 } width: li.width + 12; height: 20; color: root.acento; T { id: li; anchors.centerIn: parent; text: "LISTO"; font.pixelSize: 10; font.weight: Font.Bold; color: "#0b0b0d" } }
                            T { visible: !!root.favs[c.modelData.id]; anchors { right: parent.right; top: parent.top; margins: 8 } text: "★"; font.pixelSize: 18; color: root.acento; style: Text.Outline; styleColor: "#0b0b0d" }
                        }
                        T { x: 8; y: 287; width: 196; elide: Text.ElideRight; text: c.modelData.nombre; font.pixelSize: 12; color: c.sel ? root.tinta : root.gris }
                        MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: rejilla.currentIndex = c.index; onClicked: { rejilla.currentIndex = c.index; root.jugar() } }
                    }
                }
                T { visible: !root.lista.length; x: 350; y: 400; width: 1256; horizontalAlignment: Text.AlignHCenter; color: root.tenue; text: root.filtro === "Favoritos" && !root.busca ? "( ´・ω・) aún no tienes favoritos: elige un juego y pulsa F2" : "( ´・ω・) no hay nada con ese nombre" }

                // ── ficha del elegido ──
                Rectangle { x: 319; y: 856; width: 1320; height: 83; color: "#0f0f12"; Rectangle { width: parent.width; height: 1; color: root.borde }
                    T { x: 31; y: 16; width: 860; elide: Text.ElideRight; text: root.aviso || (root.act?.nombre ?? ""); font.pixelSize: 22; font.weight: Font.Bold; color: root.aviso ? root.acento : root.tinta }
                    T { x: 31; y: 48; font.pixelSize: 12; color: root.gris; text: !root.act ? "" : [root.act.tienda, root.horas(root.act.minutos), root.act.ultimo > 0 ? "última vez " + new Date(root.act.ultimo * 1000).toLocaleDateString(Qt.locale("es_MX"), "d MMM yyyy") : "", root.act.gb ? root.act.gb + " GB" : ""].filter(x => x).join("  ·  ") }
                    Rectangle { anchors { right: parent.right; rightMargin: 32; verticalCenter: parent.verticalCenter } visible: !!root.act; width: bt.width + 44; height: 42; color: root.act?.instalado ? root.acento : "transparent"; border.width: 1; border.color: root.acento
                        T { id: bt; anchors.centerIn: parent; text: root.act?.instalado ? "▶ JUGAR" : "↓ INSTALAR"; font.weight: Font.Bold; color: root.act?.instalado ? "#0b0b0d" : root.acento }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.jugar() } }
                }
            }
        }
        Timer { running: root.prueba; interval: 3000; onTriggered: todo.grabToImage(r => { r.saveToFile(Quickshell.env("SALIDA")); Qt.quit() }) }
    }
}
