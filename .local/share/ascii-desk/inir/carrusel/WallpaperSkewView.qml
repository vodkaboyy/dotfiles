pragma ComponentBehavior: Bound

import qs
import qs.services
import qs.modules.common
import qs.modules.common.models
import qs.modules.common.widgets
import qs.modules.common.functions
import qs.modules.common.glyph
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Effects
import QtQuick.Shapes
import Quickshell
import Quickshell.Io

// Skew wallpaper selector — parallelogram slice deck (ported from skwd) over a
// full-screen live preview of the focused wallpaper. The chrome is one toolbar:
// folder, search on "/", and the switch to the other pickers.
Item {
    id: root
    readonly property bool editorial: Appearance.editorialEverywhere

    required property var folderModel
    required property string currentWallpaperPath
    readonly property bool useDarkMode: Appearance.m3colors.darkmode

    signal wallpaperSelected(string filePath)
    signal directorySelected(string dirPath)
    signal closeRequested()
    signal switchToGridRequested()
    signal switchToGalleryRequested()

    // ═══════════════════════════════════════════════════
    // STATE
    // ═══════════════════════════════════════════════════
    readonly property int totalCount: folderModel?.count ?? 0
    readonly property string currentFolderPath: String(folderModel?.folder ?? "")
    readonly property string currentFolderName: FileUtils.folderNameForPath(currentFolderPath)
    readonly property real _dpr: root.window ? root.window.devicePixelRatio : 1

    // Model indices of the wallpapers (newest first) and the subfolders
    property var tonos: ({})
    FileView {
        path: Directories.homePath + "/.local/share/ascii-desk/acentos.json"
        onLoaded: { try { root.tonos = JSON.parse(text()) } catch (e) {} root._rebuildIndexMaps() }
    }
    // Color de acento de todo el equipo (propio): "auto" = el del fondo, "blanco" o un tono en grados
    readonly property var acentos: ["auto", "blanco", 0, 18, 42, 75, 140, 170, 195, 218, 250, 275, 305, 332]
    property var acentoElegido: "auto"
    property string variante: "normal"
    readonly property var variantes: ({ suave: [0.62, 1], normal: [1, 1], vivo: [1.6, 1], profundo: [1.35, 0.8] })      // igual que en theme.py
    property bool personalizar: false
    readonly property bool aMedida: root.acentoElegido !== "auto" && root.acentos.indexOf(root.acentoElegido) < 0
    FileView {
        id: archivoAcento
        path: Directories.homePath + "/.local/share/ascii-desk/acento.json"
        watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { const d = JSON.parse(text()); root.acentoElegido = d.tono ?? "auto"; root.variante = root.variantes[d.variante] ? d.variante : "normal" } catch (e) {} }
    }
    function _matiz(): real {
        if (typeof root.acentoElegido === "number") return root.acentoElegido / 360
        const v = root.tonos[root._imgFileName(root.currentImageIndex).replace(/\.[a-z0-9]+$/i, "")]
        return v ? v[0] : 0.736
    }
    function _pinta(h: real, q: string): color {
        const v = root.variantes[q]
        return Qt.hsva(h, Math.min(0.85, 0.36 * v[0]), Math.min(1, 0.95 * v[1]), 1)
    }
    function _tono(t: var): color {
        if (t === "blanco") return "#e8e8ec"
        if (t !== "auto") return root._pinta(t / 360, root.variante)
        const v = root.tonos[root._imgFileName(root.currentImageIndex).replace(/\.[a-z0-9]+$/i, "")]
        return root._pinta(v ? v[0] : 0.736, root.variante)
    }
    function ponerAcento(t: var): void {
        root.acentoElegido = t
        archivoAcento.setText(JSON.stringify({ tono: t, variante: root.variante }) + "\n")
    }
    function alAzar(): void {
        if (root.imageCount > 1) {
            let n = root.currentImageIndex
            while (n === root.currentImageIndex) n = Math.floor(Math.random() * root.imageCount)
            root._goToImageIndex(n)
        }
    }

    property var _imageIndexMap: []
    property var _folderItems: []

    function _mediaKind(name: string): string {
        const l = name.toLowerCase()
        if (l.endsWith(".mp4") || l.endsWith(".webm") || l.endsWith(".mkv") || l.endsWith(".avi") || l.endsWith(".mov")) return "video"
        if (l.endsWith(".gif")) return "gif"
        return "image"
    }

    function _normalizedFilePath(path: string): string {
        return FileUtils.trimFileProtocol(String(path ?? ""))
    }

    function _rebuildIndexMaps(): void {
        const imgMap = []
        const folders = []
        for (let i = 0; i < totalCount; i++) {
            if (folderModel.get(i, "fileIsDir") ?? false)
                folders.push({ name: folderModel.get(i, "fileName") ?? "", path: folderModel.get(i, "filePath") ?? "" })
            else
                imgMap.push(i)
        }
        // FolderListModel.Time already lists the newest first
        _imageIndexMap = imgMap
        _folderItems = folders
    }

    readonly property int imageCount: _imageIndexMap.length
    readonly property bool hasImages: imageCount > 0
    readonly property int folderCount: _folderItems.length
    readonly property bool hasFolders: folderCount > 0

    // carrusel sin fin: la lista repite los fondos muchas veces y se empieza en la copia del medio
    property int posicion: 0
    readonly property int vueltas: imageCount > 1 ? 2 * Math.ceil(1500 / imageCount) + 1 : 1
    readonly property int currentImageIndex: imageCount > 0 ? posicion % imageCount : 0
    function _poner(i: int): void { posicion = Math.floor(vueltas / 2) * imageCount + Math.max(0, i) }

    function _imgFilePath(imgIdx: int): string {
        if (imgIdx < 0 || imgIdx >= _imageIndexMap.length) return ""
        return folderModel.get(_imageIndexMap[imgIdx], "filePath") ?? ""
    }
    function _imgFileName(imgIdx: int): string {
        if (imgIdx < 0 || imgIdx >= _imageIndexMap.length) return ""
        return folderModel.get(_imageIndexMap[imgIdx], "fileName") ?? ""
    }

    readonly property string activePath: hasImages ? _imgFilePath(currentImageIndex) : ""

    property bool _initialized: false
    // When true, suppress highlight move animation (snap position instantly)
    property bool _suppressHighlightAnim: true
    property int _wheelAccum: 0
    property bool _contentVisible: false
    // Bound by parent (WallpaperCoverflow) to its _contentReady — drives close animation.
    property bool contentReady: false

    onCurrentWallpaperPathChanged: {
        _initialized = false
        _syncToCurrentWallpaper(true)
    }

    // ─── Rapid-navigation velocity tracking ───
    property bool _rapidNavigation: false
    property int _rapidNavSteps: 0

    Timer {
        id: rapidNavCooldown
        interval: 350
        onTriggered: {
            root._rapidNavigation = false
            root._rapidNavSteps = 0
        }
    }

    function _trackNavStep(): void {
        _rapidNavSteps++
        if (_rapidNavSteps >= 3)
            _rapidNavigation = true
        rapidNavCooldown.restart()
    }

    // ─── Content visibility (drives enter + exit) ───
    Timer {
        id: contentShowTimer
        interval: 50
        onTriggered: root._contentVisible = true
    }

    onContentReadyChanged: {
        if (!contentReady)
            root._contentVisible = false
    }

    on_ContentVisibleChanged: {
        // The ListView layout is complete once content shows: re-enforce the target position
        if (_contentVisible && _initialized && hasImages)
            root._positionAtIndex(currentImageIndex)
    }

    // ─── Deck geometry (skwd proportions, scaled from the card height) ───
    readonly property real thumbnailDecodeScale: 1.2
    readonly property int baseSliceWidth: 330
    readonly property int baseExpandedCardWidth: 890
    readonly property int baseCardHeight: 520
    readonly property int baseSkewExtent: 172
    readonly property int baseSliceSpacing: -163
    readonly property int visibleSliceCount: 17
    // The preview owns the screen; the deck sits in the lower third as the chooser
    readonly property real skewScale: Math.max(0.45, Math.min(1.1,
        root.height * 0.43 / baseCardHeight,
        (root.width - 96) / baseExpandedCardWidth))
    readonly property int sliceWidth: Math.round(baseSliceWidth * skewScale)
    readonly property int expandedCardWidth: Math.round(baseExpandedCardWidth * skewScale)
    readonly property int cardHeight: Math.round(baseCardHeight * skewScale)
    readonly property int skewExtent: Math.round(baseSkewExtent * skewScale)
    readonly property int sliceSpacing: Math.round(baseSliceSpacing * skewScale)
    readonly property int deckWidth: Math.min(root.width,
        Math.round(expandedCardWidth + (visibleSliceCount - 1) * (sliceWidth + sliceSpacing)))
    readonly property int skewFrameWidth: expandedCardWidth + skewExtent

    readonly property string _thumbSizeName: {
        const w = Math.round(root.skewFrameWidth * root.thumbnailDecodeScale * root._dpr)
        const h = Math.round(root.cardHeight * root.thumbnailDecodeScale * root._dpr)
        let s = Images.thumbnailSizeNameForDimensions(w, h)
        if (s === "normal" || s === "large") s = "x-large"
        return s
    }

    // ═══════════════════════════════════════════════════
    // STYLE TOKENS
    // ═══════════════════════════════════════════════════
    readonly property color textColor: root.editorial ? Appearance.editorial.ink
        : Appearance.angelEverywhere ? Appearance.angel.colText
        : Appearance.inirEverywhere ? Appearance.inir.colText
        : Appearance.colors.colOnLayer1
    readonly property color borderColor: root.editorial ? Appearance.editorial.rule
        : Appearance.angelEverywhere ? Appearance.angel.colBorderSubtle
        : Appearance.inirEverywhere ? Appearance.inir.colBorderSubtle
        : ColorUtils.applyAlpha(Appearance.colors.colOutlineVariant, 0.45)
    readonly property real cardRadius: root.editorial ? Appearance.editorial.radius
        : Appearance.angelEverywhere ? Appearance.angel.roundingNormal
        : Appearance.inirEverywhere ? Appearance.inir.roundingNormal
        : Appearance.rounding.small
    readonly property color badgeSurfaceColor: root.editorial ? Appearance.editorial.ink
        : ColorUtils.applyAlpha(Appearance.colors.colLayer2, 0.90)
    readonly property color badgeTextColor: root.editorial ? Appearance.editorial.paperOnInk
        : Appearance.colors.colOnLayer2
    readonly property color accentColor: root._tono(root.acentoElegido)

    // ═══════════════════════════════════════════════════
    // NAVIGATION
    // ═══════════════════════════════════════════════════
    function _goToImageIndex(index: int): void {
        if (!hasImages) return
        // por el camino más corto, aunque haya que cruzar del último al primero
        const n = imageCount, medio = Math.floor(n / 2)
        moveSelection((((index - currentImageIndex + medio) % n) + n) % n - medio)
    }

    function moveSelection(delta: int): void {
        if (!hasImages || delta === 0 || imageCount < 2) return
        const total = imageCount * vueltas
        if (posicion + delta < imageCount || posicion + delta >= total - imageCount) {      // casi imposible: volver a la copia del medio
            _suppressHighlightAnim = true
            _poner(currentImageIndex)
        }
        _trackNavStep()
        _suppressHighlightAnim = false
        posicion += delta
    }

    function activateCurrent(): void {
        const path = _imgFilePath(currentImageIndex)
        if (path.length > 0)
            wallpaperSelected(path)
    }

    function navigateUpDirectory(): void {
        Wallpapers.navigateUp()
    }

    function navigateIntoFolder(path: string): void {
        if (path && path.length > 0)
            directorySelected(path)
    }

    function _wheelStep(angleDelta: point): void {
        const d = angleDelta.y !== 0 ? angleDelta.y : angleDelta.x
        root._wheelAccum += d
        const threshold = Math.abs(d) < 60 ? 40 : 120
        const steps = root._wheelAccum >= 0
            ? Math.floor(root._wheelAccum / threshold)
            : Math.ceil(root._wheelAccum / threshold)
        if (steps !== 0) {
            root._wheelAccum -= steps * threshold
            root.moveSelection(-steps)
        }
    }

    function _findCurrentWallpaperImageIndex(): int {
        const target = FileUtils.trimFileProtocol(String(currentWallpaperPath ?? ""))
        if (target.length === 0 || imageCount === 0) return -1
        const targetName = FileUtils.fileNameForPath(target)
        let nameMatchIdx = -1
        for (let i = 0; i < imageCount; i++) {
            const fp = FileUtils.trimFileProtocol(_imgFilePath(i))
            if (fp === target) return i
            if (nameMatchIdx < 0 && targetName.length > 0 && FileUtils.fileNameForPath(fp) === targetName)
                nameMatchIdx = i
        }
        return nameMatchIdx
    }

    function _positionAtIndex(index: int): void {
        if (!skewView || skewView.width <= 0 || index < 0 || index >= root.imageCount)
            return
        skewView.positionViewAtIndex(root.posicion, ListView.Center)
    }

    function _syncToCurrentWallpaper(forceReset = false): void {
        if (!hasImages) {
            posicion = 0
            _initialized = true
            return
        }
        if (_initialized && !forceReset)
            return

        const idx = _findCurrentWallpaperImageIndex()
        const target = idx >= 0 ? idx : Math.max(0, Math.min(currentImageIndex, imageCount - 1))

        _suppressHighlightAnim = true
        _poner(target)

        if (skewView && skewView.width > 0) {
            root._positionAtIndex(target)
            // Again once delegates exist; an owned timer dies with the view (Qt.callLater outlived it)
            _repositionTimer.restart()
        } else {
            _syncRetryTimer.restart()
        }
        _initialized = true
    }

    Timer {
        id: _syncRetryTimer
        interval: 60
        property int _retries: 0
        onTriggered: {
            if (skewView && skewView.width > 0) {
                root._positionAtIndex(root.currentImageIndex)
                _repositionTimer.restart()
                _retries = 0
            } else if (_retries < 10) {
                _retries++
                _syncRetryTimer.restart()
            } else {
                _retries = 0
            }
        }
    }

    Timer {
        id: _repositionTimer
        interval: 0
        onTriggered: root._positionAtIndex(root.currentImageIndex)
    }

    // ═══════════════════════════════════════════════════
    // LIFECYCLE
    // ═══════════════════════════════════════════════════
    function updateThumbnails(): void {
        for (let i = 0; i < Math.min(imageCount, 30); i++) {
            const fp = _imgFilePath(i)
            if (fp.length === 0) continue
            Wallpapers.ensureThumbnailForPath(fp, root._thumbSizeName)
            if (_mediaKind(_imgFileName(i)) === "video")
                Wallpapers.ensureVideoFirstFrame(fp)
        }
    }

    onTotalCountChanged: {
        _rebuildIndexMaps()
        _initialized = false
        if (totalCount > 0)
            _syncToCurrentWallpaper(true)
        else
            posicion = 0
    }

    Component.onCompleted: {
        _rebuildIndexMaps()
        _syncToCurrentWallpaper(true)
        updateThumbnails()
        contentShowTimer.restart()
        forceActiveFocus()
    }

    Connections {
        target: root.folderModel
        function onFolderChanged() {
            root._rebuildIndexMaps()
            root._initialized = false
            root._syncToCurrentWallpaper(true)
        }
    }

    // `inir wallpaperSelector move <n>` drives the deck like the arrow keys
    Connections {
        target: GlobalStates
        function onWallpaperSelectorMoveRequested(step: int): void { root.moveSelection(step) }
    }

    // ═══════════════════════════════════════════════════
    // INPUT
    // ═══════════════════════════════════════════════════
    Keys.onPressed: event => {
        const alt = (event.modifiers & Qt.AltModifier) !== 0
        const ctrl = (event.modifiers & Qt.ControlModifier) !== 0
        const shift = (event.modifiers & Qt.ShiftModifier) !== 0

        if (ctrl && event.key === Qt.Key_F || event.key === Qt.Key_Slash) {
            chrome.openSearch(); event.accepted = true; return
        }


        switch (event.key) {
        case Qt.Key_Escape:
            if (chrome.searching) chrome.closeSearch()
            else root.closeRequested()
            break
        case Qt.Key_Left:
            if (alt || ctrl) Wallpapers.navigateBack()
            else root.moveSelection(-(shift ? 3 : 1))
            break
        case Qt.Key_H:
            if (alt || ctrl) { event.accepted = false; return }
            root.moveSelection(-(shift ? 3 : 1)); break
        case Qt.Key_Right:
            if (alt || ctrl) Wallpapers.navigateForward()
            else root.moveSelection(shift ? 3 : 1)
            break
        case Qt.Key_L:
            if (alt || ctrl) { event.accepted = false; return }
            root.moveSelection(shift ? 3 : 1); break
        case Qt.Key_Up:
            if (alt || ctrl) root.navigateUpDirectory()
            else root.moveSelection(-(shift ? 8 : 4))
            break
        case Qt.Key_K:
            root.moveSelection(-(shift ? 8 : 4)); break
        case Qt.Key_Down:
            if (alt || ctrl) { if (root.hasFolders) root.navigateIntoFolder(root._folderItems[0].path) }
            else root.moveSelection(shift ? 8 : 4)
            break
        case Qt.Key_J:
            root.moveSelection(shift ? 8 : 4); break
        case Qt.Key_PageUp:
            root.moveSelection(-6); break
        case Qt.Key_PageDown:
            root.moveSelection(6); break
        case Qt.Key_Space: case Qt.Key_R:
            root.alAzar(); break
        case Qt.Key_A: {
            const n = root.acentos.length
            root.ponerAcento(root.acentos[(root.acentos.indexOf(root.acentoElegido) + (shift ? -1 : 1) + n) % n]); break
        }
        case Qt.Key_Home:
            root._goToImageIndex(0); break
        case Qt.Key_End:
            root._goToImageIndex(root.imageCount - 1); break
        case Qt.Key_Return: case Qt.Key_Enter:
            root.activateCurrent(); break
        case Qt.Key_Backspace:
            if (alt || ctrl) root.navigateUpDirectory()
            break
        default:
            event.accepted = false; return
        }
        event.accepted = true
    }

    WheelHandler {
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: event => root._wheelStep(event.angleDelta)
    }

    // ═══════════════════════════════════════════════════
    // LIVE PREVIEW — the focused wallpaper, full screen
    // ═══════════════════════════════════════════════════
    Rectangle {
        anchors.fill: parent; z: -1; color: "#050506"
        opacity: root._contentVisible ? 0.42 : 0
        Behavior on opacity { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
        MouseArea { anchors.fill: parent; onClicked: root.closeRequested() }
    }

    // el arte del tema arriba, en el color elegido (lo genera arte-tema.py)
    Item {
        anchors { top: parent.top; topMargin: 8; horizontalCenter: parent.horizontalCenter }
        width: 360; height: 150; visible: root.height >= 900; opacity: root._contentVisible ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 260 } }
        Image { anchors.fill: parent; fillMode: Image.PreserveAspectFit; source: "file://" + Directories.homePath + "/.local/share/ascii-desk/temas/arte-gris.png" }
        Image { id: arteColor; anchors.fill: parent; fillMode: Image.PreserveAspectFit; visible: false; source: "file://" + Directories.homePath + "/.local/share/ascii-desk/temas/arte-color.png" }
        MultiEffect { anchors.fill: parent; source: arteColor; colorization: 1; colorizationColor: root.accentColor }
    }

    // ═══════════════════════════════════════════════════
    // DECK — skwd-style parallelogram slices
    // ═══════════════════════════════════════════════════
    ListView {
        id: skewView
        anchors {
            verticalCenter: parent.verticalCenter
            verticalCenterOffset: Math.round(root.height * 0.015)
            horizontalCenter: parent.horizontalCenter
        }
        // Room for the current card's shadow
        height: root.cardHeight + 24

        width: root.deckWidth
        orientation: ListView.Horizontal
        spacing: root.sliceSpacing
        clip: false
        cacheBuffer: root.expandedCardWidth * 4
        focus: false

        highlightRangeMode: ListView.StrictlyEnforceRange
        preferredHighlightBegin: Math.round((width - root.expandedCardWidth) / 2)
        preferredHighlightEnd: preferredHighlightBegin + root.expandedCardWidth
        highlightMoveDuration: root._suppressHighlightAnim ? 0
            : (root._rapidNavigation ? Appearance.animation.elementMoveFast.duration
                                     : Appearance.animation.elementResize.duration)
        highlightFollowsCurrentItem: true
        header: Item { width: Math.round((skewView.width - root.expandedCardWidth) / 2); height: 1 }
        footer: Item { width: Math.round((skewView.width - root.expandedCardWidth) / 2); height: 1 }

        boundsBehavior: Flickable.StopAtBounds
        model: root.imageCount * root.vueltas
        currentIndex: root.imageCount > 0
            ? Math.max(0, Math.min(root.posicion, root.imageCount * root.vueltas - 1))
            : -1

        opacity: root._contentVisible ? 1 : 0
        transform: Translate {
            y: root._contentVisible ? 0 : 24
            Behavior on y {
                enabled: Appearance.animationsEnabled
                NumberAnimation {
                    duration: Appearance.animation.elementMoveEnter.duration
                    easing.type: Appearance.animation.elementMoveEnter.type
                    easing.bezierCurve: Appearance.animation.elementMoveEnter.bezierCurve
                }
            }
        }
        Behavior on opacity {
            enabled: Appearance.animationsEnabled
            NumberAnimation {
                duration: Appearance.animation.elementMoveEnter.duration
                easing.type: Appearance.animation.elementMoveEnter.type
                easing.bezierCurve: Appearance.animation.elementMoveEnter.bezierCurve
            }
        }

        onCurrentIndexChanged: {
            if (currentIndex >= 0 && currentIndex !== root.posicion)
                root.posicion = currentIndex
        }

        onCountChanged: {
            if (count > 0 && !root._initialized)
                root._syncToCurrentWallpaper(true)
        }

        delegate: Item {
            id: delegateItem
            required property int index
            readonly property int foto: root.imageCount > 0 ? index % root.imageCount : 0
            readonly property string filePath: root._imgFilePath(foto)
            readonly property string fileName: root._imgFileName(foto)
            readonly property string mediaKind: root._mediaKind(fileName)
            readonly property bool isCurrent: ListView.isCurrentItem
            readonly property bool isHovered: itemMouseArea.containsMouse
            readonly property bool isActive: filePath.length > 0
                && root._normalizedFilePath(filePath) === root._normalizedFilePath(root.currentWallpaperPath)

            width: isCurrent ? root.expandedCardWidth : root.sliceWidth
            height: isCurrent ? root.cardHeight : Math.round(root.cardHeight * 0.945)
            Behavior on height { NumberAnimation { duration: Appearance.animation.elementMoveFast.duration; easing.type: Easing.OutCubic } }
            anchors.verticalCenter: parent ? parent.verticalCenter : undefined
            // con el cursor encima se agranda sin mover a las demás
            property real crece: isHovered && !isCurrent ? 1 : 0
            Behavior on crece { NumberAnimation { duration: 240; easing.type: Easing.OutCubic } }
            readonly property real masW: Math.round(crece * root.sliceWidth * 0.85)
            readonly property real masH: Math.round(crece * root.cardHeight * 0.13)
            z: isCurrent ? 100 : crece > 0 ? 101 + crece : ( 50 - Math.min(Math.abs(index - skewView.currentIndex), 50))
            onIsHoveredChanged: if (isHovered) { _sourceW = Math.max(_sourceW, Math.round(root.sliceWidth * 2.2 * root._dpr)); _sourceH = Math.max(_sourceH, Math.round(root.cardHeight * 1.1 * root._dpr)) }

            // sourceSize latch: only upscale, never re-decode downward when leaving current
            property int _sourceW: Math.round(root.sliceWidth * 1.5 * root._dpr)
            property int _sourceH: Math.round(root.cardHeight * 0.7 * root._dpr)
            onIsCurrentChanged: {
                if (isCurrent) {
                    _sourceW = Math.round(root.skewFrameWidth * root.thumbnailDecodeScale * root._dpr)
                    _sourceH = Math.round(root.cardHeight * root.thumbnailDecodeScale * root._dpr)
                }
            }

            Behavior on width {
                enabled: Appearance.animationsEnabled
                NumberAnimation {
                    duration: Appearance.animation.elementMoveFast.duration
                    easing.type: Appearance.animation.elementMoveFast.type
                    easing.bezierCurve: Appearance.animation.elementMoveFast.bezierCurve
                }
            }

            // Slices fade out toward the deck's ends, quantized to 5% steps to spare scene graph updates
            readonly property real fadeZone: root.sliceWidth * 1.5
            readonly property real _rawEdgeOpacity: {
                if (isCurrent || fadeZone <= 0) return 1.0
                const center = (x - skewView.contentX) + width * 0.5
                const leftFade = Math.min(1.0, Math.max(0.0, center / fadeZone))
                const rightFade = Math.min(1.0, Math.max(0.0, (skewView.width - center) / fadeZone))
                return Math.min(leftFade, rightFade)
            }
            opacity: isCurrent || isHovered ? 1 : 0.97
            Behavior on opacity { NumberAnimation { duration: 200 } }

            // Hit-test only inside the parallelogram
            containmentMask: Item {
                function contains(point: point): bool {
                    const w = delegateItem.width
                    const h = delegateItem.height
                    const sk = root.skewExtent
                    if (h <= 0 || w <= 0) return false
                    const cur = 1.0 - point.y / h
                    const leftX = sk * cur
                    const rightX = w - sk * (1.0 - cur)
                    return point.x >= leftX && point.x <= rightX && point.y >= 0 && point.y <= h
                }
            }

            // ── Shadow (current card only) ──
            Canvas {
                z: -1
                anchors.fill: parent
                anchors.margins: -10
                visible: delegateItem.isCurrent
                // Debounce repaint — no per-frame redraws during the width animation
                Timer {
                    id: shadowRepaintDebounce
                    interval: 50
                    onTriggered: parent.requestPaint()
                }
                onWidthChanged: shadowRepaintDebounce.restart()
                onHeightChanged: shadowRepaintDebounce.restart()
                onVisibleChanged: if (visible) shadowRepaintDebounce.restart()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.clearRect(0, 0, width, height)
                    const ox = 10
                    const oy = 10
                    const w = delegateItem.width
                    const h = delegateItem.height
                    const sk = root.skewExtent
                    const layers = [
                        { dx: 4, dy: 10, alpha: 0.3 },
                        { dx: 2.4, dy: 6, alpha: 0.18 },
                        { dx: 5.6, dy: 14, alpha: 0.12 }
                    ]
                    for (let i = 0; i < layers.length; i++) {
                        const l = layers[i]
                        ctx.globalAlpha = l.alpha
                        ctx.fillStyle = Appearance.colors.colScrim
                        ctx.beginPath()
                        ctx.moveTo(ox + sk + l.dx, oy + l.dy)
                        ctx.lineTo(ox + w + l.dx, oy + l.dy)
                        ctx.lineTo(ox + w - sk + l.dx, oy + h + l.dy)
                        ctx.lineTo(ox + l.dx, oy + h + l.dy)
                        ctx.lineTo(ox + sk + l.dx, oy + l.dy)
                        ctx.closePath()
                        ctx.fill()
                    }
                }
            }

            // ── Image — masked to the parallelogram ──
            Item {
                id: imageContainer
                anchors { fill: parent; leftMargin: -delegateItem.masW / 2; rightMargin: anchors.leftMargin; topMargin: -delegateItem.masH / 2; bottomMargin: anchors.topMargin }

                ThumbnailImage {
                    id: picture
                    visible: delegateItem.filePath.length > 0 && delegateItem.mediaKind !== "video"
                    anchors.fill: parent
                    fillMode: Image.PreserveAspectCrop
                    generateThumbnail: true
                    sourcePath: delegateItem.filePath
                    thumbnailSizeName: root._thumbSizeName
                    cache: true
                    asynchronous: true
                    retainWhileLoading: true
                    smooth: true
                    // Fixed from creation: flipping mipmap on an uploaded texture warns (QSGPlainTexture) and is ignored
                    mipmap: true
                    sourceSize.width: delegateItem._sourceW
                    sourceSize.height: delegateItem._sourceH
                }
                GlyphField {
                    surface: "gallery"
                    anchors.fill: parent
                    source: picture
                    tracker: delegateItem
                    active: picture.visible && delegateItem.isCurrent
                }

                // Video first frame
                Image {
                    visible: delegateItem.mediaKind === "video"
                    anchors.fill: parent
                    fillMode: Image.PreserveAspectCrop
                    asynchronous: true
                    cache: true
                    smooth: true
                    mipmap: true
                    sourceSize.width: delegateItem._sourceW
                    sourceSize.height: delegateItem._sourceH
                    source: {
                        if (!visible) return ""
                        const ff = Wallpapers.videoFirstFrames[delegateItem.filePath]
                        return ff ? FileUtils.fileUrl(ff) : ""
                    }
                    Component.onCompleted: {
                        if (delegateItem.mediaKind === "video")
                            Wallpapers.ensureVideoFirstFrame(delegateItem.filePath)
                    }
                }

                // Slices recede behind the current card
                Rectangle {
                    anchors.fill: parent
                    color: ColorUtils.applyAlpha(Appearance.colors.colScrim,
                        delegateItem.isCurrent ? 0 : delegateItem.isHovered ? 0 : 0.12)
                    Behavior on color {
                        enabled: Appearance.colourFades
                        ColorAnimation {
                            duration: Appearance.animation.elementMoveFast.duration
                            easing.type: Appearance.animation.elementMoveFast.type
                            easing.bezierCurve: Appearance.animation.elementMoveFast.bezierCurve
                        }
                    }
                }

                // Parallelogram mask: a smooth mask never cuts the AA'd edge
                layer.enabled: true
                layer.smooth: delegateItem.isCurrent
                layer.samples: delegateItem.isCurrent ? 4 : 0
                layer.effect: MultiEffect {
                    maskEnabled: true
                    maskSource: ShaderEffectSource {
                        sourceItem: Shape {
                            width: imageContainer.width
                            height: imageContainer.height
                            antialiasing: true
                            preferredRendererType: Shape.CurveRenderer

                            ShapePath {
                                fillColor: "white"
                                strokeColor: "transparent"
                                startX: root.skewExtent; startY: 0
                                PathLine { x: imageContainer.width; y: 0 }
                                PathLine { x: imageContainer.width - root.skewExtent; y: imageContainer.height }
                                PathLine { x: 0; y: imageContainer.height }
                                PathLine { x: root.skewExtent; y: 0 }
                            }
                        }
                    }
                    maskThresholdMin: 0.5
                    maskSpreadAtMin: 1.0
                }
            }

            // ── Video/GIF badge ──
            Rectangle {
                visible: delegateItem.isCurrent && delegateItem.mediaKind !== "image"
                anchors {
                    top: parent.top; right: parent.right
                    topMargin: 10; rightMargin: root.skewExtent + 10
                }
                width: mediaTypeRow.implicitWidth + 12
                height: 24
                radius: root.editorial ? Appearance.rounding.small : height / 2
                color: root.badgeSurfaceColor

                Row {
                    id: mediaTypeRow
                    anchors.centerIn: parent
                    spacing: 3

                    MaterialSymbol {
                        anchors.verticalCenter: parent.verticalCenter
                        text: delegateItem.mediaKind === "video" ? "play_arrow" : "gif"
                        iconSize: Appearance.font.pixelSize.normal
                        color: root.badgeTextColor
                    }
                    StyledText {
                        anchors.verticalCenter: parent.verticalCenter
                        text: delegateItem.mediaKind === "video" ? Translation.tr("Video") : "GIF"
                        font.pixelSize: Appearance.font.pixelSize.smaller
                        font.weight: Font.DemiBold
                        color: root.badgeTextColor
                    }
                }
            }

            // ── The wallpaper in use: a check on its corner ──
            Rectangle {
                visible: delegateItem.isActive
                anchors {
                    bottom: parent.bottom; right: parent.right
                    // Clear of the slanted right edge, which reaches the bottom at width - skewExtent
                    bottomMargin: delegateItem.isCurrent ? 10 : 8
                    rightMargin: delegateItem.isCurrent ? root.skewExtent + 10
                        : Math.round((parent.width + root.skewExtent - width) / 2)
                }
                width: 24; height: 24
                radius: root.editorial ? Appearance.rounding.small : height / 2
                color: root.accentColor

                MaterialSymbol {
                    anchors.centerIn: parent
                    text: "check"
                    iconSize: Appearance.font.pixelSize.normal
                    fill: 1
                    color: root.editorial ? Appearance.editorial.accentInk : ColorUtils.contrastColor(root.accentColor)
                }
            }

            // ── Edge: accent on the current card, a hairline between slices ──
            Shape {
                anchors.fill: imageContainer
                antialiasing: true
                preferredRendererType: Shape.CurveRenderer

                ShapePath {
                    fillColor: "transparent"
                    strokeColor: delegateItem.isCurrent
                        ? root.accentColor
                        : delegateItem.isHovered
                            ? ColorUtils.applyAlpha(root.accentColor, 0.85)
                            : "#59ffffff"
                    Behavior on strokeColor {
                        enabled: Appearance.animationsEnabled
                        ColorAnimation {
                            duration: Appearance.animation.elementMoveFast.duration
                            easing.type: Appearance.animation.elementMoveFast.type
                            easing.bezierCurve: Appearance.animation.elementMoveFast.bezierCurve
                        }
                    }
                    strokeWidth: delegateItem.isCurrent ? 2.5 : 1 + delegateItem.crece
                    startX: root.skewExtent; startY: 0
                    PathLine { x: imageContainer.width; y: 0 }
                    PathLine { x: imageContainer.width - root.skewExtent; y: imageContainer.height }
                    PathLine { x: 0; y: imageContainer.height }
                    PathLine { x: root.skewExtent; y: 0 }
                }
            }

            MouseArea {
                id: itemMouseArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: {
                    if (root.posicion === delegateItem.index)
                        root.activateCurrent()
                    else
                        root.moveSelection(delegateItem.index - root.posicion)
                }
            }
        }
    }

    // ─── Nombre del fondo en letras de bloques (propio) ───
    readonly property var _letras: ({"a": "█▀█|█▀█", "b": "█▄▄|█▄█", "c": "█▀▀|█▄▄", "d": "█▀▄|█▄▀", "e": "█▀▀|██▄", "f": "█▀▀|█▀ ", "g": "█▀▀|█▄█", "h": "█ █|█▀█", "i": "█|█", "j": "  █|█▄█", "k": "█▄▀|█ █", "l": "█  |█▄▄", "m": "█▀▄▀█|█ ▀ █", "n": "█▄ █|█ ▀█", "o": "█▀█|█▄█", "p": "█▀█|█▀▀", "q": "█▀█|▀▀█", "r": "█▀█|█▀▄", "s": "█▀▀|▄▄█", "t": "▀█▀| █ ", "u": "█ █|█▄█", "v": "█ █|▀▄▀", "w": "█ █ █|▀▄▀▄▀", "x": "▀▄▀|█ █", "y": "█▄█| █ ", "z": "▀█|█▄", " ": " | ", "0": "█▀█|█▄█", "1": "▄█| █", "2": "▀█|█▄", "3": "▀▀█|▄██", "4": "█ █|▀▀█", "5": "█▀|▄█", "6": "█▄▄|█▄█", "7": "▀▀█|  █", "8": "███|█▄█", "9": "█▀█|▄▄█"})
    function _bloques(s: string): string {
        const a = [], b = []
        for (const c of s.toLowerCase().normalize("NFD")) {
            const g = root._letras[c === "-" || c === "_" ? " " : c]
            if (g) { const p = g.split("|"); a.push(p[0]); b.push(p[1]) }
        }
        return a.join(" ") + "\n" + b.join(" ")
    }
    Column {
        anchors { top: skewView.bottom; topMargin: 14; horizontalCenter: parent.horizontalCenter }
        visible: root.hasImages; spacing: 12
        opacity: root._contentVisible ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 260 } }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: root._bloques(root._imgFileName(root.currentImageIndex).replace(/\.[a-z0-9]+$/i, ""))
            font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 15; lineHeightMode: Text.FixedHeight; lineHeight: 18
            color: "#ffffff"; style: Text.Outline; styleColor: "#0b0b0d"
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            readonly property int n: 31
            readonly property int m: root.imageCount > 1 ? Math.max(0, Math.min(n - 1, Math.round(root.currentImageIndex / (root.imageCount - 1) * (n - 1)))) : 0
            text: String(root.currentImageIndex + 1).padStart(2, "0") + "  " + "─".repeat(m) + "●" + "─".repeat(n - 1 - m) + "  " + root.imageCount
            font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 14; color: root.accentColor; style: Text.Outline; styleColor: "#0b0b0d"
        }
        // ─── Color de acento (propio) ───
        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: tira.implicitWidth + 32; height: root.personalizar ? 138 : 46; radius: 14; clip: true
            Behavior on height { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
            MouseArea { anchors.fill: parent }
            color: "#e6121216"; border.width: 1; border.color: ColorUtils.applyAlpha(root.accentColor, 0.45)
            Row {
                id: tira
                anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 6 } spacing: 5
                Text {
                    anchors.verticalCenter: parent.verticalCenter; rightPadding: 8
                    text: "color de todo"; font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 13; color: root.accentColor
                }
                Repeater {
                    model: root.acentos
                    delegate: Item {
                        id: tono
                        required property var modelData
                        readonly property bool activo: root.acentoElegido === modelData
                        readonly property bool auto: modelData === "auto"
                        width: auto ? letra.implicitWidth + 22 : 30; height: 34
                        Rectangle {
                            anchors.centerIn: parent
                            width: tono.auto ? parent.width : tono.activo ? 26 : zt.containsMouse ? 25 : 20
                            height: tono.auto ? 28 : width; radius: tono.auto ? 8 : width / 2
                            color: tono.auto ? (zt.containsMouse ? ColorUtils.applyAlpha(root.accentColor, 0.14) : "transparent") : root._tono(tono.modelData)
                            border.width: tono.activo ? 3 : tono.auto ? 1 : 0; border.color: tono.activo ? "#ffffff" : "#4a4a52"
                            Behavior on width { enabled: !tono.auto; NumberAnimation { duration: 160; easing.type: Easing.OutBack } }
                        }
                        Text {
                            id: letra
                            visible: tono.auto; anchors.centerIn: parent; text: "auto"
                            font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 13; font.bold: true; color: root._tono("auto")
                        }
                        MouseArea { id: zt; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { root.ponerAcento(tono.modelData); root.forceActiveFocus() } }
                    }
                }
                // tu color: abre la barra de tonos y las variantes
                Item {
                    width: 34; height: 34
                    Rectangle {
                        anchors.centerIn: parent; width: 28; height: 28; radius: 8
                        color: root.aMedida ? root.accentColor : zp.containsMouse || root.personalizar ? ColorUtils.applyAlpha(root.accentColor, 0.28) : "transparent"
                        border.width: root.aMedida ? 3 : 1; border.color: root.aMedida ? "#ffffff" : "#4a4a52"
                        MaterialSymbol { anchors.centerIn: parent; text: root.personalizar ? "expand_more" : "tune"; iconSize: 18; color: root.aMedida ? "#121216" : "#d8d8de" }
                    }
                    MouseArea { id: zp; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { root.personalizar = !root.personalizar; root.forceActiveFocus() } }
                }
            }
            Item {
                id: medida
                anchors { left: tira.left; right: tira.right; top: tira.bottom; topMargin: 10 }
                height: 80; visible: root.personalizar
                Text { width: 104; height: 26; verticalAlignment: Text.AlignVCenter; text: "tu color"; font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 13; color: "#86868e" }
                Item {
                    id: arco
                    x: 108; width: parent.width - x - 4; height: 26
                    Rectangle {
                        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter }
                        height: 12; radius: 6
                        gradient: Gradient {
                            orientation: Gradient.Horizontal
                            GradientStop { position: 0; color: root._pinta(0, root.variante) }
                            GradientStop { position: 1 / 6; color: root._pinta(1 / 6, root.variante) }
                            GradientStop { position: 2 / 6; color: root._pinta(2 / 6, root.variante) }
                            GradientStop { position: 3 / 6; color: root._pinta(3 / 6, root.variante) }
                            GradientStop { position: 4 / 6; color: root._pinta(4 / 6, root.variante) }
                            GradientStop { position: 5 / 6; color: root._pinta(5 / 6, root.variante) }
                            GradientStop { position: 1; color: root._pinta(0, root.variante) }
                        }
                    }
                    Rectangle {
                        width: 22; height: 22; radius: 11; y: 2; x: Math.max(0, Math.min(1, root._matiz())) * (arco.width - width)
                        visible: root.acentoElegido !== "blanco"
                        color: root._pinta(root._matiz(), root.variante); border.width: 3; border.color: "#ffffff"
                    }
                    MouseArea {
                        anchors.fill: parent; cursorShape: Qt.PointingHandCursor; preventStealing: true
                        function a(x: real): int { return Math.round(Math.max(0, Math.min(1, (x - 11) / (width - 22))) * 359) }
                        onPressed: m => root.acentoElegido = a(m.x)
                        onPositionChanged: m => { if (pressed) root.acentoElegido = a(m.x) }
                        onReleased: { root.ponerAcento(root.acentoElegido); root.forceActiveFocus() }      // se aplica a todo al soltar
                    }
                }
                Text { y: 40; width: 104; height: 32; verticalAlignment: Text.AlignVCenter; text: "variante"; font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 13; color: "#86868e" }
                Row {
                    x: 108; y: 40; spacing: 8
                    Repeater {
                        model: ["suave", "normal", "vivo", "profundo"]
                        delegate: Rectangle {
                            id: vr
                            required property string modelData
                            readonly property bool activo: root.variante === modelData
                            width: vf.implicitWidth + 22; height: 32; radius: 8
                            color: activo ? ColorUtils.applyAlpha(root.accentColor, 0.28) : zv.containsMouse ? ColorUtils.applyAlpha(root.accentColor, 0.14) : "transparent"
                            border.width: activo ? 2 : 1; border.color: activo ? root.accentColor : "#4a4a52"
                            Row {
                                id: vf
                                anchors.centerIn: parent; spacing: 7
                                Rectangle { width: 14; height: 14; radius: 7; anchors.verticalCenter: parent.verticalCenter; color: root.acentoElegido === "blanco" ? "#e8e8ec" : root._pinta(root._matiz(), vr.modelData) }
                                Text { anchors.verticalCenter: parent.verticalCenter; text: vr.modelData; font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 13; color: vr.activo ? "#ffffff" : "#b8b8c0" }
                            }
                            MouseArea { id: zv; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { root.variante = vr.modelData; root.ponerAcento(root.acentoElegido); root.forceActiveFocus() } }
                        }
                    }
                }
            }
        }
    }

    // ─── Empty folder: a card where the deck would be, pointing at the folders below ───
    Item {
        id: emptyCard
        readonly property bool searching: (Wallpapers.searchQuery ?? "").length > 0
        visible: !root.hasImages
        opacity: root._contentVisible ? 1 : 0
        Behavior on opacity {
            enabled: Appearance.animationsEnabled
            NumberAnimation { duration: Appearance.animation.elementMoveEnter.duration }
        }
        anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: skewView.verticalCenter }
        width: Math.round(root.expandedCardWidth * 0.62)
        height: Math.round(root.cardHeight * 0.5)

        Shape {
            anchors.fill: parent
            antialiasing: true
            preferredRendererType: Shape.CurveRenderer
            ShapePath {
                fillColor: root.badgeSurfaceColor
                strokeColor: "transparent"
                startX: root.skewExtent; startY: 0
                PathLine { x: emptyCard.width;                   y: 0 }
                PathLine { x: emptyCard.width - root.skewExtent; y: emptyCard.height }
                PathLine { x: 0;                                 y: emptyCard.height }
                PathLine { x: root.skewExtent;                   y: 0 }
            }
        }

        Column {
            anchors.centerIn: parent
            spacing: 6
            MaterialSymbol {
                anchors.horizontalCenter: parent.horizontalCenter
                text: emptyCard.searching ? "search_off" : "hide_image"
                iconSize: Appearance.font.pixelSize.huge
                color: root.badgeTextColor
            }
            StyledText {
                anchors.horizontalCenter: parent.horizontalCenter
                text: emptyCard.searching ? Translation.tr("No wallpapers match")
                    : Translation.tr("No wallpapers in this folder")
                color: root.badgeTextColor
                font.pixelSize: Appearance.font.pixelSize.large
                font.weight: Font.DemiBold
            }
            StyledText {
                anchors.horizontalCenter: parent.horizontalCenter
                text: emptyCard.searching ? Translation.tr("Esc clears the search")
                    : root.hasFolders ? Translation.tr("Try another colour")
                    : Translation.tr("Go back to a folder below")
                color: root.badgeTextColor
                opacity: 0.75
                font.pixelSize: Appearance.font.pixelSize.small
            }
        }
    }

    // ═══════════════════════════════════════════════════
    // BARRA (propia): todos · al azar · colores · buscar
    // ═══════════════════════════════════════════════════
    component Boton: Rectangle {
        id: bt
        property string icono: ""
        property bool activo: false
        signal pulsado()
        width: 38; height: 34; radius: 10
        color: activo ? ColorUtils.applyAlpha(root.accentColor, 0.28) : zona.containsMouse ? ColorUtils.applyAlpha(root.accentColor, 0.14) : "transparent"
        border.width: activo ? 2 : 0; border.color: root.accentColor
        Behavior on color { ColorAnimation { duration: 150 } }
        MaterialSymbol { anchors.centerIn: parent; text: bt.icono; iconSize: 21; fill: 1; color: bt.activo || zona.containsMouse ? "#ffffff" : "#b8b8c0" }
        MouseArea { id: zona; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: bt.pulsado() }
    }
    Rectangle {
        id: chrome
        property bool abierta: false
        readonly property bool searching: abierta || (Wallpapers.searchQuery ?? "").length > 0
        function openSearch(): void { abierta = true; campo.forceActiveFocus() }
        function closeSearch(): void { campo.text = ""; Wallpapers.searchQuery = ""; abierta = false; root.forceActiveFocus() }
        anchors { bottom: skewView.top; bottomMargin: 18; horizontalCenter: parent.horizontalCenter }
        width: fila.implicitWidth + 20; height: 50; radius: 14
        color: "#e6121216"; border.width: 1; border.color: ColorUtils.applyAlpha(root.accentColor, 0.45)
        opacity: root._contentVisible ? 1 : 0
        transform: Translate { y: root._contentVisible ? 0 : -18; Behavior on y { NumberAnimation { duration: 320; easing.type: Easing.OutCubic } } }
        Behavior on opacity { NumberAnimation { duration: 260 } }
        Row {
            id: fila
            anchors.centerIn: parent; spacing: 7
            Text { anchors.verticalCenter: parent.verticalCenter; leftPadding: 6; rightPadding: 4; text: "fondos"; font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 13; color: root.accentColor }
            Boton { icono: "grid_view"; activo: !chrome.searching; onPulsado: chrome.closeSearch() }
            Boton { icono: "shuffle"; onPulsado: root.alAzar() }
            Boton { icono: "search"; activo: chrome.searching; onPulsado: chrome.searching ? chrome.closeSearch() : chrome.openSearch() }
            Item {
                width: chrome.searching ? 210 : 0; height: 34; clip: true
                Behavior on width { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
                TextInput {
                    id: campo
                    anchors { fill: parent; leftMargin: 6; rightMargin: 8 }
                    verticalAlignment: TextInput.AlignVCenter; clip: true
                    font.family: "JetBrainsMono Nerd Font Mono"; font.pixelSize: 15; color: "#f0f0f4"; selectionColor: root.accentColor
                    onTextEdited: Wallpapers.searchQuery = text
                    Keys.onPressed: event => {
                        if (event.key === Qt.Key_Escape) { chrome.closeSearch(); event.accepted = true }
                        else if ([Qt.Key_Return, Qt.Key_Enter, Qt.Key_Down, Qt.Key_Tab].includes(event.key)) { root.forceActiveFocus(); event.accepted = true }
                    }
                    Text { visible: campo.text.length === 0; anchors.verticalCenter: parent.verticalCenter; text: "> buscar fondo_"; font: campo.font; color: "#7c7c86" }
                }
            }
        }
    }
}
