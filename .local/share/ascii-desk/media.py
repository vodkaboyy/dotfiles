#!/usr/bin/env python3
"""Widgets de música: lyrics (letra en bloques con karaoke y fuego) | cover (portada en ASCII).
Idea del visor de letras: tacos-terminal-lyrics / lrcpop (MIT). Letras: lrclib.net"""
import sys,os,re,time,math,json,random,signal,subprocess,threading,io,hashlib,urllib.request,urllib.parse
from PIL import Image,ImageDraw,ImageFont,ImageOps
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import theme,letras,bloques,raton; RT=raton.Raton()
C=os.path.expanduser("~/.cache/ascii-desk"); os.makedirs(C,exist_ok=True)
D=os.path.dirname(os.path.abspath(__file__)); UA={"User-Agent":"ascii-desk/1.0"}
R="\x1b[0m"; fg=lambda r,g,b:f"\x1b[38;2;{r};{g};{b}m"; bg=lambda r,g,b:f"\x1b[48;2;{r};{g};{b}m"
at=lambda x,y,s:f"\x1b[{y+1};{x+1}H{s}"
def put(s): sys.stdout.write("\x1b[?2026h"+s+"\x1b[?2026l"); sys.stdout.flush()   # cuadro completo de una vez: sin parpadeo
def ease(k): k=max(0,min(1,k)); return k*k*(3-2*k)
BG=(12,12,15)
def mix(c,k): return tuple(int(b+(v-b)*k) for v,b in zip(c,BG))
def size():
    try: s=os.get_terminal_size(); return s.columns,s.lines
    except OSError: return 140,26
signal.signal(signal.SIGTERM,lambda *a:os._exit(0)); put("\x1b[?25l\x1b[2J")
def fontfile(n): return subprocess.run(["fc-match","-f","%{file}",n],capture_output=True,text=True).stdout
def pc(*a):
    try: return subprocess.run(["playerctl",*a],capture_output=True,text=True,timeout=2).stdout.strip()
    except Exception: return ""
F="{{status}}\t{{artist}}\t{{title}}\t{{mpris:length}}\t{{position}}\t{{mpris:artUrl}}\t{{album}}"
def now():
    """Spotify primero; si no suena, cualquier otro reproductor activo."""
    best=None
    for p in ["spotify"]+[x for x in pc("-l").split("\n") if x and x!="spotify" and "plasma" not in x]:
        v=pc("-p",p,"metadata","--format",F).split("\t")
        if len(v)<7 or not v[2]: continue
        t=dict(st=v[0],artist=v[1],title=v[2],len=int(v[3] or 0)/1e6,pos=int(v[4] or 0)/1e6,art=v[5],album=v[6],t=time.time())
        if t["st"]=="Playing": return t
        best=best or t
    return best
def get(url):
    with urllib.request.urlopen(urllib.request.Request(url,headers=UA),timeout=8) as r: return r.read()
def lyrics_for(t):
    f=f"{C}/{hashlib.sha1((t['artist']+'|'+t['title']).encode()).hexdigest()}.lrc"
    if os.path.exists(f): return parse(open(f).read())
    title=re.sub(r"\s*[-(\[].*?(remaster|feat|ft\.|live|version|versión|edit).*$","",t["title"],flags=re.I); txt=None
    for q in (dict(artist_name=t["artist"],track_name=t["title"],album_name=t["album"],duration=round(t["len"])),dict(artist_name=t["artist"],track_name=title)):
        try: txt=json.loads(get("https://lrclib.net/api/get?"+urllib.parse.urlencode(q))).get("syncedLyrics")
        except Exception: pass
        if txt: break
    if not txt:
        try: txt=next((x["syncedLyrics"] for x in json.loads(get("https://lrclib.net/api/search?"+urllib.parse.urlencode(dict(track_name=title,artist_name=t["artist"].split(",")[0])))) if x.get("syncedLyrics") and abs(x.get("duration",0)-t["len"])<6),None)
        except Exception: pass
    if not txt:              # último intento: búsqueda libre, misma duración y artista
        try: txt=next((x["syncedLyrics"] for x in json.loads(get("https://lrclib.net/api/search?"+urllib.parse.urlencode(dict(q=t["artist"].split(",")[0]+" "+title)))) if x.get("syncedLyrics") and abs(x.get("duration",0)-t["len"])<4 and t["artist"].split(",")[0].lower()[:6] in x.get("artistName","").lower()),None)
        except Exception: pass
    if txt: open(f,"w").write(txt)
    return parse(txt or "")
