#!/usr/bin/env python3
"""Dibuja el arranque (menú Limine y pantalla de carga) con UNA sola letra de terminal (VGA 8x16), en blanco y negro."""
import gzip,os,random,struct,sys,numpy as np
from PIL import Image
A=os.path.dirname(os.path.abspath(__file__)); W,H=1920,1080; random.seed(11)
# --- letra: PSF de la consola -> tabla CP437 que usa Limine
r=gzip.open('/usr/share/kbd/consolefonts/default8x16.psfu.gz').read()
if r[:2]==b'\x36\x04': n=512 if r[2]&1 else 256; h=r[3]; o=4; v1=True
else: _,_,o,_,n,_,h,_=struct.unpack('<8I',r[:32]); v1=False
G=[r[o+i*h:o+i*h+h] for i in range(n)]; T=r[o+n*h:]; U={}
if v1:
    i=0; seq=False
    for (c,) in struct.iter_unpack('<H',T):
        if c==0xffff: i+=1; seq=False
        elif c==0xfffe: seq=True
        elif not seq: U.setdefault(chr(c),G[i])
else:
    for i,t in enumerate(T.split(b'\xff')[:n]):
        for c in t.split(b'\xfe')[0].decode('utf8','ignore'): U.setdefault(c,G[i])
C437=[' ']+list("☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼")+[chr(i) for i in range(32,127)]+['⌂']+[bytes([i]).decode('cp437') for i in range(128,256)]
falta=[c for c in C437 if c not in U and c not in ' \xa0']; open(A+'/letra-8x16.bin','wb').write(b''.join(U.get(c,U.get(' ',bytes(16))) for c in C437)); print('faltan en la letra:',''.join(falta))
im=np.zeros((H,W),float)+10
def ch(x,y,c,v,e=1):
    g=U.get(c)
    if g is None: return
    m=np.kron(np.unpackbits(np.frombuffer(g,np.uint8)).reshape(16,8),np.ones((e,e))); h,w=m.shape; y0,x0=max(0,y),max(0,x); y1,x1=min(H,y+h),min(W,x+w)
    if y1>y0 and x1>x0: im[y0:y1,x0:x1]=np.where(m[y0-y:y1-y,x0-x:x1-x]>0,v,im[y0:y1,x0:x1])
def tx(x,y,s,v,e=1):
    for i,c in enumerate(s): ch(x+i*8*e,y,c,v,e)
# estrellas en la misma rejilla
for _ in range(210):
    x,y=random.randrange(W//8)*8,random.randrange(H//16)*16; ch(x,y,random.choice("..··+*."),random.randint(35,100))
# horizonte de la luna, centrado abajo
R,cx,cy=1700,960,2690; ramp=" .:;+*xo%#@"; rng=np.random.default_rng(4); cr=[(rng.uniform(-950,950),rng.uniform(15,240),rng.uniform(18,95)) for _ in range(46)]
for y in range(976,H,16):
    for x in range(0,W,8):
        d=R-((x+4-cx)**2+(y+8-cy)**2)**.5
        if d<0: continue
        b=.98-.0030*d-.00036*abs(x-cx+150)
        for a,p,s in cr:
            q=((x-cx-a)**2+((d-p)*2.4)**2)**.5
            if q<s: b*=.52 if q<s*.8 else 1.25
        b=max(.08,min(1,b+random.uniform(-.05,.05))); im[y:y+16,x:x+8]=10; ch(x,y,ramp[max(1,min(10,int(b*11)))],22+105*b)
# nombre en bloques: celdas de 16x32 como el menú (letra x2, mitad de alto por fila)
N=["██╗   ██╗ ██████╗ ██████╗ ██╗  ██╗ █████╗ ██████╗  ██████╗ ██╗   ██╗","██║   ██║██╔═══██╗██╔══██╗██║ ██╔╝██╔══██╗██╔══██╗██╔═══██╗╚██╗ ██╔╝","██║   ██║██║   ██║██║  ██║█████╔╝ ███████║██████╔╝██║   ██║ ╚████╔╝ ","╚██╗ ██╔╝██║   ██║██║  ██║██╔═██╗ ██╔══██║██╔══██╗██║   ██║  ╚██╔╝  "," ╚████╔╝ ╚██████╔╝██████╔╝██║  ██╗██║  ██║██████╔╝╚██████╔╝   ██║   ","  ╚═══╝   ╚═════╝ ╚═════╝ ╚═╝  ╚═╝╚═╝  ╚═╝╚═════╝  ╚═════╝    ╚═╝   "]
e2=1; cw,chh=8,16; x0=(W-len(N[0])*cw)//2; y0=152
for j,l in enumerate(N):
    for i,c in enumerate(l):
        if c!=' ':
            im[y0+j*chh:y0+(j+1)*chh,x0+i*cw:x0+(i+1)*cw]=10; ch(x0+i*cw,y0+j*chh,c,238 if c=='█' else 105,e2)
def sal(f): Image.fromarray(im.clip(0,255).astype(np.uint8)).convert('RGB').save(f,optimize=True)
sal(A+'/carga-ascii.png')
# panel del menú: letra a tamaño natural (margen 340 -> 155x25 celdas de 8x16, centradas)
X0,X1=640,1280; Y0,Y1=308,772; im[Y0+8:Y1-8,X0+4:X1-4]=10
for x in range(X0,X1,8): ch(x,Y0,'─',70); ch(x,Y1-16,'─',70)
for y in range(Y0,Y1-15,16): ch(X0,y,'│',70); ch(X1-8,y,'│',70)
for x,y,c in((X0,Y0,'┌'),(X1-8,Y0,'┐'),(X0,Y1-16,'└'),(X1-8,Y1-16,'┘')): im[y:y+16,x:x+8]=10; ch(x,y,c,70)
def rot(y,s,v):
    x=X0+((X1-X0)//8-len(s))//2*8; im[y:y+16,x:x+8*len(s)]=10; tx(x,y,s,v)
rot(Y0,' arranque ',200); rot(Y1-16,' ↑↓ mover   enter iniciar   → abrir ',110)
sal(A+'/limine-ascii.png')
# --- piezas de la pantalla de carga (Plymouth): mismo fondo y misma letra
P=A+'/plymouth-vodkaboy'; os.makedirs(P,exist_ok=True); os.replace(A+'/carga-ascii.png',P+'/fondo.png')
def pieza(nom,s,v):
    global im; g=im; im=np.zeros((16,8*len(s)),float)+10; hh,ww=im.shape
    for i,c in enumerate(s):
        q=U.get(c)
        if q: m=np.unpackbits(np.frombuffer(q,np.uint8)).reshape(16,8); im[:,i*8:i*8+8]=np.where(m>0,v,10)
    sal(P+'/'+nom+'.png'); im=g
pieza('marco','['+' '*30+']',150); pieza('lleno','█',238); pieza('vacio','░',95)
for nom,s in dict(arranca='iniciando',apaga='apagando',reinicia='reiniciando',actualiza='actualizando, no apagues').items(): pieza(nom,s,238)
