#!/usr/bin/env python3
"""Widgets ASCII propios: clock | pipes | bonsai | info"""
import sys,os,random,time,signal,subprocess,datetime,re
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import theme
import raton; RT=raton.Raton()
out=sys.stdout
def size():
    try: s=os.get_terminal_size(); return s.columns,s.lines
    except OSError: return 80,24
def rgb(c): return "\x1b[38;2;%d;%d;%dm"%tuple(c)
def g(n): return rgb(theme.tint(n))
R="\x1b[0m"
class _A:
    def __add__(s,o): return rgb(theme.acc())+o
    def __radd__(s,o): return o+rgb(theme.acc())
    def __str__(s): return rgb(theme.acc())
RED=_A()
def A2(): return rgb(theme.acc(which="acc2"))
def AN(i,k=1.0): return rgb(theme.acc(k,theme.QS[i%4]))
def at(x,y,s): return f"\x1b[{y+1};{x+1}H{s}"
def put(s): out.write("\x1b[?2026h"+s+"\x1b[?2026l"); out.flush()
def curtain():
    """limpia de arriba abajo en vez de borrar de golpe"""
    for y in range(size()[1]): put(f"\x1b[0m\x1b[{y+1};1H\x1b[2K"); time.sleep(.014)
signal.signal(signal.SIGTERM,lambda *a:sys.exit(0))
if len(sys.argv)>1 and sys.argv[1] in("pipes","bonsai","matrix","lava"): put("\x1b[?25l")
else: put("\x1b[?25l\x1b[2J")
DIG={"0":["█████","█   █","█   █","█   █","█████"],"1":["  ██ ","   █ ","   █ ","   █ ","  ███"],"2":["█████","    █","█████","█    ","█████"],"3":["█████","    █"," ████","    █","█████"],"4":["█   █","█   █","█████","    █","    █"],"5":["█████","█    ","█████","    █","█████"],"6":["█████","█    ","█████","█   █","█████"],"7":["█████","    █","   █ ","  █  ","  █  "],"8":["█████","█   █","█████","█   █","█████"],"9":["█████","█   █","█████","    █","█████"],":":["   "," ▪ ","   "," ▪ ","   "]}
DIAS="lunes martes miércoles jueves viernes sábado domingo".split()
MES="enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre".split()
def empuja(L,ox,oy,W,H,m,color,rad=6.5,fz=3.2):
    """dibuja las líneas L apartando los bloques que quedan junto al cursor; color(x,y,signo,calor)"""
    import math
    mx,my,k=m; G={}
    for y,l in enumerate(L):
        for x,c in enumerate(l):
            if c==" ": continue
            X,Y=ox+x,oy+y; dx,dy=X-mx,(Y-my)*2; d=math.hypot(dx,dy)+.01; q=k*math.exp(-(d/rad)**2)
            a,b=round(X+dx/d*q*fz),round(Y+dy/d*q*fz/2)
            if 0<=a<W and 0<=b<H: G[b,a]=(color(x,y,c,q),c)
    o=""
    for y in range(oy,min(H,oy+len(L)+2)):
        r="";last=None
        for x in range(W):
            e=G.get((y,x))
            if not e: r+=" "; continue
            if e[0]!=last: r+=e[0]; last=e[0]
            r+=e[1]
        o+=at(0,y,r+R)
    return o
def mezcla(a,b,k): return tuple(int(x+(y-x)*k) for x,y in zip(a,b))
def clock():
    old=None
    while True:
        n=datetime.datetime.now(); W,H=size(); m=RT(W,H)
        if (W,H)!=old: put("\x1b[2J"); old=(W,H)
        t=n.strftime("%H:%M"); L=["  ".join(DIG[c][r] for c in t) for r in range(5)]; ac=theme.acc(1.15)
        b=empuja(L,0,0,W,H,m,lambda x,y,c,q:rgb(mezcla(theme.tint(250-y*24),ac,min(1,q*1.5))))
        f=f"{DIAS[n.weekday()]} {n.day} de {MES[n.month-1]} · {n.year}"
        k=round(n.second/59*33)
        b+=at(0,6,g(205)+f.upper().ljust(min(W,40))+R)+at(0,7,RED+"━"*k+g(70)+"─"*(33-k)+R)
        put(b)
        if m[2]: time.sleep(.035)
        else: RT.espera(1-time.time()%1)
