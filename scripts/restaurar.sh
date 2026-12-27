#!/usr/bin/env bash
# Deshace una instalación: devuelve los archivos guardados y quita los que eran nuevos.
# Uso: scripts/restaurar.sh ~/.config/respaldo-dotfiles-FECHA
set -euo pipefail
r="${1:-}"
[ -n "$r" ] && [ -d "$r" ] || { sed -n '2,3p' "$0"; ls -d "$HOME"/.config/respaldo-dotfiles-* 2>/dev/null || true; exit 2; }
case "$(basename "$r")" in respaldo-dotfiles-*) ;; *) echo "Esa carpeta no es un respaldo de scripts/instalar.sh." >&2; exit 2 ;; esac
r=$(cd "$r" && pwd)

if [ -f "$r/archivos-nuevos.txt" ]; then
  while IFS= read -r f; do rm -f -- "$HOME/$f"; done < "$r/archivos-nuevos.txt"
fi
cd "$r"
find . -type f ! -path ./archivos-nuevos.txt -print0 | while IFS= read -r -d '' f; do
  mkdir -p "$HOME/$(dirname "$f")"; cp -a "$f" "$HOME/$f"
done
echo "Listo: tu configuración anterior está de vuelta. El respaldo sigue en $r"
