#!/usr/bin/env bash
# Paso 1: comprueba el equipo e instala los programas que faltan.
# Uso: scripts/preparar.sh [--solo-mirar]
set -uo pipefail
[ "$(id -u)" -ne 0 ] || { echo "No lo ejecutes como administrador: pedirá tu contraseña cuando haga falta." >&2; exit 1; }
bien() { echo "  ✓ $1"; }; falta() { echo "  ✗ $1"; }

echo "Sistema"
command -v pacman >/dev/null || { falta "Hace falta CachyOS o Arch Linux: aquí no está pacman."; exit 1; }
bien "$(. /etc/os-release; echo "$PRETTY_NAME")"
[ -d /sys/class/power_supply ] && ls /sys/class/power_supply | grep -q '^BAT' && bien "Es una laptop: la barra mostrará la batería"

NECESARIOS=(git niri xwayland-satellite quickshell foot fish starship btop cava fastfetch jq playerctl libpulse
  python-numpy python-pillow rust ttf-jetbrains-mono-nerd ttf-material-symbols-variable)
faltan=(); for p in "${NECESARIOS[@]}"; do pacman -T "$p" >/dev/null || faltan+=("$p"); done
echo; echo "Programas"
if [ ${#faltan[@]} -eq 0 ]; then bien "Están todos"
elif [ "${1:-}" = "--solo-mirar" ]; then falta "Faltan: ${faltan[*]}"
else
  echo "  Faltan: ${faltan[*]}"
  sudo pacman -Syu --needed "${faltan[@]}" || { falta "No se pudieron instalar. Lee el mensaje de arriba."; exit 1; }
  bien "Instalados"
fi

echo; echo "iNiR (la barra)"
if [ -d "$HOME/.config/quickshell/inir" ]; then bien "Instalado, versión $(cat "$HOME/.config/quickshell/inir/VERSION" 2>/dev/null || echo desconocida)"
else
  falta "Falta. Instálalo con estos comandos y entra una vez en la sesión de niri:"
  echo "      git clone https://github.com/snowarch/inir.git ~/inir"
  echo "      cd ~/inir && ./setup install"
  exit 3
fi
echo; echo "Listo. Sigue con: scripts/instalar.sh --simular"
