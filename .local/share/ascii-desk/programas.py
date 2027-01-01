#!/usr/bin/env python3
"""programas.py '#rrggbb': tema en blanco y negro con el acento del fondo para Discord (Vesktop), OBS, ZapZap y OnlyOffice."""
import os,re,sys
H=os.path.expanduser("~"); D=os.path.dirname(os.path.abspath(__file__)); A=sys.argv[1]
if not re.fullmatch(r"#[0-9a-fA-F]{6}",A): sys.exit("color no válido")
def osc(k): return "#%02x%02x%02x"%tuple(round(int(A[i:i+2],16)*k) for i in(1,3,5))
def pon(p,t):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    try:
        if open(p).read()==t: return
    except OSError: pass
    open(p+".tmp","w").write(t); os.replace(p+".tmp",p)
GRIS=12       # cuánto se aclaran los negros: base gris oscuro #17171a en todos los programas
def gris(t):
    """aclara los tonos casi negros (los demás no cambian)"""
    def f(m):
        c=[int(m[1][i:i+2],16) for i in(0,2,4)]
        return "#"+"".join("%02x"%min(255,x+GRIS) for x in c) if max(c)<0x40 and max(c)-min(c)<=9 else m[0]
    return re.sub(r"#([0-9a-fA-F]{6})\b",f,t)
ULT=os.path.expanduser("~/.cache/ascii-desk/ultimo-acento")
try: VIEJO=open(ULT).read().strip()
except OSError: VIEJO=""
def molde(n):
    t=open(D+"/temas/"+n).read()
    for k,v in dict(ACC=A,ACC2=osc(.86),ACC3=osc(.7),ACC4=osc(.5),ACC5=osc(.3),ACCH=A[1:],RGB=";".join(str(int(A[i:i+2],16)) for i in(1,3,5))).items(): t=t.replace("{"+k+"}",v)
    import base64
    t=gris(t)
    return re.sub(r"\{IMG:(\w+)\}",lambda m:'url("data:image/png;base64,'+base64.b64encode(open(D+"/temas/zapzap-"+m[1]+".png","rb").read()).decode()+'")',t)
pon(H+"/.var/app/dev.vencord.Vesktop/config/vesktop/themes/ascii.theme.css",molde("discord.css"))
pon(H+"/.config/obs-studio/themes/Ascii.ovt",molde("obs.ovt"))
pon(H+"/.local/share/onlyoffice/desktopeditors/uithemes/theme-ascii.json",molde("onlyoffice.json"))
pon(H+"/.var/app/com.rtosta.zapzap/data/ZapZap/customizations/global/css/ascii.css",molde("zapzap.css"))
pon(H+"/.var/app/com.rtosta.zapzap/config/ascii/acento.txt",A)
# icono de ZapZap: globo de píxeles con la Z del color del fondo
for _i in(H+"/.local/share/icons/yet-another-monochrome-icon-set/apps/scalable",H+"/.local/share/icons/hicolor/scalable/apps"):
    pon(_i+"/com.rtosta.zapzap.svg",molde("zapzap.svg"))
# el editor de OnlyOffice no lee bien los temas propios: un complemento le pone estos colores
import json,shutil
C=H+"/.local/share/onlyoffice/desktopeditors/data/sdkjs-plugins/{A5C11DE5-0A5C-4000-8000-A5C11DE50001}"
shutil.copytree(D+"/temas/onlyoffice-complemento",C,dirs_exist_ok=True)
pon(C+"/tema.js","window.TEMA="+json.dumps(json.loads(molde("onlyoffice.json"))["colors"])+";\n")

# contador de FPS de los juegos y datos de la terminal
pon(H+"/.config/MangoHud/MangoHud.conf",molde("mangohud.conf"))
pon(H+"/.config/fastfetch/config.jsonc",molde("fastfetch.jsonc"))
# Dolphin y demás programas de KDE: negro, blanco y el acento
import subprocess
def rgb(h):
    h=gris(h)
    return ",".join(str(int(h[i:i+2],16)) for i in(1,3,5))
