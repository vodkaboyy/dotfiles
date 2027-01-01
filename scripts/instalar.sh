#!/usr/bin/env bash
# Copia esta configuración a tu carpeta personal. Antes guarda lo que vaya a reemplazar.
# Uso: scripts/instalar.sh [--simular] [escritorio] [terminal] [temas]     (sin grupos: los tres)
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(id -u)" -ne 0 ] || { echo "No lo ejecutes como administrador: es para tu carpeta personal." >&2; exit 1; }

ESCRITORIO=(.config/niri .config/inir .config/quickshell .config/systemd .local/share/ascii-desk .local/bin Imágenes/Arte-ASCII)
TERMINAL=(.config/foot .config/fish .config/starship.toml .config/btop .config/cava .config/fastfetch)
TEMAS=(.config/gtk-3.0 .config/gtk-4.0 .config/qt6ct .config/spicetify .config/obs-studio .config/MangoHud ".config/Code - OSS")

simular=0; rutas=()
for a in "$@"; do
  case "$a" in
    --simular) simular=1 ;;
    escritorio) rutas+=("${ESCRITORIO[@]}") ;;
    terminal) rutas+=("${TERMINAL[@]}") ;;
    temas) rutas+=("${TEMAS[@]}") ;;
    *) sed -n '2,3p' "$0"; exit 2 ;;
  esac
done
[ ${#rutas[@]} -gt 0 ] || rutas=("${ESCRITORIO[@]}" "${TERMINAL[@]}" "${TEMAS[@]}")

respaldo="$HOME/.config/respaldo-dotfiles-$(date +%Y%m%d-%H%M%S)"
nuevos=0; cambiados=0; iguales=0
tmp=$(mktemp); trap 'rm -f "$tmp"' EXIT

while IFS= read -r -d '' f; do
  destino="$HOME/$f"
  # Los archivos de texto llevan la ruta de tu carpeta personal, no la mía
  if grep -Iq . "$f"; then sed "s#/home/vodkaboy#$HOME#g" "$f" > "$tmp"; else cat "$f" > "$tmp"; fi
  if [ -e "$destino" ] && cmp -s "$tmp" "$destino"; then iguales=$((iguales + 1)); continue; fi
  if [ -e "$destino" ]; then
    cambiados=$((cambiados + 1)); echo "cambia  ~/$f"
    if [ $simular -eq 0 ]; then mkdir -p "$respaldo/$(dirname "$f")"; cp -aL "$destino" "$respaldo/$f"; fi
  else
    nuevos=$((nuevos + 1)); echo "nuevo   ~/$f"
    if [ $simular -eq 0 ]; then mkdir -p "$respaldo"; printf '%s\n' "$f" >> "$respaldo/archivos-nuevos.txt"; fi
  fi
  if [ $simular -eq 0 ]; then
    mkdir -p "$(dirname "$destino")"; cat "$tmp" > "$destino"
    if [ -x "$f" ]; then chmod +x "$destino"; fi
  fi
done < <(find "${rutas[@]}" -type f -print0)

echo; echo "$nuevos nuevos, $cambiados cambiados, $iguales iguales."
if [ $simular -eq 1 ]; then echo "Era una simulación: no se tocó nada."; exit 0; fi
echo "Ahora ejecuta: scripts/activar.sh"
if [ -d "$respaldo" ]; then echo "Lo anterior quedó en: $respaldo"; echo "Para volver atrás:   scripts/restaurar.sh \"$respaldo\""; fi
