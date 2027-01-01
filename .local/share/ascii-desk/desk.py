#!/usr/bin/env python3
"""Coloca los widgets ASCII en el fondo (capa bottom) y los pausa con un juego a pantalla completa."""
import subprocess,os,json,signal,time,sys
D=os.path.dirname(os.path.abspath(__file__)); W=f"{D}/widget.py"
# nombre: (x,y,ancho,alto,letra,opacidad,orden)
M=f"{D}/media.py"
# nombre: (x,y,ancho,alto,letra,opacidad,orden). Sin recuadros: el contraste lo da una sombra ovalada (MANCHAS)
P={"reloj":(36,66,640,240,17,0,["python3",W,"clock"]),
 "foto":(44,322,452,452,5,0,["python3",M,"cover"]),
 "info":(70,846,500,190,9,0,["python3",W,"info"]),
 "letra":(560,120,730,950,10,0,["python3",M,"lyrics"]),
 "nombre":(1290,58,610,130,9,0,["python3",W,"name"]),
 "pulso":(1330,212,580,350,9,0,["python3",W,"pulso"]),
 "lava":(1296,640,170,390,8,0,["python3",W,"lava"]),
 "bonsai":(1430,560,480,510,8,0,["python3",W,"bonsai"])}
# x,y del centro, ancho, alto, fuerza
MANCHAS=[[300,175,860,330,.86],[270,548,620,620,.7],[300,940,740,300,.88],[925,560,900,1000,.66],[925,985,900,420,.9],[1595,120,820,220,.8],[1590,385,820,480,.88],[1660,830,760,680,.84],[1380,835,300,520,.6]]
def pantalla():
    """Ancho y alto útiles de la primera pantalla. ASCII_PANTALLA=1366x768 sirve para probar otra medida."""
    try:
        if e:=os.environ.get("ASCII_PANTALLA"): return tuple(map(int,e.split("x")))
        o=json.loads(subprocess.run(["niri","msg","--json","outputs"],capture_output=True,text=True,timeout=3).stdout)
        l=[x["logical"] for x in o.values() if x.get("logical")]; l.sort(key=lambda r:(r["x"],r["y"])); return l[0]["width"],l[0]["height"]
    except Exception: return 1920,1080
def adapta():
    """Las medidas de arriba son para 1920x1080: en otra pantalla se reparten igual y la letra se ajusta."""
    W,H=pantalla(); fx,fy=W/1920,H/1080; k=min(fx,fy)
    if (W,H)==(1920,1080): return
    for n,(x,y,w,h,f,o,c) in P.items(): P[n]=(round(x*fx),round(y*fy),round(w*fx),round(h*fy),max(3,round(f*k*2)/2),o,c)
    MANCHAS[:]=[[round(x*fx),round(y*fy),round(w*fx),round(h*fy),s] for x,y,w,h,s in MANCHAS]