def seccion(n,bg,alt,fg="#ececf0"):
    return f"[{n}]\nBackgroundAlternate={rgb(alt)}\nBackgroundNormal={rgb(bg)}\nDecorationFocus={rgb(A)}\nDecorationHover={rgb(osc(.7))}\nForegroundActive={rgb(A)}\nForegroundInactive={rgb('#86868e')}\nForegroundLink={rgb(A)}\nForegroundNegative={rgb('#e6a3a3')}\nForegroundNeutral={rgb('#c4c4ca')}\nForegroundNormal={rgb(fg)}\nForegroundPositive={rgb(A)}\nForegroundVisited={rgb(osc(.7))}\n"
SEC={k:seccion(k,*v) for k,v in {"Colors:Button":("#17171b","#1e1e23"),"Colors:Complementary":("#0b0b0d","#121215"),"Colors:Header":("#0b0b0d","#121215"),"Colors:Header][Inactive":("#0b0b0d","#121215"),"Colors:Menu":("#101013","#17171b"),"Colors:Selection":(osc(.38),osc(.3),"#ffffff"),"Colors:Tooltip":("#101013","#17171b"),"Colors:View":("#0b0b0d","#101013"),"Colors:Window":("#0b0b0d","#121215")}.items()}
SEC["WM"]=f"[WM]\nactiveBackground={rgb('#0b0b0d')}\nactiveBlend={rgb('#0b0b0d')}\nactiveForeground={rgb('#ececf0')}\ninactiveBackground={rgb('#0b0b0d')}\ninactiveBlend={rgb('#0b0b0d')}\ninactiveForeground={rgb('#86868e')}\n"
SEC["ColorEffects:Inactive"]="[ColorEffects:Inactive]\nChangeSelectionColor=false\nEnable=false\n"
pon(H+"/.local/share/color-schemes/Ascii.colors","\n".join(SEC.values())+"\n[General]\nColorScheme=Ascii\nName=Ascii\n")
K=H+"/.config/kdeglobals"
try: k=open(K).read()
except OSError: k=""
if k:
    B=[b for b in re.split(r"(?m)^(?=\[)",k) if b.strip() and b.split("\n",1)[0].strip()[1:-1] not in SEC]
    n="\n".join(b.rstrip("\n")+"\n" for b in B+list(SEC.values()))
    n=re.sub(r"(?m)^ColorScheme=.*$","ColorScheme=Ascii",n); n=re.sub(r"(?m)^font=Roboto Flex,11","font=JetBrainsMono Nerd Font,10",n)
    if n!=k:
        pon(K,n); subprocess.run(["dbus-send","--session","--type=signal","/KGlobalSettings","org.kde.KGlobalSettings.notifyChange","int32:0","int32:0"],stderr=subprocess.DEVNULL)

# lo que iNiR pinta con varios colores (GTK, terminal, Spotify…): se deja en gris + el acento; solo los avisos de error siguen rojizos
import colorsys,glob
_h=colorsys.rgb_to_hsv(*(int(A[i:i+2],16)/255 for i in(1,3,5))); BLANCO=_h[1]<.08
def neutro(m):
    x=m[0].lstrip("#"); r,g,b=(int(x[i:i+2],16)/255 for i in(0,2,4)); h,s,v=colorsys.rgb_to_hsv(r,g,b)
    # lo que ya está unificado no se vuelve a tocar: si cambiara un poco en cada pasada, iNiR y este programa se perseguirían sin fin
    if x.lower()=="e69e9e" or (r==g and r>=.09 and abs(b-min(1,r*1.03+.004))<.006): return m[0]
    if v>=.42 and .17<=s<=.56 and min(abs(h-_h[0]),1-abs(h-_h[0]))<.012 and not BLANCO: return m[0]
    if x.lower() in ROJOS: c=(.90,.62,.62)
    elif s<.17 or v<.42: q=.299*r+.587*g+.114*b; q=.091 if q<.1 else q; c=(q,q,min(1,q*1.03+.004))
    else: c=colorsys.hsv_to_rgb(_h[0],0 if BLANCO else min(s,.55),v)
    y="".join("%02x"%round(255*k) for k in c); return ("#" if m[0][0]=="#" else "")+y
