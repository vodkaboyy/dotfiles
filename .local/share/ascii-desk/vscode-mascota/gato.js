const vs = acquireVsCodeApi(), $ = (i) => document.getElementById(i)
const quieto = matchMedia('(prefers-reduced-motion: reduce)').matches
let e = { errores: 0, cambios: 0, subir: 0, bajar: 0, rama: '', quieto: false }, n = 0, mira = 0, teclas = 0, mimos = 0, feliz = 0
const TITULO = ['█████  █████  ████   █████', '██     ██ ██  ██ ██  ██   ', '██     ██ ██  ██ ██  ████ ', '██     ██ ██  ██ ██  ██   ', '█████  █████  ████   █████']
const pl = (k, a, b) => `<b>${k}</b> ${k === 1 ? a : b}`
function frase() {
  if (mimos > 0) return '<b>♥</b> prrr… <b>♥</b>'
  if (feliz > 0) return 'guardado'
  if (teclas > 0) return 'tac tac tac'
  if (e.errores) return pl(e.errores, 'error por arreglar', 'errores por arreglar')
  if (e.quieto) return 'zzz…'
  if (e.cambios) return pl(e.cambios, 'cambio sin confirmar', 'cambios sin confirmar')
  if (e.subir) return pl(e.subir, 'cambio por subir', 'cambios por subir')
  if (e.bajar) return pl(e.bajar, 'cambio por bajar', 'cambios por bajar')
  return e.rama ? `todo al día en <b></b>` : 'hola'
}
function dibuja() {
  const duerme = e.quieto && !teclas && !mimos, parpadeo = n % 23 === 0
  const o = mimos ? '^' : duerme || parpadeo ? '-' : e.errores && !teclas ? 'ò' : 'o'
  const v = duerme || mimos ? 0 : teclas ? 0 : mira, boca = mimos || feliz ? 'w' : e.errores && !teclas ? '~' : '^'
  const ojo = (c) => `<b>${c}</b>`, p = teclas && n % 2
  const cola = ['~', '-', '~', '_'][(n >> 2) % 4]
  const marca = mimos ? ['♥   ♥', '  ♥  '][(n >> 2) % 2] : duerme ? ['z    ', ' z   ', '  Z  '][(n >> 3) % 3] : ''
  const chico = document.body.classList.contains('vista')
  $('gato').innerHTML = [
    ...(chico ? [] : [`      <b>${marca.padEnd(7)}</b>       `]),
    '     /\\_____/\\      ',
    `    /${' '.repeat(2 + v)}${ojo(o)}   ${ojo(o)}${' '.repeat(2 - v)}\\     `,
    `   ( ==  ${boca}  == )    `,
    '    )         (     ',
    `   (           )  ${cola} `,
    teclas ? `  ( (${p ? '_' : ' '} )   (${p ? ' ' : '_'} ) )/  ` : '  ( (  )   (  ) )/  ',
    teclas ? ' [<b>▪▪▪▪▪▪▪▪▪▪▪▪▪▪▪</b>]  ' : ' (__(__)___(__)__)  '].join('\n')
  const f = frase(); if ($('globo').dataset.f !== f + e.rama) { $('globo').dataset.f = f + e.rama; $('globo').innerHTML = f; if (f.endsWith('<b></b>')) $('globo').querySelector('b').textContent = e.rama }
  if ($('titulo')) { const c = quieto ? -9 : (n * 0.8) % 60 - 8; $('titulo').innerHTML = TITULO.map((l) => [...l].map((x, i) => (x !== ' ' && Math.abs(i - c) < 3 ? `<b>${x}</b>` : x)).join('')).join('\n') }
  n++; if (teclas) teclas--; if (mimos) mimos--; if (feliz) feliz--
}
addEventListener('message', ({ data: m }) => { if (m.estado) e = m.estado; if (m.tecla) { teclas = 8; e.quieto = false } if (m.guardado) feliz = 12; if (quieto) dibuja() })
addEventListener('mousemove', (m) => { const r = $('gato').getBoundingClientRect(); mira = Math.max(-1, Math.min(1, Math.round((m.clientX - r.left - r.width / 2) / 60))) })
$('caja').addEventListener('click', () => { mimos = 18; if (quieto) dibuja() })
document.querySelectorAll('button').forEach((b) => b.addEventListener('click', () => vs.postMessage({ ...b.dataset })))
dibuja(); if (!quieto) setInterval(() => { if (!document.hidden) dibuja() }, 140)
vs.postMessage({ listo: 1 })
