//@ pragma UseQApplication
// Medusa de puntos ASCII que se agarra con clic y se arrastra, sombras suaves tras los widgets y la ventana vacía de Win+Derecha.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland

ShellRoot {
    id: root
    readonly property string casa: Quickshell.env("HOME")
    property color acento: "#c1a4f0"
    property color claro: "#ffffff"
    property bool nada: false        // hay medusa: escritorio sin ventanas y con widgets
    property bool vacio: false       // ventana vacía al final de la fila
    property var manchas: []
    property var zonas: []           // sitio de cada widget: ahí se sigue el cursor; el resto queda libre para el clic derecho
    FileView {
        path: root.casa + "/.cache/ascii-desk/zonas.json"; blockLoading: true
        onLoaded: { try { root.zonas = JSON.parse(text()) } catch (e) {} }
    }
    component Zona: Region {
        required property int n
        readonly property var z: root.nada && root.zonas[n] ? root.zonas[n] : [0, 0, 0, 0]
        x: z[0]; y: z[1]; width: z[2]; height: z[3]
    }

    FileView {
        path: root.casa + "/.cache/ascii-desk/theme.json"; watchChanges: true; onFileChanged: reload()
        onLoaded: { try { const t = JSON.parse(text()); const c = a => Qt.rgba(a[0] / 255, a[1] / 255, a[2] / 255, 1); root.acento = c(t.acc); root.claro = c(t.acc2) } catch (e) {} }
    }
    Behavior on acento { ColorAnimation { duration: 1600 } }
    Behavior on claro { ColorAnimation { duration: 1600 } }
    FileView {
        path: root.casa + "/.cache/ascii-desk/vista.json"; watchChanges: true; onFileChanged: reload()
        onLoaded: { try { const v = JSON.parse(text()); root.nada = v.medusa; root.vacio = v.vacio } catch (e) {} }
    }
    FileView {
        path: root.casa + "/.cache/ascii-desk/manchas.json"; watchChanges: true; onFileChanged: reload()
        onLoaded: { try { root.manchas = JSON.parse(text()) } catch (e) {} }
    }

    LazyLoader {
        active: root.vacio
        FloatingWindow {
            title: "vacio-ascii"; color: "transparent"; implicitWidth: 900; implicitHeight: 700
            mask: Region {}
            onClosed: root.vacio = false
        }
    }

    // ── sombras ovaladas: dan contraste sin dibujar cajas ──
    PanelWindow {
        anchors { top: true; bottom: true; left: true; right: true }
        exclusionMode: ExclusionMode.Ignore; color: "transparent"; mask: Region {}
        WlrLayershell.layer: WlrLayer.Bottom; WlrLayershell.namespace: "ascii-sombra"
        Canvas {
            anchors.fill: parent
            property var m: root.manchas
            onMChanged: requestPaint()
            onPaint: {
                const c = getContext("2d"); c.reset()
                for (const [x, y, w, h, k] of m) {
                    c.save(); c.translate(x, y); c.scale(w / 2, h / 2)
                    const g = c.createRadialGradient(0, 0, 0, 0, 0, 1)
                    g.addColorStop(0, Qt.rgba(.035, .035, .042, k)); g.addColorStop(.55, Qt.rgba(.035, .035, .042, k * .9)); g.addColorStop(.8, Qt.rgba(.035, .035, .042, k * .42)); g.addColorStop(1, Qt.rgba(.035, .035, .042, 0))
                    c.fillStyle = g; c.beginPath(); c.arc(0, 0, 1, 0, Math.PI * 2); c.fill(); c.restore()
                }
            }
        }
    }

    // ── medusa ──
    Timer { interval: 4500; running: true; onTriggered: capa.visible = true }   // después de los widgets, para quedar encima
    PanelWindow {
        id: capa
        visible: false
        anchors { top: true; bottom: true; left: true; right: true }
        exclusionMode: ExclusionMode.Ignore; color: "transparent"
        WlrLayershell.layer: WlrLayer.Bottom; WlrLayershell.namespace: "ascii-medusa"
        // solo reciben el ratón la medusa y el monitor del equipo; el resto del escritorio queda libre
        mask: Region {
            Region { item: agarre }
            Region { item: monitor }
            Zona { n: 0 } Zona { n: 1 } Zona { n: 2 } Zona { n: 3 } Zona { n: 4 } Zona { n: 5 } Zona { n: 6 } Zona { n: 7 }
        }
        FileView { id: raton; path: Quickshell.env("XDG_RUNTIME_DIR") + "/ascii-raton"; printErrors: false }
        Timer {
            interval: 30; repeat: true; running: capa.visible
            property string antes: ""
            onTriggered: {
                const p = encima.point.position, s = encima.hovered && root.nada ? Math.round(p.x) + " " + Math.round(p.y) : "-9999 -9999"
                if (s !== antes) { antes = s; raton.setText(s) }
            }
        }
        Item { anchors.fill: parent; HoverHandler { id: encima } }
        MouseArea {
            id: monitor
            readonly property real fx: parent.width / 1920; readonly property real fy: parent.height / 1080
            x: 1330 * fx; y: 212 * fy; width: root.nada ? 570 * fx : 0; height: root.nada ? 340 * fy : 0
            cursorShape: Qt.PointingHandCursor
            onClicked: Quickshell.execDetached([root.casa + "/.local/bin/btop-grande"])
        }
        FileView {
            id: sitio
            path: root.casa + "/.cache/ascii-desk/medusa.json"; blockLoading: true; printErrors: false
            onLoaded: { try { const s = JSON.parse(text()); med.mx = s[0]; med.my = s[1] } catch (e) {} }
        }
        MouseArea {
            id: agarre
            property real dx: 0; property real dy: 0
            z: 5
            x: Math.round(med.x0 - 100); y: Math.round(med.y0 - 95); width: root.nada ? 200 : 0; height: root.nada ? 260 : 0
            cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
            onPressed: e => { const p = mapToItem(med, e.x, e.y); dx = med.x0 - p.x; dy = med.y0 - p.y; med.cogida = true; mueve(e) }
            onPositionChanged: e => { if (pressed) mueve(e) }
            onReleased: suelta()
            onCanceled: suelta()
            function mueve(e) { const p = mapToItem(med, e.x, e.y); med.mx = p.x + dx; med.my = p.y + dy }
            function suelta() {
                med.cogida = false; med.mx = Math.max(110, Math.min(med.width - 110, med.x0 + med.vx * .12)); med.my = Math.max(140, Math.min(med.height - 200, med.y0 + med.vy * .12))
                sitio.setText(JSON.stringify([Math.round(med.mx), Math.round(med.my)]))
            }
        }
        Item {
            id: med
            anchors.fill: parent
            opacity: root.nada ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: 700; easing.type: Easing.InOutCubic } }
            property real mx: 1180; property real my: 330; property bool cogida: false
            property real vt: 0
            property real x0: 1130; property real y0: 1180      // entra nadando desde abajo
            property real vx: 0; property real vy: 0
            property real ang: 0; property real fase: 0; property real t: 0
            readonly property real radio: 74
            readonly property var anillos: [1, 7, 12, 17, 21, 25, 28, 30, 30]
            property var pts: []          // [anillo, azimut]
            property var hilos: []        // [[azimut, radio, puntos…]]
            readonly property int nCampana: pts.length
            readonly property int nPorHilo: 17
            readonly property int nHilos: 12
            Component.onCompleted: {
                const p = []; anillos.forEach((n, i) => { for (let k = 0; k < n; k++) p.push([i / (anillos.length - 1), k / n * Math.PI * 2 + i * .37]) })
                const h = []
                for (let i = 0; i < nHilos; i++) {
                    const brazo = i >= 8                      // 8 tentáculos finos y 4 brazos cortos
                    const q = { a: (i % 8) / 8 * Math.PI * 2 + (brazo ? .4 : 0), r: brazo ? .3 : .93, s: brazo ? 7.5 : 13 + (i * 37 % 5), f: i * 1.7, x: [], y: [] }
                    for (let j = 0; j < nPorHilo; j++) { q.x.push(x0); q.y.push(y0 + j * q.s) }
                    h.push(q)
                }
                hilos = h; pts = p
            }
            FrameAnimation {
                running: capa.visible && (root.nada || med.opacity > 0)
                onTriggered: med.paso(Math.min(.04, frameTime))
            }
            function paso(dt) {
                t += dt
                // suelta: flota donde la dejaste. Cogida: va con el cursor y los tentáculos la siguen
                const tx = mx + (cogida ? 0 : Math.sin(t * .37) * 16), ty = my + (cogida ? 0 : Math.sin(t * .53) * 14)
                const dx = tx - x0, dy = ty - y0, d = Math.hypot(dx, dy) + .001
                fase += dt * (cogida ? .95 : .4 + Math.min(.6, d / 500))
                const f = fase % 1
                const pulso = f < .28 ? Math.sin(f / .28 * Math.PI / 2) : Math.pow(Math.cos((f - .28) / .72 * Math.PI / 2), 1.6)      // se cierra rápido y se abre despacio
                if (cogida) {
                    const k = 1 - Math.exp(-dt * 22), ax = x0, ay = y0
                    x0 += dx * k; y0 += dy * k; const s = Math.min(1, dt * 14)
                    vx += ((x0 - ax) / dt - vx) * s; vy += ((y0 - ay) / dt - vy) * s
                } else {
                    // nada a empujones, como una de verdad
                    const fuerza = (f < .3 ? 1.6 : .5) * Math.min(d, 420) * 1.5
                    vx += dx / d * fuerza * dt; vy += dy / d * fuerza * dt
                    const roce = Math.exp(-dt * 2); vx *= roce; vy *= roce
                    x0 += vx * dt; y0 += vy * dt
                }
                const vel = Math.hypot(vx, vy)
                let meta = vel > 22 ? Math.atan2(vx, -vy) * Math.min(1, vel / 380) : 0
                meta = Math.max(-2.1, Math.min(2.1, meta)) + Math.sin(t * .8) * .07
                ang += (meta - ang) * Math.min(1, dt * (cogida ? 7 : 2.4))
                const ca = Math.cos(ang), sa = Math.sin(ang), giro = t * .22
                for (let i = 0; i < pts.length; i++) {
                    const it = campana.itemAt(i); if (!it) continue
                    const u = pts[i][0], az = pts[i][1] + giro
                    const abre = 1 - pulso * .34 * u * u
                    const th = u * 1.72                                       // pasa un poco del ecuador: borde hacia dentro
                    const r = radio * Math.sin(Math.min(th, 1.62)) * abre * 1.12
                    const onda = u > .9 ? Math.sin(az * 6 + t * 3) * 3.5 : 0
                    const px = r * Math.cos(az), z = Math.sin(az)
                    const py = -radio * Math.cos(th) * (1 + pulso * .16) + r * z * .2 + onda
                    it.x = x0 + px * ca - py * sa - 5; it.y = y0 + px * sa + py * ca - 8
                    it.opacity = (z > 0 ? .78 : .3) + (u > .9 ? .3 : 0) + pulso * .12 * (1 - u)
                }
                for (let h = 0; h < hilos.length; h++) {
                    const q = hilos[h], az = q.a + giro
                    const px = radio * q.r * (1 - pulso * .3 * q.r) * Math.cos(az), py = radio * .12 + radio * q.r * Math.sin(az) * .2
                    q.x[0] = x0 + px * ca - py * sa; q.y[0] = y0 + px * sa + py * ca
                    for (let j = 1; j < nPorHilo; j++) {
                        const w = Math.sin(t * 1.9 - j * .48 + q.f) * (.25 + j * .06)
                        let ax = q.x[j] + w * 16 * dt * 3 - sa * 34 * dt, ay = q.y[j] + ca * 34 * dt + 10 * dt      // cae en dirección contraria al nado
                        let ex = ax - q.x[j - 1], ey = ay - q.y[j - 1]; const l = Math.hypot(ex, ey) || 1
                        q.x[j] = q.x[j - 1] + ex / l * q.s; q.y[j] = q.y[j - 1] + ey / l * q.s
                        const it = tent.itemAt(h * nPorHilo + j); if (!it) continue
                        it.x = q.x[j] - 5; it.y = q.y[j] - 8
                        it.opacity = Math.max(0, (1 - j / nPorHilo)) * (Math.sin(az) > 0 ? 1 : .65)
                    }
                }
            }
            // sombra propia: se distingue sobre cualquier fondo
            Canvas {
                width: 380; height: 420; x: med.x0 - 190; y: med.y0 - 170
                onPaint: { const c = getContext("2d"); c.reset(); const g = c.createRadialGradient(190, 200, 0, 190, 200, 188); g.addColorStop(0, "#e60a0a0c"); g.addColorStop(.5, "#c40a0a0c"); g.addColorStop(1, "#000a0a0c"); c.fillStyle = g; c.fillRect(0, 0, 380, 420) }
            }
            component Signo: Text {
                font.family: "JetBrainsMono Nerd Font Mono"; font.bold: true; font.pixelSize: 14; color: root.acento; opacity: 0
            }
            Repeater {
                id: tent
                model: med.nPorHilo * med.nHilos
                Signo {
                    required property int index
                    readonly property int j: index % med.nPorHilo
                    readonly property bool brazo: index >= 8 * med.nPorHilo
                    text: brazo ? "§&%$S"[j % 5] : j < 5 ? "|" : j < 10 ? ":" : "·"
                    color: brazo ? root.claro : root.acento
                    font.pixelSize: brazo ? 13 : 15
                }
            }
            Repeater {
                id: campana
                model: med.nCampana
                Signo {
                    required property int index
                    readonly property real u: med.pts[index][0]
                    text: u > .95 ? "~" : u > .8 ? "o" : u > .55 ? "+*x"[index % 3] : u > .3 ? "*·:"[index % 3] : "@%#"[index % 3]
                    color: u > .95 || u < .3 ? root.claro : root.acento
                }
            }
        }
    }
}