try:
    _c=__import__("json").load(open(H+"/.local/state/quickshell/user/generated/colors.json")); ROJOS={_c.get(k,"").lstrip("#").lower() for k in("error","on_error_container")}; PRI=_c.get("primary","").lstrip("#").lower()
except (OSError,ValueError): ROJOS=set(); PRI=""
def unifica(p,pat=r"#[0-9a-fA-F]{6}\b"):
    try: t=open(p).read()
    except OSError: return
    if re.fullmatch("#[0-9a-fA-F]{6}",VIEJO): t=re.sub(r"(?i)"+VIEJO[1:]+r"\b",A[1:],t)
    if PRI: t=re.sub(r"(?i)\b"+PRI+r"\b",A[1:],t)
    pon(os.path.realpath(p),re.sub(pat,lambda m:m[0] if m[0].lstrip("#").lower()==A[1:].lower() else neutro(m),t))
for p in ("/.local/state/quickshell/user/generated/colors.json","/.config/gtk-3.0/gtk.css","/.config/gtk-4.0/gtk.css","/.config/yazi/flavors/ii-auto.yazi/flavor.toml","/.config/btop/themes/ii-auto.theme"): unifica(H+p)
# terminal: 16 colores = grises y cuatro intensidades del acento (rojizo solo para errores)
def cl(k): return "#%02x%02x%02x"%tuple(round(int(A[i:i+2],16)+(255-int(A[i:i+2],16))*k) for i in(1,3,5))
P16=["#232327","#e09a9a",osc(.82),cl(.45),A,osc(.7),cl(.25),"#c4c4ca","#6a6a74","#eeb4b4",cl(.2),cl(.65),cl(.35),osc(.9),cl(.55),"#ffffff"]
FG,BG="#dcdce2","#17171a"
pon(H+"/.config/kitty/ascii.conf",f"# lo escribe programas.py\nforeground {FG}\nbackground {BG}\ncursor {A}\ncursor_text_color {BG}\nselection_background {osc(.38)}\nselection_foreground #ffffff\nurl_color {A}\n"+"".join(f"color{i} {c}\n" for i,c in enumerate(P16)))
# foot (la terminal principal): mismos colores, sin el "#"
pon(H+"/.config/foot/colores.ini",f"# lo escribe programas.py\n[colors-dark]\nforeground={FG[1:]}\nbackground={BG[1:]}\ncursor={BG[1:]} {A[1:]}\nselection-background={osc(.38)[1:]}\nselection-foreground=ffffff\nurls={A[1:]}\n"+"".join(f"{'regular' if i<8 else 'bright'}{i%8}={c[1:]}\n" for i,c in enumerate(P16)))
SEQ="".join(f"\x1b]4;{i};{c}\x1b\\" for i,c in enumerate(P16))+f"\x1b]10;{FG}\x1b\\\x1b]11;{BG}\x1b\\\x1b]12;{A}\x1b\\\x1b]17;{osc(.38)}\x1b\\"
_s=H+"/.local/state/quickshell/user/generated/terminal/sequences.txt"
if os.path.isdir(os.path.dirname(_s)): pon(_s,SEQ)
for t in glob.glob("/dev/pts/[0-9]*"):                 # terminales abiertas: cambian al momento
    try:
        if os.stat(t).st_uid==os.getuid():
            fd=os.open(t,os.O_WRONLY|os.O_NOCTTY|os.O_NONBLOCK); os.write(fd,SEQ.encode()); os.close(fd)
    except OSError: pass
# indicador de la terminal (starship): paleta "ii"
_p=H+"/.config/starship.toml"
try:
    t=open(_p).read(); N=dict(zip("black red green yellow blue magenta cyan white bright_black bright_red bright_green bright_yellow bright_blue bright_magenta bright_cyan bright_white".split(),P16))
    N.update(primary=A,onPrimary=BG,secondary=cl(.3),onSecondary=BG,tertiary=osc(.8),onTertiary=BG,surface=BG,onSurface=FG,background=BG,foreground=FG)
    pon(_p,re.sub(r"(?m)^(\w+) = '#[0-9a-fA-F]{6}'",lambda m:f"{m[1]} = '{N[m[1]]}'" if m[1] in N else m[0],t))
