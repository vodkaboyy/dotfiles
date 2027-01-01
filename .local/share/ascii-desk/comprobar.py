#!/usr/bin/env python3
"""Comprueba que todas las piezas lleven el mismo color de acento."""
import os,re,json,sys
H=os.path.expanduser("~"); D=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,D); import theme
a=json.load(open(theme.F))["acc"]; A="#%02x%02x%02x"%tuple(a); R=",".join(map(str,a)); Z=";".join(map(str,a)); mal=0
V=H+"/.var/app/"
for n,p,q in (("paleta de la barra",H+"/.local/state/quickshell/user/generated/colors.json",A),("barra (iNiR)",H+"/.config/inir/config.json",A),("widgets btop",D+"/themes/ascii-mono.theme",A),("VS Code",H+"/.config/Code - OSS/User/settings.json",A),
 ("Discord",V+"dev.vencord.Vesktop/config/vesktop/themes/ascii.theme.css",A),("OBS",H+"/.config/obs-studio/themes/Ascii.ovt",A),("OnlyOffice",H+"/.local/share/onlyoffice/desktopeditors/uithemes/theme-ascii.json",A),
 ("ZapZap chats",V+"com.rtosta.zapzap/data/ZapZap/customizations/global/css/ascii.css",A),("ZapZap barras",V+"com.rtosta.zapzap/config/ascii/acento.txt",A),("Brave inicio",D+"/inicio/tema.js",A),
 ("FPS",H+"/.config/MangoHud/MangoHud.conf",A[1:]),("terminal (datos)",H+"/.config/fastfetch/config.jsonc",Z),("terminal",H+"/.config/kitty/ascii.conf",A),("terminal foot",H+"/.config/foot/colores.ini",A[1:]),("indicador",H+"/.config/starship.toml",A),("Spotify",H+"/.config/spicetify/Themes/InirTUI/color.ini",A[1:]),("GTK 3",H+"/.config/gtk-3.0/gtk.css",A),("GTK 4",H+"/.config/gtk-4.0/gtk.css",A),("archivos (yazi)",H+"/.config/yazi/flavors/ii-auto.yazi/flavor.toml",A),("Dolphin/KDE",H+"/.config/kdeglobals",R)):
    try: ok=q.lower() in open(p,errors="ignore").read().lower()
    except OSError: ok=False
    mal+=not ok; print("bien" if ok else "MAL ",n)
print("acento",A,"elegido:",theme.elegido() or "auto","| fallos:",mal); sys.exit(mal>0)