adapta()
C=os.path.expanduser("~/.cache/ascii-desk/")
def escena():
    """sombras y medusa (Quickshell)"""
    os.makedirs(C,exist_ok=True); open(C+"manchas.json","w").write(json.dumps(MANCHAS))
    open(C+"zonas.json","w").write(json.dumps([[x,y+(h//2 if n=="letra" else 0),w,h//2 if n=="letra" else h] for n,(x,y,w,h,*_) in P.items()]))      # donde se escucha el cursor
    if not os.path.exists(C+"vista.json"): open(C+"vista.json","w").write('{"medusa":true,"vacio":false}')
    e=dict(os.environ,QS_DISABLE_CRASH_HANDLER="1",QS_NO_RELOAD_POPUP="1")
    return subprocess.Popen(["qs","-p",D+"/medusa/shell.qml"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,env=e)
def start(n):
    x,y,w,h,f,o,c=P[n]
    op={"font_family":"JetBrainsMono Nerd Font Mono","font_size":f,"background":"#0b0b0d","foreground":"#d8d8dc","background_opacity":o,"window_padding_width":8 if o else 0,"placement_strategy":"center","cursor_blink_interval":0,"confirm_os_window_close":0,"update_check_interval":0,"allow_remote_control":"no"}
    a=["kitten","panel","--single-instance",f"--instance-group=ascii-{os.getpid()}-{f}{n if n=='foto' else ''}","--edge=none","--layer=bottom","--focus-policy=not-allowed","--exclusive-zone=-1",f"--margin-left={x}",f"--margin-top={y}",f"--columns={w}px",f"--lines={h}px",f"--class=ascii-{n}","--config=NONE"]
    for k,v in op.items(): a+=["-o",f"{k}={v}"]
    if n=="foto": a+=["-o","modify_font=cell_height -1px"]   # celdas de 4x8
    return subprocess.Popen(a+c,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,env=dict(os.environ,ASCII_SITIO=f"{x},{y},{w},{h}"))
def vivos():
    """widgets en marcha. Los que usan la misma letra comparten un solo proceso de kitty (ahorra memoria)"""
    r=set()
    for g in {id(p):p for p in G}.values():
        for k in kids(g.pid):
            try: c=open(f"/proc/{k}/cmdline").read().split("\0")
            except OSError: continue
            if len(c)>2 and c[1] in (W,M): r.add(c[2])
    return r
def kids(pid):
    r=[]
    for t in subprocess.run(["pgrep","-P",str(pid)],capture_output=True,text=True).stdout.split(): r+=[int(t)]+kids(t)
    return r
Q=None
def progs():
    r=[]
    for p in G:
        for k in kids(p.pid):
            try: n=open(f"/proc/{k}/comm").read().strip(); c=open(f"/proc/{k}/cmdline").read().split("\0")
            except OSError: continue
            if "bonsai" in c: continue            # sigue creciendo aunque no lo mires
            if n in("python3","btop"): r.append(k)
    return r
def visible():
    """¿se ve el escritorio? (lo escribe espacios)"""
    try: return json.load(open(C+"vista.json"))["medusa"]
    except (OSError,ValueError,KeyError): return True
def stop(*a):
    for k in progs():
        try: os.kill(k,signal.SIGCONT)
        except OSError: pass
    for p in G: p.terminate()
    sys.exit(0)
import re,sys; sys.path.insert(0,D); import theme
CFG=os.path.expanduser("~/.config/inir/config.json")
hx=lambda c:"#%02x%02x%02x"%tuple(c)
ACT=os.path.expanduser("~")+"/.local/state/quickshell/user/generated/wallpaper/path.txt"   # iNiR lo escribe al instante en cada cambio
def wall():
    try:
        p=open(ACT).read().strip()
        if os.path.isfile(p): return p
    except OSError: pass
    return saved()
def conf():
    try: return json.load(open(CFG))
    except Exception: return {}
def saved():
    try:
        b=json.load(open(CFG))["background"]; m=b.get("wallpapersByMonitor") or []
        return (m[0].get("path") if m else "") or b["wallpaperPath"]
    except Exception: return None
def retheme(p):
    """Recalcula los colores y los aplica a btop y los widgets."""
    try: theme.save(theme.compute(p))
    except Exception as e: print("tema:",e); return
    theme.DUR=.001; theme._n=0; theme.get(); time.sleep(.01); a=theme.acc   # aquí el color final, sin fundido
    t=theme.tint
    c=dict(main_bg="",main_fg=hx(t(200)),title=hx(t(242)),hi_fg=hx(a()),selected_bg=hx(a(.3)),selected_fg="#ffffff",inactive_fg=hx(t(74)),proc_misc=hx(a()),div_line=hx(t(60)),graph_text=hx(t(140)),meter_bg=hx(t(42)))
    for i,k in enumerate(("cpu","mem","net","proc")): c[k+"_box"]=hx(a(.72,theme.QS[i]))
    for k,q in dict(temp=1,cpu=0,free=2,cached=3,available=1,used=0,download=2,upload=1,process=3).items(): w=theme.QS[q]; c[k+"_start"]=hx(a(.45,w));c[k+"_mid"]=hx(a(1,w));c[k+"_end"]=hx(a(1.75,w))
    open(f"{D}/themes/ascii-mono.theme","w").write("".join(f'theme[{k}]="{v}"\n' for k,v in c.items()))
    for k in progs():
        try:
            n=open(f"/proc/{k}/comm").read().strip()
            if n=="btop": os.kill(k,signal.SIGUSR2)
        except OSError: pass
import threading
TURNO=[0]; CANDADO=threading.Lock()      # si se eligen varios colores seguidos, solo cuenta el último
H=os.path.expanduser("~")
def shell_color(p):
    """Mismo color para la barra, terminales, Brave y Spotify (iNiR + Spicetify)."""
    c=hx(theme.acc()); TURNO[0]+=1; yo=TURNO[0]; vale=lambda: yo==TURNO[0] and wall()==p
    cmd=[H+"/.local/share/inir/accel/current/inir-accel","switchwall-native",H+"/.config/quickshell/inir","--noswitch","--color",c,"--mode","dark","--image",p]
    def run(a):
        try: subprocess.run(a,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=40)
        except Exception as e: print("color:",e)
    def go():
        with CANDADO:
            if vale(): aplica()
    def aplica():
        run(["python3",D+"/vscode.py",c])
        run(["python3",D+"/programas.py",c])
        from urllib.parse import quote
        open(D+"/inicio/tema.js","w").write("tema("+json.dumps(dict(acc=c,fondo="file://"+quote(p)))+")\n")      # página de inicio de Brave
        for _ in range(20):         # no escribir en config.json hasta que iNiR haya guardado el fondo (si no, se atasca)
            if not vale(): return
            if saved()==p and time.time()-os.stat(CFG).st_mtime>2: break
            time.sleep(1)
        for _ in range(3):          # repetir solo si iNiR siguiera con el color anterior
            if not vale(): return
            run(cmd)
            for _ in range(6):
                time.sleep(.5)
                if str(conf().get("appearance",{}).get("palette",{}).get("accentColor","")).lower()==c.lower(): break
            if str(conf().get("appearance",{}).get("palette",{}).get("accentColor","")).lower()==c.lower(): break
        # iNiR a veces cree que nada cambió y no pinta los programas: se fuerza, y después programas.py lo deja en un solo color
        run([H+"/.local/share/inir/accel/current/inir-accel","applycolor-native",H+"/.config/quickshell/inir/defaults/colors","--force"])
        run(["python3",D+"/programas.py",c])
        time.sleep(2)
        if not vale(): return
        run(["python3",D+"/programas.py",c])
        run([H+"/.local/bin/spicetify","-n","refresh"])
    threading.Thread(target=go,daemon=True).start()
G=[]; TS={}; signal.signal(signal.SIGTERM,stop); signal.signal(signal.SIGINT,stop)
last=wall(); last and (retheme(last),shell_color(last))
def abre(n): G.append(start(n)); TS[n]=time.time(); time.sleep(.25)
def todo():
    G.append(subprocess.Popen([H+"/.local/bin/vkwidgets"]))
todo()
try:                                        # opcional: recordar qué charlas estaban abiertas (~/.local/bin/charlas)
    from importlib.machinery import SourceFileLoader; sys.dont_write_bytecode=True; charlas=SourceFileLoader("charlas",H+"/.local/bin/charlas").load_module()
except Exception: charlas=None
def fecha(f):
    try: return os.stat(f).st_mtime_ns
    except OSError: return 0
PINTA=[H+"/.local/state/quickshell/user/generated/colors.json"]+[H+"/.config/"+x for x in("kitty/theme.conf","kdeglobals","gtk-3.0/gtk.css","gtk-4.0/gtk.css","starship.toml","spicetify/Themes/InirTUI/color.ini")]; visto=()
paused=False; mt=0; me=fecha(theme.E); vuelta=0
while True:
    time.sleep(.4); vuelta+=1
    if fecha(theme.E)!=me:                  # acento elegido en el carrusel
        me=fecha(theme.E); w=wall()
        if w: last=w; retheme(w); shell_color(w)
    try: m=os.stat(ACT).st_mtime
    except OSError: m=mt
    if m!=mt:
        mt=m; w=wall()
        if w and w!=last: last=w; retheme(w); shell_color(w); subprocess.Popen([H+"/.local/bin/fondo","anotar"])
    if vuelta%5==0 and last and not CANDADO.locked():      # iNiR repinta por su cuenta (al arrancar, p. ej.): se vuelve a unificar
        n=tuple(map(fecha,PINTA))
        if n!=visto:
            if time.time()-max(n)/1e9>1.5:                # esperar a que termine de escribir
                subprocess.run(["python3",D+"/programas.py",hx(theme.acc())],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=40); visto=tuple(map(fecha,PINTA))
    if vuelta%8: continue                   # lo de abajo, cada 3 segundos
    if G[-1].poll() is not None: G.clear(); todo()
    if vuelta%40==0 and charlas:
        try: charlas.anotar()
        except Exception as e: print("charlas:",e)