except OSError: pass
# Spotify
S={"accent":A,"accent-active":A,"accent-inactive":"#2f2f35","banner":A,"border-active":A,"border-inactive":"#2a2a31","header":"#8a8a93","highlight":"#26262b","highlight-elevated":"#2f2f35","main-elevated":"#1e1e22","main":BG,"notification":A,"notification-error":"#e09a9a","subtext":"#a2a2ab","text":"#ececf0"}
_d=H+"/.config/spicetify/Themes/InirTUI/"
try:
    t=open(_d+"color.ini").read(); pon(_d+"color.ini",re.sub(r"(?m)^([\w-]+)(\s*=\s*)[0-9a-fA-F]{6}",lambda m:m[1]+m[2]+S[m[1]][1:] if m[1] in S else m[0],t))
    t=open(_d+"user.css").read(); pon(_d+"user.css",re.sub(r"(--spice-(accent|accent-active|banner|border-active|notification):\s*)#[0-9a-fA-F]{6}",lambda m:m[1]+A,t))
except OSError: pass
# el arte del tema en Spotify: luna en el color del sistema y nubes grises (dibujos de arte-tema.py)
def arte_spotify():
    import io,base64
    from PIL import Image
    g=Image.open(D+"/temas/arte-gris.png").convert("LA"); c=Image.open(D+"/temas/arte-color.png").convert("LA")
    o=Image.new("RGBA",g.size)
    for im,tinte in((g,(210,210,216)),(c,tuple(int(A[i:i+2],16) for i in(1,3,5)))):
        k=Image.new("RGBA",g.size,tinte+(0,)); k.putalpha(im.getchannel("A")); o.alpha_composite(k)
    b=io.BytesIO(); o.save(b,"PNG",optimize=True)
    return ('/* === arte === */\n.view-homeShortcutsGrid-shortcuts::after { content: ""; order: -1; grid-column: 1 / -1; height: %dpx; max-width: 100%%; background: url("data:image/png;base64,%s") left center / contain no-repeat; pointer-events: none; }\n'
            '.view-homeShortcutsGrid-shortcuts::before { order: -1; }\n/* === fin arte === */\n')%(g.size[1],base64.b64encode(b.getvalue()).decode())
try:
    t=open(_d+"user.css").read(); n=re.sub(r"\n*/\* === arte.*?=== fin arte === \*/\n?","",t,flags=re.S).rstrip()+"\n\n"+arte_spotify()
    pon(_d+"user.css",n)
except OSError: pass
# el arte del tema en la pantalla de inicio de OnlyOffice (la enlaza onlyoffice-arte.sh)
try:
    import io,base64
    from PIL import Image
    g=Image.open(D+"/inir/bloqueo/nubes.png").convert("LA"); c=Image.open(D+"/inir/bloqueo/luna.png").convert("LA")
    o=Image.new("RGBA",g.size)
    for im,tinte in((g,(210,210,216)),(c,tuple(int(A[i:i+2],16) for i in(1,3,5)))):
        k=Image.new("RGBA",g.size,tinte+(0,)); k.putalpha(im.getchannel("A")); o.alpha_composite(k)
    b=io.BytesIO(); o.save(b,"PNG",optimize=True)
    pon(D+"/onlyoffice-inicio.js",'document.head.insertAdjacentHTML("beforeend",'+__import__("json").dumps('<style>body::after { content: ""; position: fixed; left: calc(50%% + 40px); bottom: 12px; transform: translateX(-50%%); width: min(%dpx, 70vw); height: min(%dpx, 38vh); background: url("data:image/png;base64,%s") center bottom / contain no-repeat; pointer-events: none; z-index: 0; opacity: .6; }</style>'%(g.size[0],g.size[1],base64.b64encode(b.getvalue()).decode()))+');\n')
except OSError: pass
pon(ULT,A)
