#!/usr/bin/env python3
"""Dibujos ASCII para el bloqueo y la ficha: astronauta.png, plano.png (+ anclas) y luna.js (animación)."""
import os,sys,math,json,subprocess,numpy as np
from PIL import Image,ImageDraw,ImageFont,ImageFilter,ImageOps
D=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,D); import fotoascii as fa
O=D+"/arte/"; FONT=subprocess.run(["fc-match","-f","%{file}","JetBrainsMono Nerd Font Mono:style=Bold"],capture_output=True,text=True).stdout
def pinta(k,A,cw,ch,esc=2):
    """signos k con brillo A (0..1) -> PNG blanco con transparencia"""
    R,C=k.shape; f=ImageFont.truetype(FONT,int(cw*esc/.6)); a,d=f.getmetrics(); im=Image.new("L",(C*cw*esc,R*ch*esc),0); dr=ImageDraw.Draw(im); y0=(ch*esc-a-d)//2+a
    for r in range(R):
        for c in range(C):
            v=A[r,c]
            if v>.03: dr.text((c*cw*esc,r*ch*esc+y0),fa.CH[k[r,c]],fill=int(255*min(1,v)),font=f,anchor="ls")
    w=Image.new("L",im.size,255); return Image.merge("LA",(w,im))
def forma(cv,g):
    """imagen gris 0..1 -> signo que mejor calca cada celda y su brillo"""
    R,C=g.shape[0]//cv.ch,g.shape[1]//cv.cw; P=g[:R*cv.ch,:C*cv.cw].reshape(R,cv.ch,C,cv.cw).transpose(0,2,1,3).reshape(R*C,-1)
    n=np.linalg.norm(cv.G,axis=1); s=P@cv.G.T/n[None]; k=s.argmax(1); return k.reshape(R,C),P.mean(1).reshape(R,C),P.max(1).reshape(R,C)
