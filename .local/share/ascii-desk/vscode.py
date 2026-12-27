#!/usr/bin/env python3
"""vscode.py '#rrggbb': pone el color de acento del fondo en VS Code (solo toca workbench.colorCustomizations)."""
import json,os,sys
P=os.path.expanduser("~/.config/Code - OSS/User/settings.json"); A=sys.argv[1]
LLENO="focusBorder activityBarBadge.background badge.background button.background editorCursor.foreground terminalCursor.foreground progressBar.background textLink.foreground list.highlightForeground tab.activeBorderTop panelTitle.activeBorder activityBar.activeBorder activityBarTop.activeBorder editorLineNumber.activeForeground statusBarItem.remoteBackground editorBracketMatch.border inputOption.activeBorder pickerGroup.foreground settings.modifiedItemIndicator".split()
SUAVE={"editor.selectionBackground":"3a","editor.findMatchBackground":"66","editor.findMatchHighlightBackground":"33","scrollbarSlider.background":"22","scrollbarSlider.hoverBackground":"44","scrollbarSlider.activeBackground":"66","editorIndentGuide.activeBackground1":"88"}
OSCURO="activityBarBadge.foreground badge.foreground button.foreground statusBarItem.remoteForeground".split()
try: s=json.load(open(P))
except (OSError,ValueError): sys.exit("settings.json con comentarios o ausente: no se toca")
c=s.setdefault("workbench.colorCustomizations",{}); old=dict(c)
c.update({k:A for k in LLENO}); c.update({k:A+v for k,v in SUAVE.items()}); c.update({k:"#0b0b0d" for k in OSCURO})
if c!=old: open(P+".tmp","w").write(json.dumps(s,indent=4,ensure_ascii=False)); os.replace(P+".tmp",P)
