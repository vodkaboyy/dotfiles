"""Colores de los widgets a partir del fondo de pantalla."""
import os,json,colorsys,time
F=os.path.expanduser("~/.cache/ascii-desk/theme.json")
# acc: color del fondo en pastel; acc2, acc3 y acc4 son el mismo color más claro, más vivo y más oscuro.
DEF=dict(acc=[193,164,240],acc2=[225,208,250],acc3=[153,110,219],acc4=[126,98,168],mono=True)
QS=("acc","acc2","acc3","acc4")
A=os.path.join(os.path.dirname(os.path.abspath(__file__)),"acentos.json")
def _hsv(h,s,v): return [round(255*x) for x in colorsys.hsv_to_rgb(h%1,s,v)]
VAR={"suave":(.62,1.0),"normal":(1.0,1.0),"vivo":(1.6,1.0),"profundo":(1.35,.8)}      # intensidad elegida en el carrusel: saturación y brillo
def variante():
    try: return VAR[json.load(open(E))["variante"]]
    except (OSError,KeyError,ValueError,TypeError): return VAR["normal"]
def paleta(h,h2=None):
    """UN solo color a la vez: el del fondo en cuatro intensidades (normal, claro, vivo y oscuro)."""
    s,v=variante(); c=lambda a,b:_hsv(h,min(.85,a*s),min(1,b*v))
    return dict(acc=c(.36,.95),acc2=c(.17,.98),acc3=c(.50,.86),acc4=c(.42,.66),mono=True)
E=os.path.join(os.path.dirname(os.path.abspath(__file__)),"acento.json")
def elegido():
    """Acento fijado en el carrusel: grados 0-360, "blanco" o None (automático, el del fondo)."""
    try: t=json.load(open(E))["tono"]
    except (OSError,KeyError,ValueError,TypeError): return None
    return t if t=="blanco" or (isinstance(t,(int,float)) and not isinstance(t,bool)) else None
def compute(path):
    e=elegido()
    if e=="blanco": return dict(acc=[232,232,236],acc2=[250,250,252],acc3=[196,196,202],acc4=[134,134,142],mono=True)
    return del_fondo(path) if e is None else paleta(e/360)
def del_fondo(path):
    """Fondo en blanco y negro: acento pastel sacado de la imagen original (acentos.json); grises neutros."""
    try: h,h2=json.load(open(A))[os.path.splitext(os.path.basename(path))[0]]; return paleta(h,h2)
    except (OSError,KeyError,ValueError): return analyze(path)
def analyze(path):
    from PIL import Image
    im=Image.open(path).convert("RGB").resize((240,135),Image.BOX); H=[0.0]*36; S=[0.0]*36; tot=0
    for r,g,b in im.getdata():
        h,s,v=colorsys.rgb_to_hsv(r/255,g/255,b/255)
        if s>.22 and v>.09: w=s*v; k=int(h*36)%36; H[k]+=w; S[k]+=w*s; tot+=w
    if tot/(240*135)<.0035: return dict(DEF)
    sm=[H[i-1]*.6+H[i]+H[(i+1)%36]*.6 for i in range(36)]; i=max(range(36),key=lambda k:sm[k])
    far=[k for k in range(36) if min((k-i)%36,(i-k)%36)>=5]; j=max(far,key=lambda k:sm[k])
    if sm[j]<sm[i]*.15: j=(i+3)%36
    return dict(paleta((i+.5)/36,(j+.5)/36),mono=False)
def save(t):
    os.makedirs(os.path.dirname(F),exist_ok=True); open(F+".tmp","w").write(json.dumps(t)); os.replace(F+".tmp",F)
_c=dict(DEF); _p=None; _t0=0; _m=0; _n=0; DUR=1.6
def get():
    """Tema actual; al cambiar de fondo pasa del color viejo al nuevo en 1,6 s."""
    global _c,_p,_t0,_m,_n
    n=time.time()
    if n-_n>.5:
        _n=n
        try:
            m=os.stat(F).st_mtime
            if m!=_m:
                c=dict(DEF,**json.load(open(F))); _p=_mix(n) if _m else None; _c=c; _t0=n; _m=m
        except (OSError,ValueError): pass
    return _mix(n)
def _mix(n):
    k=(n-_t0)/DUR
    if _p is None or k>=1: return _c
    k=k*k*(3-2*k); return dict(_c,**{q:[round(x+(y-x)*k) for x,y in zip(_p[q],_c[q])] for q in QS})
def acc(k=1.0,which="acc"): return tuple(max(0,min(255,round(x*k if k<=1 else x+(255-x)*(k-1)))) for x in get()[which])
def tint(n):
    """gris n teñido suavemente con el color principal"""
    t=get()
    if t["mono"]: return (n,n,n)
    m=max(t["acc"]) or 1; q=.34 if n<215 else .16
    return tuple(round(n*((1-q)+q*x/m)) for x in t["acc"])
