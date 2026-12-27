#!/usr/bin/env bash
# Trae al repositorio la configuración actual de este equipo, sin datos personales. No sube nada.
# Uso: scripts/sincronizar.sh     y después: git diff
set -euo pipefail
cd "$(dirname "$0")/.."
RUTAS=(.local/share/ascii-desk .config/niri .config/quickshell/{chuleta,ficha,juegos,volumen} .config/kitty .config/fish .config/fastfetch
  .config/btop .config/cava .config/MangoHud .config/starship.toml .config/gtk-3.0 .config/gtk-4.0 .config/qt6ct .config/spicetify/{Themes,Extensions}
  .config/obs-studio/themes ".config/Code - OSS/User/settings.json" .config/systemd/user/{ascii-desk,espacios,volumenes}.service
  .local/bin/{btop-grande,chuleta,ciclar,espacios,ficha,fondo,inir-retoques,juegos,jugar,pvz,spotify-ascii,volumen,volumenes})
for r in "${RUTAS[@]}"; do
  [ -e "$HOME/$r" ] || { echo "no está: ~/$r"; continue; }
  rm -rf -- "./$r"; mkdir -p "./$(dirname "$r")"; cp -rL -- "$HOME/$r" "./$r"
done
find .config .local \( -name __pycache__ -o -name fish_variables -o -name '*.old' -o -name '*.log' \) -prune -exec rm -rf {} +
python3 - <<'P'
import json,os
c=json.load(open(os.path.expanduser("~/.config/inir/config.json"))); c.pop("hotspot",None)
def limpia(o):
    if isinstance(o,dict): return {k:limpia(v) for k,v in o.items() if not (k.startswith("enable") and k.endswith("Code") and k not in ("enableVSCode","enableOpenCode"))}
    if isinstance(o,list): return [limpia(x) for x in o]
    return "" if isinstance(o,str) and "/Descargas" in o else o
c=limpia(c)
json.dump(c,open(".config/inir/config.json","w"),indent=2,ensure_ascii=False); open(".config/inir/config.json","a").write("\n")
P
scripts/revisar.sh
