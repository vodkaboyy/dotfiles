#!/usr/bin/env python3
"""Convierte imágenes en fondos de arte ASCII. Uso: ascii-wall.py ENTRADA SALIDA.png [--mono] [--cell 12] [--invert] [--gamma 0.8]"""
import argparse, numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
import subprocess
RAMP = " .'`,:;-~+=*coxsaeXZO0#%8&@"
def font(size):
    p = subprocess.run(["fc-match","-f","%{file}","JetBrainsMono Nerd Font Mono:style=Bold"],capture_output=True,text=True).stdout
    return ImageFont.truetype(p,size)
def atlas(cell):
    f = font(int(cell*0.95)); w = max(4,round(f.getlength("M"))); g=[]
    for c in RAMP:
        im = Image.new("L",(w,cell),0); ImageDraw.Draw(im).text((0,cell/2),c,fill=255,font=f,anchor="lm"); g.append(np.asarray(im,np.float32)/255)
    g = np.stack(g); o = np.argsort(g.mean((1,2))); return g[o],w
def render(im,G,w,cell,mono,gamma,W=1920,H=1080,bg=(10,10,10),floor=.035):
    cols,rows = -(-W//w),-(-H//cell)
    a = np.asarray(im.resize((cols,rows),Image.LANCZOS),np.float32)/255
    l = a@np.array([.299,.587,.114],np.float32); lo,hi = np.percentile(l,2),np.percentile(l,99.5)
    n = np.clip((l-lo)/max(hi-lo,.05),0,1)**gamma; n[n<floor]=0
    idx = np.clip((n*(len(G)-1)).round().astype(int),0,len(G)-1)
    if mono: col = np.repeat((.22+.73*n)[...,None],3,2)
    else:
        gr=a.mean(2,keepdims=True); a2=np.clip(gr+(a-gr)*1.35,0,1); m=a2.max(2,keepdims=True); hue=a2/np.maximum(m,1e-3); col=hue*(.38+.62*n[...,None])
    mask = G[idx].transpose(0,2,1,3).reshape(rows*cell,cols*w)[:H,:W,None]
    cc = np.repeat(np.repeat(col,cell,0),w,1)[:H,:W]
    b = np.array(bg,np.float32)/255
    if not mono: b = np.maximum(b,np.repeat(np.repeat(hue*n[...,None]*.2,cell,0),w,1)[:H,:W])
    return Image.fromarray(((b*(1-mask)+cc*mask)*255).clip(0,255).astype(np.uint8))
if __name__=="__main__":
    p=argparse.ArgumentParser(); p.add_argument("i");p.add_argument("o");p.add_argument("--mono",action="store_true");p.add_argument("--invert",action="store_true");p.add_argument("--cell",type=int,default=12);p.add_argument("--gamma",type=float,default=.85);x=p.parse_args()
    im=Image.open(x.i).convert("RGB"); W,H=1920,1080; s=max(W/im.width,H/im.height)
    im=im.resize((round(im.width*s),round(im.height*s)),Image.LANCZOS); l,t=(im.width-W)//2,(im.height-H)//2; im=im.crop((l,t,l+W,t+H))
    if x.invert:
        from PIL import ImageOps; im=ImageOps.invert(im)
    im=im.filter(ImageFilter.UnsharpMask(6,120,2)); G,w=atlas(x.cell); render(im,G,w,x.cell,x.mono,x.gamma).save(x.o)