def pipes():
    S="│─╮╯╰╭"; # direcciones 0 arriba 1 derecha 2 abajo 3 izquierda
    T={(0,0):"┃",(2,2):"┃",(1,1):"━",(3,3):"━",(0,1):"┏",(3,2):"┏",(0,3):"┓",(1,2):"┓",(1,0):"┛",(2,3):"┛",(3,0):"┗",(2,1):"┗"}
    while True:
        W,H=size(); curtain(); P=[]
        for i in range(4): P.append([random.randrange(W),random.randrange(H),random.randrange(4),random.choice([AN(i),AN(i),g(200)]) if i else str(RED)])
        for _ in range(W*H//4):
            if size()!=(W,H): break
            b=""
            for p in P:
                d=p[2]; nd=d if random.random()<.82 else (d+random.choice((1,3)))%4
                b+=at(p[0],p[1],p[3]+T[(d,nd)]); p[2]=nd
                p[0]=(p[0]+(0,1,0,-1)[nd])%W; p[1]=(p[1]+(-1,0,1,0)[nd])%H
            put(b); time.sleep(.045)
        time.sleep(4)
def bonsai():
    """Nace un brote y se va armando en unos 45 segundos; luego se mece, suelta hojas y vuelve a empezar."""
    import math
    CRECE,VIVE,CAE=45,240,10; FPS=12
    while True:
        W,H=size(); base=H-4; cx=W//2; C=[]      # (cuándo nace 0-1, x, y, signo, tipo, brillo)
        def hojas(x,y,t,n):
            for _ in range(n):
                a=round(random.gauss(x,2.6)); c=round(random.gauss(y,.9))
                if 0<=a<W and 0<=c<base-2: C.append((t+random.uniform(.02,.16),a,c,random.choice("&&%@*"),"h",random.random()))
        def rama(x,y,dx,vida,t,dt,k):
            while vida>0:
                vida-=1; t+=dt
                if k==0: mx=random.choice((-1,0,0,1)) if y<base-3 else 0; my=-1 if random.random()<.62 else 0
                else: mx=dx*random.choice((1,1,2)); my=random.choice((-1,-1,0,0,0))if vida>2 else random.choice((0,0,1))
                x+=mx; y=min(y+my,base-2)
                if k==0: x=max(cx-6,min(cx+6,x))
                if not(2<=x<W-2 and 2<=y): break
                s=("|" if mx==0 else "/" if mx>0 else "\\") if k==0 or my else "~"
                C.append((t,x,y,s,"t" if k==0 else "r",.5+.5*random.random()))
                if k==0:
                    C.append((t+.05,x-1,y,random.choice("|/"),"t",.4))
                    if y>base*.55: C.append((t+.15,x+1,y,random.choice("|\\"),"t",.6))
                    if vida%3==1 and y<base-4: rama(x,y,random.choice((-1,1)),random.randint(5,12),t,.011,1)
                elif vida%4==0: hojas(x,y,t,5)
            hojas(x,y,t,17 if k else 22)
        L=int(H*1.1); rama(cx,base-1,0,L,0,.80/L,0)
        m=max(c[0] for c in C); C=sorted((c[0]/m,*c[1:]) for c in C)
        def signo(c,n):
            if c[4]=="h":
                q=c[5]; b=random.random()<.02                       # un temblor suelto, como brisa
                col=A2() if q>.72 or b else str(RED) if q>.3 else AN(3)
                return at(c[1],c[2],col+(random.choice("&%@*") if b else c[3])+R)
            return at(c[1],c[2],g((165 if c[4]=="t" else 125)+int(40*c[5]))+c[3]+R)
        put("\x1b[2J"); n=0; visto=0; tema=None; P=[]; luz=set()
        pot=["(───────./~~~\\.───────)"," \\                   / ","  \\_________________/  "]
        fin=False
        while not fin:
            if size()!=(W,H): break
            s=n/FPS; b=""; te=tuple(theme.acc())
            hasta=min(1,(s/CRECE)**.85); nuevo=visto
            while nuevo<len(C) and C[nuevo][0]<=hasta: nuevo+=1
            if te!=tema:
                tema=te; b+="".join(at(cx-11,base+i,g(150)+l+R) for i,l in enumerate(pot))+at(cx-1,base-1,g(150)+"."+str(RED)+"╷"+g(150)+"."+R)
                b+="".join(signo(c,n) for c in C[:visto])
            b+="".join(signo(c,n) for c in C[visto:nuevo]); visto=nuevo
            if visto:
                for c in random.sample(C[:visto],min(visto,3)):
                    if c[4]=="h": b+=signo(c,n)
            vivas=[c for c in C[:visto] if c[4]=="h"]; mx,my,mk=RT(W,H)
            toca={c for c in vivas if math.hypot(c[1]-mx,(c[2]-my)*2)<8} if mk>.2 else set()      # las hojas bajo el cursor se agitan y brillan
            for c in luz-toca: b+=signo(c,n)
            for c in toca:
                if c not in luz or random.random()<.3: b+=at(c[1],c[2],"\x1b[1m"+AN(0,1.45)+random.choice("&%@*")+R)
            luz=toca
            if toca and len(P)<14 and random.random()<.3: c=random.choice(list(toca)); P.append([c[1]+.0,c[2]+1.0,random.random()*6,None])
            if len(vivas)>60 and random.random()<.035: c=random.choice(vivas); P.append([c[1]+.0,c[2]+1.0,random.random()*6,None])
            for p in P:                                              # pétalos que caen meciéndose
                if p[3]: b+=at(p[3][0],p[3][1]," ")+"".join(signo(c,n) for c in C[:visto] if (c[1],c[2])==p[3])
                p[1]+=.16; p[2]+=.22; x=int(p[0]+math.sin(p[2])*2); y=int(p[1])
                if y<base and 0<=x<W: b+=at(x,y,A2()+"*"+R); p[3]=(x,y)
                else: p[1]=99
            P=[p for p in P if p[1]<90]
            if s>CRECE+VIVE:
                for x in range(W*H//(CAE*FPS)+1): b+=at(random.randrange(W),random.randrange(base)," ")
                fin=s>CRECE+VIVE+CAE
            put(b); n+=1; time.sleep(1/FPS)
CAT=r"""
      /\_____/\
     /  o   o  \
    ( ==  ^  == )
     )         (
    (           )
   ( (  )   (  ) )
  (__(__)___(__)__)
""".strip("\n").split("\n")
def gato(n,mx,my,k,L):
    """el gato sigue el cursor con los ojos y ronronea si lo acaricias; la línea señalada se enciende"""
    b=""; mimo=k>.3 and 2<=mx<=20 and 1<=my<=10
    for i,c in enumerate(CAT):
        if i==1:
            v=0 if k<.3 else max(-1,min(1,round((mx-11)/7))); o="^" if mimo else "-" if k<.3 and n%7==6 else "°" if k>.3 and my<1.5 else "o"
            c="     /"+" "*(2+v)+o+"   "+o+" "*(2-v)+"\\"
        if i==2 and mimo: c=c.replace("^","w")
        q=k*2.718**(-((my-2-i)/2.5)**2)*(1 if mx<21 else 0)
        b+=at(0,2+i,rgb(mezcla(theme.tint(230-i*12),theme.acc(1.1),q))+c+R)
    s=["♥" if mimo and (n//4+i)%3==0 else " " for i in range(3)]
    b+=at(3,1,RED+s[0]+"   "+s[1]+"      "+s[2]+R)
    for i,l in enumerate(L):
        a=k>.3 and mx>=21 and i>1 and round(my-1.4)==i
        b+=at(20,1+i,(RED+"▸ " if a else "  ")+("\x1b[1m" if a else "")+l+"\x1b[K"+R)
    put(b)
def rd(p):
    try: return open(p).read()
    except OSError: return ""
def info():
    osn=(re.search(r'PRETTY_NAME="?([^"\n]+)',rd("/etc/os-release")) or [0,"Linux"])[1]; ker=os.uname().release
    cpu=(re.search(r"model name\s*:\s*(.+)",rd("/proc/cpuinfo")) or [0,"?"])[1].replace("AMD ","").split(" with")[0].replace(" 6-Core Processor","")
    pk=len(os.listdir("/var/lib/pacman/local"))-1; last=None; n=0; T=0; L=[]
    while True:
        W,H=size(); mx,my,mk=RT(W,H)
        if last!=(W,H): put("\x1b[2J"); last=(W,H); T=0
        if time.time()-T<2:
            gato(n,mx,my,mk,L); n+=1; time.sleep(.07) if mk else RT.espera(2.05-time.time()+T); continue
        T=time.time(); m={a:int(b) for a,b in re.findall(r"(\w+):\s+(\d+)",rd("/proc/meminfo"))}; u=(m["MemTotal"]-m["MemAvailable"])/m["MemTotal"]
        s=os.statvfs("/home"); d=1-s.f_bavail/s.f_blocks; up=int(float(rd("/proc/uptime").split()[0])); 
        bar=lambda v,i:AN(i)+"■"*round(v*14)+g(65)+"■"*(14-round(v*14))+g(160)+f" {v*100:3.0f}%"
        L=[RED+os.environ.get("USER","")+g(110)+" @ "+g(225)+os.uname().nodename,g(70)+"─"*28]
        for q,(k,v) in enumerate((("sistema",osn),("kernel",ker),("cpu",cpu),("paquetes",str(pk)),("activo",f"{up//3600}h {up%3600//60:02d}m"))): L.append(AN(q)+k.ljust(10)+g(215)+v[:W-34])
        L+=[AN(1)+"ram".ljust(10)+bar(u,1),AN(2)+"disco".ljust(10)+bar(d,2)]
        gato(n,mx,my,mk,L); n+=1; time.sleep(.05)
def pulso():
    """Procesador, gráfica, memoria y disco como arcos de puntos; al lado, lo que más gasta, siguiendo la curva."""
    import glob,math
    hw={rd(h+"/name").strip():h for h in glob.glob("/sys/class/hwmon/hwmon*")}; gpu=next(iter(glob.glob("/sys/class/drm/card*/device/gpu_busy_percent")),"")
    def cpu(): v=list(map(int,rd("/proc/stat").split("\n")[0].split()[1:9])); return sum(v),v[3]+v[4]
    def red():
        r=t=0
        for l in rd("/proc/net/dev").split("\n")[2:]:
            if ":" in l:
                n,x=l.split(":"); x=x.split()
                if os.path.exists(f"/sys/class/net/{n.strip()}/device"): r+=int(x[0]); t+=int(x[8])
        return r,t
    def procs():
        o={}
        for p in os.listdir("/proc"):
            if p.isdigit():
                s=rd(f"/proc/{p}/stat")
                if s: a=s.rindex(")"); f=s[a+2:].split(); o[p]=(s[s.index("(")+1:a],int(f[11])+int(f[12]))
        return o
    val=lambda v:f"{v/1048576:.1f} MB/s" if v>1048576 else f"{v/1024:.0f} KB/s"
    c0=cpu(); r0=red(); p0=procs(); V=[0,0,0,0]; M=[0,0,0,0]; top=[]; bj=sb=0; T=time.time()-9; old=None; n=0
    BR=((1,8),(2,16),(4,32),(64,128))
    while True:
        W,H=size(); now=time.time()
        if old!=(W,H): put("\x1b[2J"); old=(W,H)
        if now-T>2:
            d=max(.1,now-T); T=now; c=cpu(); q=max(1,c[0]-c0[0]); M[0]=1-(c[1]-c0[1])/q; c0=c
            M[1]=int(rd(gpu) or 0)/100 if gpu else 0
            m={a:int(b) for a,b in re.findall(r"(\w+):\s+(\d+)",rd("/proc/meminfo"))}; M[2]=(m["MemTotal"]-m["MemAvailable"])/m["MemTotal"]
            s=os.statvfs("/home"); M[3]=1-s.f_bavail/s.f_blocks
            r=red(); bj,sb=(r[0]-r0[0])/d,(r[1]-r0[1])/d; r0=r
            p=procs(); G={}
            for i,(a,b) in p.items():
                x=b-p0.get(i,(a,b))[1]
                if x>0: G[a]=G.get(a,0)+x
            p0=p; top=sorted(G.items(),key=lambda z:-z[1])[:7]; top=[(a,b/q*100) for a,b in top]
        V=[v+(m-v)*.16 for v,m in zip(V,M)]; n+=1
        RY=min(H*2-4,50); cy=RY+1; cx=RY+4; B={}; mx_,my_,mk=RT(W,H)
        dc=math.hypot(mx_*2-cx,my_*4-cy); sel=min(range(4),key=lambda i:abs(dc-(RY-i*10-2))) if mk>.25 and dc<RY+7 else -1     # anillo señalado
        for i,v in enumerate(V):
            r=RY-i*10
            for a in range(0,271*2):
                t=a/2; A=math.radians(135+t); on=t<=v*270
                for g_ in ((range(-1,7) if i==sel else (0,1,2,3,4)) if on else (0,1,2,3) if i==sel else (1,2)):
                    if not on and a%3: continue
                    x=round(cx+math.cos(A)*(r-g_)); y=round(cy+math.sin(A)*(r-g_))
                    if 0<=x<W*2 and 0<=y<H*4:
                        e=B.setdefault((y//4,x//2),[0,i,False]); e[0]|=BR[y%4][x%2]; e[2]|=on
        F=[[" "]*W for _ in range(H)]
        for (y,x),(bits,i,on) in B.items(): F[y][x]=((AN(i,1.45) if i==sel else AN(i,1.15 if sel<0 else .7)) if on else g(170 if i==sel else 112))+chr(0x2800+bits)
        def tx(x,y,s,col):
            for q,c in enumerate(s):
                if 0<=x+q<W and 0<=y<H: F[y][x+q]=col+c
        tc=int(rd(hw.get("k10temp","")+"/temp1_input") or 0)//1000; tg=int(rd(hw.get("amdgpu","")+"/temp1_input") or 0)//1000
        mx=cx//2; my=cy//4
        NM=("cpu","gráfica","memoria","disco"); tx(mx-3,my-1,f"{V[sel]*100:.0f}%" if sel>=0 else f"{tc}°C",g(245)); tx(mx-3,my,NM[sel] if sel>=0 else "cpu",AN(0) if sel>=0 else g(130)); 
        for i,(k_,v) in enumerate((("cpu",V[0]),("gpu",V[1]),("ram",V[2]),("disco",V[3]))): tx(mx+2+i*0,my+3+i,f"{k_:<6}{v*100:3.0f}%",AN(i,1.1))
        L=[("lo que más gasta",None)]+[(a[:15],b) for a,b in top]
        for i,(a,b) in enumerate(L):                       # la lista sigue la curva del arco
            y=2+i*2 if H>20 else 1+i
            dy=(y*4-cy)/RY; x=int((cx+math.sqrt(max(0,1-dy*dy))*RY)/2)+4
            if mk>.25 and sel<0 and b is not None and abs(my_-y-.5)<1 and mx_>=x-4: tx(x-2,y,"▸",str(RED)); tx(x,y,"●",str(RED)); tx(x+2,y,f"{a:<15}","\x1b[1m"+AN(0,1.3)); tx(x+18,y,f"{b:4.1f}%\x1b[22m",AN(0,1.3)); continue
            if b is None: tx(x,y,a,g(190))
            else: tx(x,y,"●" if b>8 else "•",AN(0) if b>8 else AN(3)); tx(x+2,y,f"{a:<15}",g(240 if i<3 else 195)); tx(x+18,y,f"{b:4.1f}%",AN(1) if i<3 else g(130))
        y=min(H-1,my+9); tx(cx//2+RY//2-6,y,f"↓ {val(bj)}   ↑ {val(sb)}   gráfica {tg}°C",AN(1))
        put("".join(at(0,y,"".join(l)+R) for y,l in enumerate(F))); 
        if mk: time.sleep(.05)
        else: RT.espera(.12 if any(abs(v-m)>.004 for v,m in zip(V,M)) else .5)
def alternate(a,b,secs=80):
    """Alterna dos escenas en el mismo recuadro."""
    me=os.path.abspath(__file__); k=0
    while True:
        p=subprocess.Popen([sys.executable,me,(a,b)[k%2]]); k+=1
        def bye(*x):
            p.kill(); os._exit(0)
        signal.signal(signal.SIGTERM,bye); signal.signal(signal.SIGHUP,bye)
        time.sleep(secs); p.kill(); p.wait(); put("\x1b[?2026l"); curtain()
NAME=[
"██╗   ██╗ ██████╗ ██████╗ ██╗  ██╗ █████╗ ██████╗  ██████╗ ██╗   ██╗",
"██║   ██║██╔═══██╗██╔══██╗██║ ██╔╝██╔══██╗██╔══██╗██╔═══██╗╚██╗ ██╔╝",
"██║   ██║██║   ██║██║  ██║█████╔╝ ███████║██████╔╝██║   ██║ ╚████╔╝ ",
"╚██╗ ██╔╝██║   ██║██║  ██║██╔═██╗ ██╔══██║██╔══██╗██║   ██║  ╚██╔╝  ",
" ╚████╔╝ ╚██████╔╝██████╔╝██║  ██╗██║  ██║██████╔╝╚██████╔╝   ██║   ",
"  ╚═══╝   ╚═════╝ ╚═════╝ ╚═╝  ╚═╝╚═╝  ╚═╝╚═════╝  ╚═════╝    ╚═╝   "]
def name():
    k=-20; old=None; pausa=0
    while True:
        W,H=size(); m=RT(W,H)
        if old!=(W,H): put("\x1b[2J"); old=(W,H)
        ox=max(0,(W-len(NAME[0]))//2); oy=max(0,(H-6)//2); ac=theme.acc(1.2)
        def color(x,y,c,q):
            d=2.718**(-((x+y-k)/7)**2)            # brillo que pasa suave por encima
            if c=="█": return rgb(mezcla(theme.tint(min(255,int(232-y*22+75*d))),ac,min(1,q*1.6)))
            return rgb(theme.acc(min(1.7,.6+.95*d+q)))
        put(empuja(NAME,ox,oy,W,H,m,color,8,3.4))
        if time.time()<pausa:
            if m[2]: time.sleep(.035)
            else: RT.espera(pausa-time.time())
            continue
        k+=1.1
        if k>98: k=-22; pausa=time.time()+5
        time.sleep(.03)
def matrix():
    KA="ｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉ0123456789<>*+=#$%&"; old=None; last=time.time()
    while True:
        W,H=size(); n=time.time(); dt=min(.1,n-last); last=n
        new=lambda first:[random.uniform(-H*1.6,0) if first else random.uniform(-H*.6,-1),random.uniform(H*.45,H*1.1),random.uniform(5,11),random.random()<.18]
        if old!=(W,H): put("\x1b[2J"); old=(W,H); col=[new(1) for _ in range(0,W-1,2)]; T=[[random.choice(KA) for _ in col] for _ in range(H)]
        for _ in range(2): T[random.randrange(H)][random.randrange(len(col))]=random.choice(KA)
        b=""
        for y in range(H):
            r=""
            for i,(p,l,s,v) in enumerate(col):
                d=p-y
                if d<0 or d>l: r+="  "; continue
                q=(1-d/l)**1.4                         # estela que se apaga poco a poco
                c=theme.acc(1.75) if d<1 else tuple(int(12+(z-12)*q*.85) for z in (theme.acc() if v else theme.tint(205)))
                r+=rgb(c)+T[y][i]+" "
            b+=at(0,y,r)
        for i,c in enumerate(col):
            c[0]+=c[2]*dt
            if c[0]-c[1]>H: col[i]=new(0)
        put(b+R); time.sleep(.05)
def lava():
    import numpy as np
    rng=np.random.default_rng(); B=np.column_stack([rng.uniform(.15,.85,(7,2)),rng.uniform(.06,.12,7),rng.uniform(-.045,.045,7),rng.uniform(-.09,.09,7)]); put("\x1b[2J"); last=time.time()
    while True:
        W,H=size(); asp=W/(H*2); n=time.time(); dt=min(.1,n-last); last=n; mx,my,mk=RT(W,H)
        if mk:                                 # la lava se deja atraer por el cursor
            ex,ey=min(.95,max(.05,mx/W))-B[:,0],min(.95,max(.05,my/H))-B[:,1]; B[:,3]+=ex*mk*dt*1.3; B[:,4]+=ey*mk*dt*1.3
        v=np.hypot(B[:,3],B[:,4]); tope=.1+.4*mk; f=np.where(v>tope,1-np.minimum(1,dt*3)*(1-tope/np.maximum(v,1e-6)),1); B[:,3]*=f; B[:,4]*=f
        B[:,0]+=B[:,3]*dt; B[:,1]+=B[:,4]*dt
        for j,(lo,hi) in enumerate(((.1,.9),(.07,.93))):
            B[:,3+j]=np.where(B[:,j]<lo,abs(B[:,3+j]),np.where(B[:,j]>hi,-abs(B[:,3+j]),B[:,3+j]))
        y,x=np.mgrid[0:2*H,0:W]; V=np.clip(np.minimum(x,W-1-x)/(W*.16),0,1)**.6*np.clip(np.minimum(y,2*H-1-y)/(H*.2),0,1)**.6*sum(o[2]**2/(((x/W-o[0])*asp)**2+(y/(2*H)-o[1])**2+1e-4) for o in B)
        P=np.array([(12,12,15),theme.acc(.32),theme.acc(.5),theme.acc(.7),theme.acc(.9),theme.acc(1.1)],float); X=[.82,1.0,1.35,1.9,2.8,4.5]   # degradado continuo, bordes suaves
        I=np.stack([np.interp(V,X,P[:,c]) for c in range(3)],-1).astype(int).tolist(); on=(V>.84).tolist(); b=""
        for q in range(H):
            r="";last_=None
            for a,c,u,v in zip(I[2*q],I[2*q+1],on[2*q],on[2*q+1]):
                if not u and not v:
                    if last_: r+=R; last_=None
                    r+=" "; continue
                k=(tuple(a),tuple(c))
                if k!=last_: r+="\x1b[38;2;%d;%d;%d;48;2;%d;%d;%dm"%(k[0]+k[1]); last_=k
                r+="▀"
            b+=at(0,q,r+R)
        put(b); time.sleep(.045)
{"clock":clock,"pipes":pipes,"bonsai":bonsai,"info":info,"pulso":pulso,"name":name,"matrix":matrix,"lava":lava,"mix1":lambda:alternate("pipes","bonsai"),"mix2":lambda:alternate("matrix","lava")}[sys.argv[1]]()
