// Relee colors.css y user.css cada pocos segundos: Spotify cambia de color con el fondo sin reabrirse.
(function coloresVivos() {
  const antes = {}, hojas = {};
  async function mirar() {
    for (const f of ["colors.css", "user.css"]) {
      try {
        const r = await fetch(f + "?t=" + Date.now(), { cache: "no-store" });
        const css = await r.text();
        if (!r.ok || !css.includes("--spice-") || css === antes[f]) continue;
        if (antes[f] !== undefined) {
          if (!hojas[f]) { hojas[f] = document.createElement("style"); document.querySelector(`link.userCSS[href="${f}"]`)?.after(hojas[f]); if (!hojas[f].isConnected) document.body.appendChild(hojas[f]); }
          hojas[f].textContent = css;
        }
        antes[f] = css;
      } catch (e) { /* se reintenta */ }
    }
  }
  mirar(); setInterval(mirar, 4000);
})();