def astronauta(C=104,R=52,cw=8,ch=16):
    im=Image.open(D+"/foto.png").convert("RGB").crop((700,140,1760,1200)); g=np.asarray(im,np.float32)/255; im=Image.fromarray((np.clip((g.max(2)*.7+g.mean(2)*.3)*1.25,0,1)**.6*255).astype(np.uint8)); cv=fa.Conv(cw,ch); k,fg,bg=cv.cells(cv.prep(im,C,R)); f=ImageFont.truetype(FONT,int(cw/.6)); a,d=f.getmetrics()
    o=Image.new("RGB",(C*cw,R*ch)); q=ImageDraw.Draw(o)
    for r in range(R):
        for c in range(C):
            q.rectangle((c*cw,r*ch,c*cw+cw,r*ch+ch),fill=tuple(map(int,bg[r,c]))); q.text((c*cw,r*ch+(ch-a-d)//2+a),fa.CH[k[r,c]],fill=tuple(map(int,fg[r,c])),font=f,anchor="ls")
    o.save(O+"astronauta.png")
def luna(C=30,R=15,N=60):
    rng=np.random.default_rng(7); cr=[]
    for _ in range(46):
        v=rng.normal(size=3); v/=np.linalg.norm(v); cr.append((v,rng.uniform(.08,.34),rng.uniform(.25,.6)))
    L=np.array([-.62,-.38,.68]); L/=np.linalg.norm(L); ramp=" .,:;+*xoO#%@"; F=[]
    for n in range(N):
        a=2*math.pi*n/N; rows=[]
        for r in range(R):
            l=""
            for c in range(C):
                x=(c+.5)/C*2-1; y=(r+.5)/R*2-1; q=x*x+y*y
                if q>1: l+=" "; continue
                z=math.sqrt(1-q); p=np.array([x*math.cos(a)-z*math.sin(a),y,x*math.sin(a)+z*math.cos(a)]); b=max(0,x*L[0]+y*L[1]+z*L[2])*1.12+.07
                for v,s,h in cr:
                    d=math.acos(max(-1,min(1,float(p@v))))
                    if d<s: b*=1-h*.8 if d<s*.75 else 1.18
                l+=ramp[max(1,min(len(ramp)-1,int(b*len(ramp))))]
            rows.append(l)
        F.append("\n".join(rows))
    open(O+"luna.js","w").write(".pragma library\nvar cuadros = "+json.dumps(F)+";\n")
def plano():
    """PC despiezado en isométrica: cada pieza tapa a las de atrás; luego se calca con signos"""
    W,H=1000,1000; Z=3; im=Image.new("L",(W*Z,H*Z),0); d=ImageDraw.Draw(im); S=20*Z; ox,oy=W*Z*.45,H*Z*.525; A={}
    P=lambda x,y,z:(ox+(x-y)*.866*S,oy+(x+y)*.5*S-z*S)
    def pol(p,w=2.6,f=0): q=[P(*a) for a in p]; d.polygon(q,fill=f); d.line(q+[q[0],q[1]],fill=255,width=int(w*Z),joint="curve")
    def lin(a,b,w=1.8,v=200): d.line([P(*a),P(*b)],fill=v,width=int(w*Z))
    def dash(a,b,n=16):
        for i in range(0,n,2): lin([a[j]+(b[j]-a[j])*i/n for j in range(3)],[a[j]+(b[j]-a[j])*(i+1)/n for j in range(3)],1.5,130)
    def caja(x,y,z,l,a,h,w=2.6):
        pol([(x,y+a,z),(x+l,y+a,z),(x+l,y+a,z+h),(x,y+a,z+h)],w); pol([(x+l,y,z),(x+l,y+a,z),(x+l,y+a,z+h),(x+l,y,z+h)],w); pol([(x,y,z+h),(x+l,y,z+h),(x+l,y+a,z+h),(x,y+a,z+h)],w)
    def circ(c,r,eje="z",w=2.2,f=None,n=40):
        q=[]
        for i in range(n):
            t=2*math.pi*i/n; u,v=r*math.cos(t),r*math.sin(t); q.append(P(c[0]+u,c[1]+v,c[2]) if eje=="z" else P(c[0],c[1]+u,c[2]+v) if eje=="x" else P(c[0]+u,c[1],c[2]+v))
        if f is not None: d.polygon(q,fill=f)
        d.line(q+[q[0],q[1]],fill=255,width=int(w*Z),joint="curve")
    # placa base
    caja(-11,-12,-8,22,24,.7,3); z=-7.3
    for i in range(9): lin((-9+i*.5,6,z),(-9+i*.5,11-i*.4,z),1,120)
    for i in range(7): lin((4,-10+i*.55,z),(10-i*.4,-10+i*.55,z),1,120)
    pol([(-6,-7,z),(1,-7,z),(1,0,z),(-6,0,z)],2.4); pol([(-5,-6,z),(0,-6,z),(0,-1,z),(-5,-1,z)],1.6)
    for y in(-10.3,-9): pol([(-7,y,z),(3,y,z),(3,y+.6,z),(-7,y+.6,z)],1.5)
    for x in(3.6,7.2): caja(x,1,z,.9,9.5,.5,1.8)
    caja(-10.6,-6,z,2,7,1.6,2)
    for i in range(6): lin((-10.6,-5+i,z+1.6),(-8.6,-5+i,z+1.6),1.2)
    for p in((-9.5,3),(-7,3.6),(-9.5,5)): circ((p[0],p[1],z+.5),.6,w=1.8,f=0)
    caja(5,-5,z,4.4,4.4,1,2); 
    for i in range(5): lin((5.6+i*.8,-5,z+1),(5.6+i*.8,-.6,z+1),1)
    for p in((-10,-11),(10,-11),(-10,11),(10,11)): circ((p[0],p[1],z),.45,w=1.5)
    # procesador
    dash((-2.5,-3.5,z),(-2.5,-3.5,.2)); caja(-5,-6,-1.6,5,5,.35,2.2); caja(-4.2,-5.2,-1.25,3.4,3.4,.4,2.2)
    # memorias
    for i,y in enumerate((-10.3,-9)):
        zz=-1.2+i*.0; dash((-7,y,z),(-7,y,zz)); dash((3,y,z),(3,y,zz)); caja(-7,y,zz,10,.35,3.6,2.2)
        for j in range(4): x=-6.3+j*2.4; pol([(x,y+.35,zz+.9),(x+1.7,y+.35,zz+.9),(x+1.7,y+.35,zz+2.8),(x,y+.35,zz+2.8)],1.4)
    A["ram"]=P(3,-9,1.6)
    # disipador: torre de aletas con ventilador
    ZD=6.4; dash((-2.5,-3.5,-.8),(-2.5,-3.5,4)); caja(-4,-5,4,3,3,.7,2)
    for i in range(3): lin((-3.6+i*.9,-2.4,4.7),(-3.6+i*.9,-2.4,ZD),2.4)
    for i in range(9): caja(-6.5,-6.5,ZD+i*1.1,7,4.6,.35,1.6)
    b=-1.9; pol([(-6.5,b,ZD),(.5,b,ZD),(.5,b,ZD+9.1),(-6.5,b,ZD+9.1)],2.4)
    c=(-3,b,ZD+4.55); circ(c,3.2,"y",2.4,0); circ(c,1,"y",2,0)
    for i in range(7):
        t=2*math.pi*i/7; pts=[P(c[0]+r*math.cos(t+r*.22),b,c[2]+r*math.sin(t+r*.22)) for r in(1,1.7,2.4,3.1)]; d.line(pts,fill=230,width=int(1.8*Z))
    A["cpu"]=P(-6.5,b,ZD+8.4)
    # tarjeta gráfica
    gx=14.5; gy=0; gz=-5.5; dash((3.9,1.5,z+.5),(gx,gy+3,gz)); dash((4.3,10,z+.5),(gx+.4,gy+12,gz))
    caja(gx,gy,gz,1.9,13.5,5.6,2.8); X=gx+1.9
    for y in(2.3,6.75,11.2):
        c=(X,gy+y,gz+2.8); circ(c,1.95,"x",2.2,0); circ(c,.6,"x",1.8,0)
        for i in range(8):
            t=2*math.pi*i/8; d.line([P(X,c[1]+r*math.cos(t+r*.3),c[2]+r*math.sin(t+r*.3)) for r in(.6,1.2,1.85)],fill=230,width=int(1.4*Z))
    for i in range(16): lin((gx,gy+.8+i*.8,gz+5.6),(gx+1.9,gy+.8+i*.8,gz+5.6),1)
    A["gpu"]=P(X,gy+12.6,gz+5)
    # disco nvme y antena de red
    dash((8,-8,z),(8,-8,-3)); caja(6.6,-9.6,-3,1.7,6,.25,2); caja(6.9,-9,-2.75,1.1,1.5,.2,1.4); caja(6.9,-6.7,-2.75,1.1,1.5,.2,1.4); A["disco"]=P(8.3,-6.6,-2.8); A["red"]=P(-10.6,1,z+1.6)
    n=250; g=np.asarray(im.resize((n,n),Image.BOX),np.float32)/255; e=8; o=Image.new("L",(n*e,n*e),0); q=ImageDraw.Draw(o)      # rejilla de puntos braille (2x4 por letra)
    for y in range(n):
        for x in range(n):
            if g[y,x]>.17: r=2.9; cx,cy=x*e+e/2+(.7 if x%2 else -.7)*0,y*e+e/2; q.ellipse((cx-r,cy-r,cx+r,cy+r),fill=int(255*min(1,.35+g[y,x]*1.3)))
    Image.merge("LA",(Image.new("L",o.size,255),o)).save(O+"plano.png")
    json.dump({n:[p[0]/Z/W,p[1]/Z/H] for n,p in A.items()},open(O+"anclas.json","w"))
if __name__=="__main__": astronauta(); luna(); plano()
