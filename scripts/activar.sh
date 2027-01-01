#!/usr/bin/env bash
# Paso 3: enciende los widgets, prepara Code y comprueba que todo quedó bien. Se puede repetir.
set -uo pipefail
cd "$(dirname "$0")/.."
[ "$(id -u)" -ne 0 ] || { echo "No lo ejecutes como administrador." >&2; exit 1; }
mal=0; bien() { echo "  ✓ $1"; }; falla() { echo "  ✗ $1"; mal=1; }
A="$HOME/.local/share/ascii-desk"
[ -d "$A" ] || { echo "Primero ejecuta scripts/instalar.sh" >&2; exit 1; }

echo "Barra"
if [ -d "$HOME/.config/quickshell/inir" ]; then
  if python3 "$HOME/.local/bin/inir-retoques" >/dev/null 2>&1; then bien "Bloqueo, carrusel y números propios"; else falla "inir-retoques falló: ejecútalo a mano para ver por qué"; fi
else falla "Falta iNiR: scripts/preparar.sh dice cómo instalarlo"; fi

echo "Fondos"
F="$HOME/Imágenes/Wallpapers"; mkdir -p "$F"
if [ -n "$(ls -A "$F")" ]; then bien "$(ls "$F" | wc -l) en $F"; else echo "  · Pon al menos una imagen en $F"; fi

echo "Widgets"
if command -v cargo >/dev/null; then
  if cargo build --release --manifest-path vkwidgets/Cargo.toml; then
    install -Dm755 vkwidgets/target/release/vkwidgets "$HOME/.local/bin/vkwidgets"; bien "vkwidgets compilado e instalado"
  else falla "vkwidgets no compiló: lee el mensaje de arriba (la primera vez necesita internet)"; fi
else falla "Falta Rust: sudo pacman -S rust"; fi

echo "Widgets y servicios"
systemctl --user daemon-reload
for s in ascii-desk espacios volumenes; do
  systemctl --user add-wants niri.service "$s.service" >/dev/null 2>&1 || falla "$s no se pudo activar"
  if systemctl --user -q is-active niri.service; then
    systemctl --user restart "$s"; sleep 2
    if systemctl --user -q is-active "$s"; then bien "$s"; else falla "$s no arranca: journalctl --user -u $s -n 20"; fi
  else echo "  · $s arrancará al entrar en niri"; fi
done

echo "Code"
if command -v code >/dev/null; then
  t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
  for x in vscode-tema vscode-mascota; do
    if python3 "$A/vsix.py" "$A/$x" "$t/$x.vsix" && code --install-extension "$t/$x.vsix" --force >/dev/null 2>&1; then bien "$x"; else falla "$x"; fi
  done
  while read -r e; do
    if code --install-extension "$e" >/dev/null 2>&1; then bien "$e"; else falla "$e (¿hay internet?)"; fi
  done < extensiones-code.txt
else echo "  · No está instalado. Es opcional: sudo pacman -S code"; fi

echo "niri"
if niri validate >/dev/null 2>&1; then bien "Configuración válida"; else falla "niri validate muestra qué línea está mal"; fi

echo
if [ $mal -eq 0 ]; then echo "Todo listo. Cierra la sesión (Win + Shift + Q) y vuelve a entrar."; else echo "Quedó algo marcado con ✗. Arréglalo y repite scripts/activar.sh"; fi
exit $mal
