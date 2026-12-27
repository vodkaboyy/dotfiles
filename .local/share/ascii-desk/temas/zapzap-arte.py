#!/usr/bin/env python3
"""Dibuja el arte ASCII de ZapZap (luna sobre nubes, luna de fondo y estrellas) en temas/zapzap-*.png. Solo hace falta repetirlo para cambiar el dibujo."""
import os,random,subprocess,numpy as np
from PIL import Image,ImageDraw,ImageFont
D=os.path.dirname(os.path.abspath(__file__)); random.seed(8)
FT=subprocess.run(["fc-match","-f","%{file}","JetBrainsMono Nerd Font Mono:style=Bold"],capture_output=True,text=True).stdout
R=" .,:;+*xoO#%@"
def F(s): return ImageFont.truetype(FT,s)
W,H=860,600; cw,ch=8,14; f=F(13)
base=Image.new('LA',(W,H),(255,0)); acc=Image.new('LA',(W,H),(255,0)); b=ImageDraw.Draw(base); a=ImageDraw.Draw(acc)
# luna sobre las nubes: la luna lleva el acento y se funde con las nubes grises
import sys; sys.path.insert(0,os.path.dirname(D))
from fotoascii import Conv,CH
cw2,ch2=6,11; C2,R2=W//cw2,37; f3=F(10)
im=Image.open(os.path.expanduser('~/Imágenes/Wallpapers-originales/luna-nubes.jpg')).convert('RGB').resize((1920,1080)).crop((235,215,1685,900))
cv=Conv(cw2,ch2); px=cv.prep(im,C2,R2); k,fg,bg=cv.cells(px); lum=px[:,:,0].reshape(R2,ch2,C2,cw2).mean((1,3))
for y in range(R2):
    for x in range(C2):
        if lum[y,x]<11: continue
        borde=min(1,x/16,(C2-1-x)/16)*min(1,(R2-y)/4); v=min(255,fg[y,x].mean()*1.12)*borde
        m=max(0,min(1,(20-y)/7)) if abs(x-C2/2)<52 else 0      # arriba luna (acento), abajo nubes (gris)
        X,Y=x*cw2,y*ch2+4; s=CH[k[y,x]]
        if v*(1-m)>6: b.text((X,Y),s,fill=(255,int(v*(1-m))),font=f3)
        if v*m>6: a.text((X,Y),s,fill=(255,int(v*m)),font=f3)
N=['██╗   ██╗ ██████╗ ██████╗ ██╗  ██╗ █████╗ ██████╗  ██████╗ ██╗   ██╗', '██║   ██║██╔═══██╗██╔══██╗██║ ██╔╝██╔══██╗██╔══██╗██╔═══██╗╚██╗ ██╔╝', '██║   ██║██║   ██║██║  ██║█████╔╝ ███████║██████╔╝██║   ██║ ╚████╔╝ ', '╚██╗ ██╔╝██║   ██║██║  ██║██╔═██╗ ██╔══██║██╔══██╗██║   ██║  ╚██╔╝  ', ' ╚████╔╝ ╚██████╔╝██████╔╝██║  ██╗██║  ██║██████╔╝╚██████╔╝   ██║   ', '  ╚═══╝   ╚═════╝ ╚═════╝ ╚═╝  ╚═╝╚═╝  ╚═╝╚═════╝  ╚═════╝    ╚═╝   ']
w,h=8,16; fn=F(13); x0=(W-len(N[0])*w)//2
for r,l in enumerate(N):
    for c,s in enumerate(l):
        X,Y=x0+c*w,438+r*h
        if s=='█': b.rectangle((X,Y,X+w-1,Y+h-1),fill=(255,235))
        elif s!=' ': a.text((X,Y),s,fill=(255,190),font=fn)
t="selecciona un chat para empezar"; f2=F(14); b.text(((W-b.textlength(t,font=f2))/2,565),t,fill=(255,120),font=f2)
base.save(D+'/zapzap-globo.png',optimize=True); acc.save(D+'/zapzap-acento.png',optimize=True)
# luna tenue para el fondo de los chats
G=620; m=Image.new('LA',(G,G),(255,0)); d=ImageDraw.Draw(m); L=np.array([-.6,-.5,.62]); L/=np.linalg.norm(L); rng=np.random.default_rng(3); C=[]
for _ in range(45):
    p=rng.normal(size=3); p[2]=abs(p[2]); C.append((p/np.linalg.norm(p),rng.uniform(.06,.25),rng.uniform(.3,.6)))
for y in range(0,G,ch):
    for x in range(0,G,cw):
        u=(x-G/2)/(G/2-4); v=(y-G/2)/(G/2-4); q=u*u+v*v
        if q>1: continue
        p=np.array([u,v,(1-q)**.5]); k=max(0,float(p@L))
        for c,s,e in C:
            if np.arccos(np.clip(p@c,-1,1))<s: k*=1-e
        d.text((x,y),R[max(1,min(12,int(k*13)))],fill=(255,int(10+42*k)),font=f)
m.save(D+'/zapzap-luna.png',optimize=True)
e=Image.new('LA',(700,700),(255,0)); d=ImageDraw.Draw(e)
for _ in range(75): d.text((random.randrange(690),random.randrange(685)),random.choice(".·+*.·"),fill=(255,random.randint(14,50)),font=f)
e.save(D+'/zapzap-estrellas.png',optimize=True)
