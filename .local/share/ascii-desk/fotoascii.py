"""Foto -> ASCII por forma: en cada celda elige el signo que mejor imita ese trozo de imagen."""
import subprocess,numpy as np
from PIL import Image,ImageDraw,ImageFont,ImageOps,ImageFilter,ImageEnhance
CH=[chr(c) for c in range(33,127)]
RAMP=":;+*xcsaoXZ0#%8&@"
class Conv:
    def __init__(s,cw,ch,font=None):
        s.cw,s.ch=cw,ch
        f=font or subprocess.run(["fc-match","-f","%{file}","JetBrainsMono Nerd Font Mono:style=Bold"],capture_output=True,text=True).stdout
        k=8; F=ImageFont.truetype(f,int(cw*k/.6)); a,d=F.getmetrics(); G=[]
        for c in CH:
            im=Image.new("L",(cw*k,ch*k),0); ImageDraw.Draw(im).text((0,(ch*k-a-d)//2+a),c,fill=255,font=F,anchor="ls")
            G.append(np.asarray(im.resize((cw,ch),Image.BOX),np.float32).ravel()/255)
        s.G=np.stack(G); s.m=s.G.mean(1); s.Z=s.G-s.m[:,None]; s.v=(s.Z**2).sum(1)+1e-4
        o=np.argsort(s.m[[CH.index(c) for c in RAMP]]); s.ramp=np.array([CH.index(RAMP[i]) for i in o])
    def prep(s,im,cols,rows):
        im=ImageOps.fit(im.convert("RGB"),(cols*s.cw,rows*s.ch),Image.LANCZOS); im=im.convert("L"); im=ImageOps.autocontrast(im,cutoff=(1,.5)); base=im.filter(ImageFilter.GaussianBlur(28))   # blanco y negro
        a=np.asarray(im,np.float32); b=np.asarray(base,np.float32); a=np.clip(a+(a-b)*.35,0,255)/255; a=a*a*(3-2*a)*.6+a*.4   # contraste local y curva de película
        im=Image.fromarray((a*243+4).astype(np.uint8)).convert("RGB")
        im=im.filter(ImageFilter.GaussianBlur(.6)); return np.asarray(im,np.float32)
    def cells(s,a):
        """-> (indices de signo, color de letra, color de fondo)"""
        R,C=a.shape[0]//s.ch,a.shape[1]//s.cw; P=a.reshape(R,s.ch,C,s.cw,3).transpose(0,2,1,3,4).reshape(R*C,-1,3); mu=P.mean(1)
        cov=np.einsum("kp,npc->nkc",s.Z,P)/s.v[None,:,None]            # contraste óptimo letra-fondo por signo
        gain=(cov**2).sum(2)*s.v[None]; k=gain.argmax(1); d=cov[np.arange(len(k)),k]; d=d*(.5+.5*np.clip(gain.max(1)/(((P-mu[:,None])**2).sum((1,2))+1),0,1)**.5)[:,None]; m=s.m[k][:,None]; fg=mu+d*(1-m); bg=mu-d*m
        flat=np.abs(d).max(1)<34; l=mu@np.array([.299,.587,.114],np.float32)/255     # zonas lisas: textura suave según el brillo
        j=(np.arange(len(k))*7+np.arange(len(k))//C*3)%3-1
        r=s.ramp[np.clip((l*(len(s.ramp)-1)).astype(int)+j,0,len(s.ramp)-1)]; k=np.where(flat,r,k); mr=s.m[r][:,None]
        dd=np.clip(mu*.32+10,0,64); f=flat[:,None]; fg=np.where(f,mu+dd*(1-mr),fg); bg=np.where(f,mu-dd*mr,bg); bg=bg*.38; fg=fg*.9+8      # fondo oscuro y signos claros, como los fondos de pantalla
        return k.reshape(R,C),np.clip(fg,0,255).astype(int).reshape(R,C,3),np.clip(bg,0,255).astype(int).reshape(R,C,3)
def ansi(k,fg,bg,ox,oy):
    o=[]
    for y in range(k.shape[0]):
        r=f"\x1b[{oy+y+1};{ox+1}H"
        for c,f,b in zip(k[y].tolist(),fg[y].tolist(),bg[y].tolist()): r+="\x1b[38;2;%d;%d;%d;48;2;%d;%d;%dm"%(*f,*b)+CH[c]
        o.append(r)
    return "".join(o)+"\x1b[0m"