def parse(s):
    o=[]
    for l in s.splitlines():
        ts=re.findall(r"\[(\d+):(\d+(?:\.\d+)?)\]",l); x=re.sub(r"\[[^\]]*\]","",l).strip()
        o+=[(int(a)*60+float(b),x) for a,b in ts]
    return sorted(o)
DEST={"drug","drugs","weed","lean","codeine","xan","xans","xanax","perc","percs","molly","coke","crack","dope","smoke","smoking","stoned","blunt","joint","pill","pills","syrup","shrooms","acid","trippin","tripping","kush"}
def volume():
    try: return min(1,float(re.search(r"[\d.]+",subprocess.run(["wpctl","get-volume","@DEFAULT_AUDIO_SINK@"],capture_output=True,text=True,timeout=1).stdout)[0]))
    except Exception: return .6
def lyrics():
    """Aspecto de lrcpop: frase entera en bloques blancos, y fuego con notas cuando no hay voz."""
    st=dict(t=None,L=[],key=None,vol=.6,ok=False)
    def watch():
        n=0
        while True:
            t=now(); st["t"]=t; k=t and (t["artist"],t["title"])
            if k!=st["key"]:
                st["key"]=k; st["L"]=[]; st["ok"]=False
                if k:
                    L=lyrics_for(t)
                    if st["key"]==k: st["L"]=L; st["ok"]=True
            if n%2==0: st["vol"]=volume()
            n+=1; time.sleep(1)
    if len(sys.argv)>2:   # muestra: media.py lyrics "frase 1" "♪" ... (4 s cada una)
        L=[(4*i,x) for i,x in enumerate(sys.argv[2:])]; st.update(key=("",""),L=L,ok=True,t=dict(st="Playing",artist="",title="",len=4*len(L),pos=0,t=time.time()))
    else: threading.Thread(target=watch,daemon=True).start()
    import numpy as np
    WHITE=(255,255,255); B="\x1b[1m"; rng=np.random.default_rng()
    def cells(txt,W,H):
        """-> [(x,y,signo,color)] de la frase"""
        hp=int(H*4*.94)//4*4; oy=(H*4-hp)//8*4; r=bloques.pixels(txt,W*2-8,hp,5)          # grande, pero dejando aire alrededor
        if r:
            M={}
            for (x,y),w in r.items(): x+=4; y+=oy; k=(y//4,x//2); v=M.setdefault(k,[0,w]); v[0]|=1<<(y%4*2+x%2)
            return [(x,y,letras.OCT[v],w.lower().strip("'.,!?") in DEST) for (y,x),(v,w) in sorted(M.items())]
        if bloques.cs(letras.clean(txt)):           # demasiado larga: texto normal
            import textwrap
            ls=textwrap.wrap(txt,W-8); return [((W-len(l))//2+i,(H-len(ls))//2+j,c,False) for j,l in enumerate(ls) for i,c in enumerate(l) if c!=" "]
        P,_=letras.other(txt,W*2,H*4)                # japonés, coreano, cirílico...
        return [(x,y,c,False) for y in range(H) for x in range(W) for c in [letras.OCT[sum(P[4*y+j//2][2*x+j%2]<<j for j in range(8))]] if c!=" "]
    def paint(C,f):
        """dibuja las celdas con la intensidad f(x) de cada columna"""
        o=[B]; last=None; px=py=-9
        for x,y,c,d in C:
            k=f(x)
            col=mix(theme.acc() if d else WHITE,k) if k>.04 else None
            if x!=px+1 or y!=py: o.append(f"\x1b[{y+1};{x+1}H")
            if col is None: o.append(" ")
            else:
                if col!=last: o.append(fg(*col)); last=col
                o.append(c)
            px,py=x,y
        return "".join(o)+R
    def anim(C,secs,f):
        t0=time.time()
        while (k:=(time.time()-t0)/secs)<1: put(paint(C,lambda x:f(x,k))+fire(True)); time.sleep(.016)
        put(paint(C,lambda x:f(x,1)))
    # fuego: ruido suave que sube, sin saltos de una celda a otra
    n=256; q=np.hypot(np.fft.fftfreq(n)[:,None]*1.0,np.fft.fftfreq(n)[None]*.42)*n; q[0,0]=1
    N=np.fft.ifft2(np.fft.fft2(rng.standard_normal((n,n)))*np.exp(-(q/15)**2)*(q>2)).real; N=np.clip(.5+N/N.std()*.21,0,1)
    CH=" .:*xsS#%@"; notes=[]
    def flame(W,H,ph,vol,env,y0,m=(0,0,0)):
        """llamas en las filas de abajo; solo repinta desde la fila y0"""
        fh=FH(H); yy=np.arange(fh)[:,None]; xx=np.arange(W)[None]
        def smp(sc,sp,off):
            v=yy*sc+ph*sp; i=np.floor(v).astype(int); f=v-i; u=(xx+off)%n; return N[i%n,u]*(1-f)+N[(i+1)%n,u]*f
        z=smp(1.5,12,0)*.62+smp(2.8,20,91)*.38; z=np.clip((z-.5)*1.5+.5,0,1); base=(yy+1)/fh
        av=m[2]*np.exp(-((xx-m[0])/9.)**2); h=np.clip(base*(1.0+.3*vol+.75*av)+av*.12*base-(1-z)*(1.05-.5*base),0,1)**.8*env*np.clip(np.minimum(xx,W-1-xx)/(W*.14),0,1)**.6; lv=np.clip((h*len(CH)).astype(int),0,len(CH)-1)
        A=np.array([theme.acc(q) for q in (.25,.5,.8,1,1.25,1.55,1.85)],float); p=h*(len(A)-1); i=np.clip(p.astype(int),0,len(A)-2); col=(A[i]+(A[i+1]-A[i])*(p-i)[...,None]).astype(int)//5*5; col=np.minimum(col,255); br=(np.array(theme.acc(.42))*np.clip(h*1.25,0,1)[...,None]+np.array([13,13,16])*(1-np.clip(h*1.25,0,1))[...,None]).astype(int)//4*4
        G=[[" "]*W for _ in range(H)]; top=H-fh
        for y in range(fh):
            g=G[top+y]; last=None
            for x,(v,c) in enumerate(zip(lv[y].tolist(),col[y].tolist())):      # signo vivo sobre una brasa oscura: tapa el dibujo del fondo
                if v: e=(c,br[y,x].tolist()); s=(fg(*c)+bg(*e[1]) if e!=last else ""); last=e; g[x]=s+CH[v]
                elif last: g[x]="\x1b[49m "; last=None
        for o in notes:                                          # notas que suben flotando
            x=int(o[0]+math.sin(o[1]*.45+o[3])*1.6); y=int(o[1]); k=env*min(1,(H-o[1])/3)*min(1,max(0,(o[1]-y0)/6))
            if 0<=x<W-1 and y0<=y<H and k>.08 and (y<top or not (lv[y-top,x] or lv[y-top,x+1])): G[y][x]=fg(*mix(theme.acc(1.5),k))+B+o[2]+"\x1b[22m"; G[y][x+1]=" "
        return "".join(at(0,y,"".join(g)+R) for y,g in enumerate(G) if y>=y0)
    def FH(H): return max(4,min(20,int(H*.42)))
    shown=None; C=[]; wh=None; tcol=None; F_=dict(ph=0.0,env=0.0,speed=0.0,last=time.time(),play=False)
    def fire(letra):
        """avanza el fuego un paso; con letra se queda debajo de ella, sin letra las notas suben más"""
        W,H=size(); n_=time.time(); dt=min(.1,n_-F_["last"]); F_["last"]=n_; play=F_["play"]
        F_["speed"]+=((1.15 if play else .8)-F_["speed"])*min(1,dt*2.5); F_["env"]+=((1 if play else .92)-F_["env"])*min(1,dt*3); F_["ph"]+=dt*F_["speed"]
        y0=H-FH(H)+1 if letra else max(0,H-30)
        if len(notes)<7 and play and random.random()<dt*1.8: notes.append([random.uniform(3,W-4),H-1.0,random.choice("♪♫♬"),random.random()*6,random.uniform(1.6,2.8)])
        for o in notes: o[1]-=o[4]*dt*F_["speed"]
        notes[:]=[o for o in notes if o[1]>y0]
        m=RT(W,H)                                       # las llamas crecen hacia el cursor y saltan chispas
        if m[2]>.4 and len(notes)<14 and random.random()<dt*5: notes.append([min(W-4,max(3,m[0]+random.uniform(-6,6))),H-FH(H)*.5,random.choice("✦·*♪"),random.random()*6,random.uniform(3,5)])
        return flame(W,H,F_["ph"],st["vol"],F_["env"],y0,m)
    while True:
        W,H=size(); LH=H-FH(H)+1; t=st["t"]; L=st["L"]; now_=time.time()
        if wh!=(W,H): put("\x1b[2J"); wh=(W,H); shown=None
        play=F_["play"]=bool(t) and t["st"]=="Playing"; i=-1; cur=""
        if t:
            pos=t["pos"]+(now_-t["t"] if play else 0)
            for j,(s,_) in enumerate(L):
                if pos>=s-.22: i=j                   # se adelanta lo que tarda en aparecer
            cur=re.sub(r"^\[.*?\]\s*","",L[i][1]).strip() if i>=0 else ""
            if re.fullmatch(r"[♪♫♩🎵🎶\s.]*|instrumental|music",cur.lower()): cur=""
        want=("L",st["key"],i) if cur else ("F",)
        if want!=shown:
            if shown and shown[0]=="L": anim(C,.13,lambda x,k:1-ease(k))        # sale la frase anterior
            put("".join(at(0,y,"\x1b[K") for y in range(LH))+fire(True)); shown=want
            if cur:                                                              # entra con un barrido suave
                C=cells(cur,W,LH); x0=min(c[0] for c in C); w=max(1,max(c[0] for c in C)-x0)
                anim(C,.34,lambda x,k:ease(k*1.9-(x-x0)/w*.9)); tcol=tuple(theme.acc())
            continue
        new=tcol!=tuple(theme.acc()); tcol=tuple(theme.acc())
        s=fire(bool(cur))
        if cur and new and any(c[3] for c in C): s+=paint(C,lambda x:1)
        m="" if cur else "♪  esperando a spotify  ♪" if not t else "♪  sin letra para esta canción  ♪" if st["ok"] and not L else ""
        put(s+(at((W-len(m))//2,max(1,H-22),fg(*mix(theme.acc(1.2),F_["env"]))+B+m+R) if m else "")); time.sleep(.045)
def cover():
    """Portada en ASCII sobre un vinilo redondo que gira con la música; al cambiar de canción se funde en espiral."""
    import numpy as np,fotoascii as F
    cv=F.Conv(4,8); old=None; prev=None; img=None; st=dict(t=now()); giro=0.0; last=time.time(); quieto=False; kc=0.0
    def watch():
        while True: st["t"]=now(); time.sleep(1)
    threading.Thread(target=watch,daemon=True).start()
    def ansi(K,A,Z,V,ox,oy):
        o=[]
        for y in range(K.shape[0]):
            v=np.flatnonzero(V[y])
            if not len(v): continue
            a,b=v[0],v[-1]+1; r=[at(ox+a,oy+y,"")]; q=None
            for c,f,z in zip(K[y,a:b].tolist(),A[y,a:b].tolist(),Z[y,a:b].tolist()):
                e=(*f,*z)
                if e!=q: r.append("\x1b[38;2;%d;%d;%d;48;2;%d;%d;%dm"%e); q=e
                r.append(F.CH[c])
            o.append("".join(r))
        return "".join(o)+R
    while True:
        W,H=size(); n=min(W,H*2)//2*2; r=n//2; ox,oy=(W-n)//2,(H-r)//2; t=st["t"]; u=t["art"] if t and t["art"] else ""; k=(u,W,H); ti=time.time(); dt=min(.2,ti-last); last=ti
        if k!=old:
            im=None
            try:
                if u.startswith("http"):
                    f=f"{C}/{hashlib.sha1(u.encode()).hexdigest()}.img"
                    if not os.path.exists(f): d=get(u); open(f,"wb").write(d)
                    im=Image.open(f).convert("RGB")
                elif u.startswith("file://"): im=Image.open(urllib.parse.unquote(u[7:])).convert("RGB")
            except Exception: im=None
            if im is None: im=Image.open(f"{D}/foto.png").convert("RGB")
            yy,xx=np.mgrid[0:r,0:n]; dx=(xx+.5-n/2)/(n/2); dy=(yy+.5-r/2)/(r/2); q=np.hypot(dx,dy); an=np.arctan2(dy,dx)
            V=q<=1; foto=q<.70; hueco=q<.045; m=round(n*.70/2)*2; K1,A1,Z1=cv.cells(cv.prep(im,m,m//2))
            if prev is None or prev[0].shape!=(r,n): put("\x1b[2J"); prev=(np.zeros((r,n),int),np.zeros((r,n,3))+12,np.zeros((r,n,3))+12)
            K=np.full((r,n),F.CH.index("-")); A=np.zeros((r,n,3)); Z=np.zeros((r,n,3))+13
            a,b=(r-m//2)//2,(n-m)//2; K[a:a+m//2,b:b+m]=np.where(foto[a:a+m//2,b:b+m],K1,K[a:a+m//2,b:b+m]); A[a:a+m//2,b:b+m]=A1; Z[a:a+m//2,b:b+m]=Z1
            surco=~foto&V; sg=np.array([F.CH.index(c) for c in "|/-\\"]); K[surco]=sg[(np.round((an[surco]+np.pi/2)/(np.pi/4)).astype(int))%4]; Z[surco]=13
            co=np.zeros((r,n,3)); co[a:a+m//2,b:b+m]=np.asarray(ImageOps.fit(im,(m,m//2),Image.LANCZOS),float); medio=foto&~hueco      # colores reales de la portada
            fin=(q*n/2/2.6).astype(int)%2; old=k; ini=ti; quieto=False; desde=prev
        play=bool(t) and t["st"]=="Playing"; p=(ti-ini)/1.2
        mx,my,mk=RT(W,H,0); cerca=mk if math.hypot((mx-ox)/n*2-1,(my-oy)/r*2-1)<1 else 0
        if play or cerca>.05: giro+=dt*(1.5*play+5*cerca)               # el disco se acelera si lo tocas
        kv=kc; kc+=((1 if cerca>.3 else 0)-kc)*min(1,dt*7); kc=0.0 if kc<.02 and cerca<=.3 else 1.0 if kc>.98 else kc
        if kc!=kv: quieto=False                                          # la portada recupera su color bajo el cursor
        if not play and p>=1 and quieto and not cerca: RT.espera(.3); continue
        # brillo del vinilo: dos reflejos que giran
        luz=np.clip(np.cos((an-giro)*2),0,1)**7; borde=q>.965; s=34+22*fin+120*luz; s=np.where(borde,s*.6+40,s)
        ac=np.array(theme.acc(),float); A2=A.copy(); A2[surco]=(s[surco][:,None]*(.72+.28*(luz[surco][:,None]))*(ac/max(ac.max(),1)*.55+.45)); A2[hueco]=12; Z2=Z.copy(); Z2[hueco]=12
        if kc:
            A2[medio]=A2[medio]*(1-kc)+np.clip(co[medio]*1.12+18,0,255)*kc; Z2[medio]=Z2[medio]*(1-kc)+co[medio]*.6*kc
        if p<1:
            e=np.clip(p*1.9-(((an+np.pi)/(2*np.pi)+q)/2)*.9,0,1)[...,None]; e=e*e*(3-2*e)
            put(ansi(np.where(e[...,0]<.5,desde[0],K),(desde[1]+(A2-desde[1])*e).astype(int),(desde[2]+(Z2-desde[2])*e).astype(int),V,ox,oy)); time.sleep(.02)
        else:
            if prev is desde or not quieto: put(ansi(K,A2.astype(int),Z2.astype(int),V,ox,oy)); quieto=True
            else:                                       # solo se repinta el borde
                o=[]
                for y in range(r):
                    v=surco[y]; Ai=A2[y].astype(int).tolist(); Ki=K[y].tolist(); x=0; idx=np.flatnonzero(v).tolist(); lx=-9; lc=None
                    for x in idx:
                        if x!=lx+1: o.append(at(ox+x,oy+y,"\x1b[48;2;13;13;13m"))
                        c=tuple(z//6*6 for z in Ai[x])
                        if c!=lc: o.append("\x1b[38;2;%d;%d;%dm"%c); lc=c
                        o.append(F.CH[Ki[x]]); lx=x
                put("".join(o)+R)
            prev=(K,A2,Z2); time.sleep(.045 if cerca or 0<kc<1 else .1)
{"lyrics":lyrics,"cover":cover}[sys.argv[1]]()
