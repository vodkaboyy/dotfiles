#!/bin/sh
# steam-pedir.sh APPID CARPETA NOMBRE : con Steam cerrado, pide que descargue esa app en el SSD al abrirlo
P="$HOME/.local/share/Steam/steamapps"; f="$P/appmanifest_$1.acf"; [ -f "$f" ] && exit 0
printf '"AppState"\n{\n\t"appid"\t\t"%s"\n\t"Universe"\t\t"1"\n\t"name"\t\t"%s"\n\t"StateFlags"\t\t"1026"\n\t"installdir"\t\t"%s"\n}\n' "$1" "$3" "$2" > "$f"
