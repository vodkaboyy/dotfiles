// Gato ASCII para Code: reacciona a lo que escribes, a los errores y a Git. Los colores salen del tema (acento = focusBorder).
const vscode = require('vscode'), fs = require('fs'), path = require('path'), os = require('os')
const vistas = new Set()
let git = null, ultimo = Date.now(), panel = null

function estado() {
  const e = { errores: 0, cambios: 0, subir: 0, bajar: 0, rama: '', quieto: Date.now() - ultimo > 180000 }
  for (const [, ds] of vscode.languages.getDiagnostics()) for (const d of ds) if (d.severity === 0) e.errores++
  const ed = vscode.window.activeTextEditor
  const r = git && ((ed && git.getRepository(ed.document.uri)) || git.repositories[0])
  if (r) {
    const s = r.state, vistos = new Set()
    for (const l of [s.workingTreeChanges, s.indexChanges, s.untrackedChanges || [], s.mergeChanges]) for (const c of l) vistos.add(c.uri.toString())
    e.cambios = vistos.size
    if (s.HEAD) { e.rama = s.HEAD.name || ''; e.subir = s.HEAD.ahead || 0; e.bajar = s.HEAD.behind || 0 }
  }
  return e
}
const avisar = (m) => { for (const w of vistas) w.postMessage(m) }
let espera; const pronto = () => { clearTimeout(espera); espera = setTimeout(() => avisar({ estado: estado() }), 300) }

function proyectos() {
  const base = path.join(os.homedir(), 'Proyectos')
  try {
    return fs.readdirSync(base, { withFileTypes: true }).filter((d) => d.isDirectory() && fs.existsSync(path.join(base, d.name, '.git')))
      .map((d) => ({ nombre: d.name, ruta: path.join(base, d.name) })).sort((a, b) => a.nombre.localeCompare(b.nombre))
  } catch { return [] }
}
const esc = (t) => t.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])

function pagina(web, inicio) {
  const n = [...Array(24)].map(() => Math.random().toString(36)[2] || 'x').join('')
  const js = web.asWebviewUri(vscode.Uri.file(path.join(__dirname, 'gato.js')))
  const css = web.asWebviewUri(vscode.Uri.file(path.join(__dirname, 'gato.css')))
  const lista = inicio ? proyectos().map((p) => `<button data-abrir="${esc(p.nombre)}"><i>▸</i>${esc(p.nombre)}</button>`).join('') : ''
  const acciones = [['grafico', 'Ver Git', 'Ctrl Alt G'], ['buscar', 'Buscar archivo', 'Ctrl P'], ['carpeta', 'Abrir carpeta', ''], ['terminal', 'Terminal', '']]
    .map(([a, t, k]) => `<button data-accion="${a}"><i>▸</i>${t}${k ? `<kbd>${k}</kbd>` : ""}</button>`).join('')
  return `<!DOCTYPE html><html lang="es"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src ${web.cspSource}; script-src 'nonce-${n}'">
<link rel="stylesheet" href="${css}"></head><body class="${inicio ? 'inicio' : 'vista'}">
${inicio ? '<pre id="titulo" aria-label="Code"></pre>' : ''}
<div id="caja"><p id="globo"></p><pre id="gato" aria-label="Gato ASCII"></pre></div>
${inicio ? `<main><section><h2>proyectos</h2>${lista || '<p>No hay proyectos en la carpeta Proyectos.</p>'}</section><section><h2>acciones</h2>${acciones}</section></main>` : ''}
<script nonce="${n}" src="${js}"></script></body></html>`
}
function preparar(web, inicio, alCerrar) {
  web.options = { enableScripts: true, localResourceRoots: [vscode.Uri.file(__dirname)] }
  web.html = pagina(web, inicio)
  web.onDidReceiveMessage((m) => {
    if (m.listo) web.postMessage({ estado: estado() })
    if (m.abrir) { const p = proyectos().find((x) => x.nombre === m.abrir); if (p) vscode.commands.executeCommand('vscode.openFolder', vscode.Uri.file(p.ruta)) }
    const c = { grafico: 'git-log--graph.start', buscar: 'workbench.action.quickOpen', carpeta: 'workbench.action.files.openFolder', terminal: 'workbench.action.terminal.toggleTerminal' }[m.accion]
    if (c) vscode.commands.executeCommand(c)
  })
  vistas.add(web); alCerrar(() => vistas.delete(web))
}
function abrirInicio() {
  if (panel) return panel.reveal()
  panel = vscode.window.createWebviewPanel('mascota.inicio', 'Inicio', vscode.ViewColumn.Active, { enableScripts: true })
  preparar(panel.webview, true, (f) => panel.onDidDispose(() => { f(); panel = null }))
}

exports.activate = async (ctx) => {
  const proveedor = { resolveWebviewView: (v) => preparar(v.webview, false, (f) => v.onDidDispose(f)) }
  ctx.subscriptions.push(
    vscode.window.registerWebviewViewProvider('mascota.explorador', proveedor),
    vscode.window.registerWebviewViewProvider('mascota.git', proveedor),
    vscode.commands.registerCommand('mascota.inicio', abrirInicio),
    vscode.workspace.onDidChangeTextDocument((e) => { if (e.document.uri.scheme === 'file' && e.contentChanges.length) { ultimo = Date.now(); avisar({ tecla: 1 }) } }),
    vscode.window.onDidChangeTextEditorSelection(() => { ultimo = Date.now() }),
    vscode.workspace.onDidSaveTextDocument(() => avisar({ guardado: 1 })),
    vscode.window.onDidChangeActiveTextEditor(pronto),
    vscode.languages.onDidChangeDiagnostics(pronto))
  const reloj = setInterval(pronto, 60000); ctx.subscriptions.push({ dispose: () => clearInterval(reloj) })
  // La primera vez deja a la vista el panel lateral con la mascota desplegada
  const vacio = !vscode.window.tabGroups.all.some((g) => g.tabs.length)
  if (!ctx.globalState.get('desplegada')) {
    await ctx.globalState.update('desplegada', true)
    for (const v of ['mascota.git', 'mascota.explorador']) try { await vscode.commands.executeCommand(v + '.focus') } catch {}
  }
  if (vacio) abrirInicio()
  const ext = vscode.extensions.getExtension('vscode.git')
  if (ext) {
    try { git = (ext.isActive ? ext.exports : await ext.activate()).getAPI(1) } catch { return }
    const seguir = (r) => ctx.subscriptions.push(r.state.onDidChange(pronto))
    git.repositories.forEach(seguir); ctx.subscriptions.push(git.onDidOpenRepository((r) => { seguir(r); pronto() })); pronto()
  }
}
