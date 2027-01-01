#!/usr/bin/env bash
# Trae al repositorio la configuración actual de este equipo, sin datos personales. No sube nada.
# Uso: scripts/sincronizar.sh     y después: git diff
set -euo pipefail
cd "$(dirname "$0")/.."
RUTAS=(.local/share/ascii-desk .config/niri .config/quickshell/{chuleta,ficha,juegos,volumen} .config/foot .config/fish .config/fastfetch
  .config/btop .config/cava .config/MangoHud .config/starship.toml .config/gtk-3.0 .config/gtk-4.0 .config/qt6ct .config/spicetify/{Themes,Extensions}
  .config/obs-studio/themes "Imágenes/Arte-ASCII" ".config/Code - OSS/User/settings.json" .config/systemd/user/{ascii-desk,espacios,volumenes}.service
  .local/bin/{btop-grande,chuleta,ciclar,espacios,ficha,fondo,inir-retoques,juegos,jugar,pvz,spotify-ascii,volumen,volumenes})
for r in "${RUTAS[@]}"; do
  [ -e "$HOME/$r" ] || { echo "no está: ~/$r"; continue; }
  rm -rf -- "./$r"; mkdir -p "./$(dirname "$r")"; cp -rL -- "$HOME/$r" "./$r"
done
# Los widgets (Rust) viven aparte en el equipo: aquí va su código
if [ -d "$HOME/Proyectos/vkwidgets" ]; then
  rm -rf vkwidgets; mkdir vkwidgets; cp -r "$HOME/Proyectos/vkwidgets/"{Cargo.toml,Cargo.lock,README.md,src} vkwidgets/
  sed -i '/activar\.py/d' vkwidgets/README.md
fi
# Programas míos que no van en el repositorio
python3 - <<'Q'
import re
def quita(p, patron, nuevo=""):
    s=open(p).read(); open(p,"w").write(re.sub(patron,nuevo,s,flags=re.M))
quita(".config/niri/config.d/90-user-extra.kdl", r"^//.*[C]laude.*\n|^spawn-at-startup \"[c]laude.*\n")
quita(".config/niri/config.d/50-startup.kdl", r"editor like [C]hatGPT's", "web editor")
quita(".local/bin/espacios", r"\([C]laude al iniciar sesión\) ", "")
Q
find .config .local \( -name __pycache__ -o -name fish_variables -o -name bookmarks -o -name '*.old' -o -name '*.log' \) -prune -exec rm -rf {} +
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
