#!/usr/bin/env python3
"""El arte del tema (luna, nubes, estrellas y VODKABOY). Los dibujos viven en ~/Imágenes/Arte-ASCII como texto.
arte-tema.py          crea los que falten y vuelve a generar las imágenes de ZapZap, Spotify, Discord y el bloqueo
arte-tema.py rehacer  vuelve a sacar la luna y las nubes de la foto (pisa luna*.txt y nubes*.txt)"""
import os,sys,random,subprocess,base64,io
import numpy as np
from PIL import Image,ImageDraw,ImageFont
H=os.path.expanduser('~'); D=os.path.dirname(os.path.abspath(__file__)); A=H+'/Imágenes/Arte-ASCII/'; B=A+'.brillo/'
sys.path.insert(0,D)
FT=subprocess.run(["fc-match","-f","%{file}","JetBrainsMono Nerd Font Mono:style=Bold"],capture_output=True,text=True).stdout
NOMBRE=['██╗   ██╗ ██████╗ ██████╗ ██╗  ██╗ █████╗ ██████╗  ██████╗ ██╗   ██╗','██║   ██║██╔═══██╗██╔══██╗██║ ██╔╝██╔══██╗██╔══██╗██╔═══██╗╚██╗ ██╔╝','██║   ██║██║   ██║██║  ██║█████╔╝ ███████║██████╔╝██║   ██║ ╚████╔╝ ','╚██╗ ██╔╝██║   ██║██║  ██║██╔═██╗ ██╔══██║██╔══██╗██║   ██║  ╚██╔╝  ',' ╚████╔╝ ╚██████╔╝██████╔╝██║  ██╗██║  ██║██████╔╝╚██████╔╝   ██║   ','  ╚═══╝   ╚═════╝ ╚═════╝ ╚═╝  ╚═╝╚═╝  ╚═╝╚═════╝  ╚═════╝    ╚═╝   ']

def de_la_foto(C,R,sufijo):
    """la foto de la luna sobre las nubes -> dos textos: luna (color del sistema) y nubes (gris)"""
    from fotoascii import Conv,CH
    cw,ch=6,11
    im=Image.open(H+'/Imágenes/Wallpapers-originales/luna-nubes.jpg').convert('RGB').resize((1920,1080)).crop((235,215,1685,900))
    cv=Conv(cw,ch); px=cv.prep(im,C,R); k,fg,_=cv.cells(px); lum=px[:,:,0].reshape(R,ch,C,cw).mean((1,3))
    L=[[' ']*C for _ in range(R)]; N=[[' ']*C for _ in range(R)]; V=np.zeros((R,C),np.uint8)
    for y in range(R):
        for x in range(C):
            if lum[y,x]<11: continue
            borde=min(1,x/(C*.11),(C-1-x)/(C*.11))*min(1,(R-y)/(R*.11)); v=min(255,fg[y,x].mean()*1.12)*borde
            if v<=6: continue
            luna=y<R*.5 and abs(x-C/2)<C*.37
            (L if luna else N)[y][x]=CH[k[y,x]]; V[y,x]=int(v)
    for n,T in(('luna',L),('nubes',N)): open(A+n+sufijo+'.txt','w').write('\n'.join(''.join(f).rstrip() for f in T)+'\n')
    Image.fromarray(V).save(B+'luna'+sufijo+'.png')

def lee(n):
    return open(A+n+'.txt').read().rstrip('\n').split('\n')

def capa(lienzo,lineas,x0,y0,cw,ch,px,brillo=None,alfa=255):
    """escribe un texto en una imagen blanca con transparencia; los bloques se pintan macizos"""
    d=ImageDraw.Draw(lienzo); f=ImageFont.truetype(FT,px)
    for r,l in enumerate(lineas):
        for c,s in enumerate(l):
            if s==' ': continue
            a=alfa
            if brillo is not None and r<brillo.shape[0] and c<brillo.shape[1] and brillo[r,c]: a=int(brillo[r,c])*alfa//255
            X,Y=x0+c*cw,y0+r*ch
            if s=='█': d.rectangle((X,Y,X+cw-1,Y+ch-1),fill=(255,a))
            else: d.text((X,Y),s,fill=(255,a),font=f)

def vacio(w,h): return Image.new('LA',(w,h),(255,0))
def brillo(n):
    try: return np.asarray(Image.open(B+n+'.png'))
    except OSError: return None

def retrato(sufijo,cw,ch,px,nombre=True,texto=""):
    """(gris, color): luna, nubes y VODKABOY, como en ZapZap"""
    L,N=lee('luna'+sufijo),lee('nubes'+sufijo); b=brillo('luna'+sufijo)
    C=max(map(len,L+N)); W,Hh=max(C*cw,560),max(len(L),len(N))*ch
    alto=Hh+(6*16+14 if nombre else 0)+(34 if texto else 0)
    gris,color=vacio(W,alto),vacio(W,alto); x=(W-C*cw)//2
    capa(color,L,x,0,cw,ch,px,b); capa(gris,N,x,0,cw,ch,px,b)
    if nombre:
        T=lee('vodkaboy'); n=max(map(len,T)); x0=(W-n*8)//2; y0=Hh+8
        capa(gris,[''.join(s if s=='█' else ' ' for s in l) for l in T],x0,y0,8,16,13,alfa=235)
        capa(color,[''.join(' ' if s=='█' else s for s in l) for l in T],x0,y0,8,16,13,alfa=190)
    if texto:
        d=ImageDraw.Draw(gris); f=ImageFont.truetype(FT,14); d.text(((W-d.textlength(texto,font=f))/2,alto-24),texto,fill=(255,120),font=f)
    return gris,color

def uri(im):
    o=io.BytesIO(); im.save(o,'PNG',optimize=True); return 'data:image/png;base64,'+base64.b64encode(o.getvalue()).decode()

def textos(rehacer):
    if rehacer or not os.path.exists(A+'luna.txt'): de_la_foto(143,37,'')
    if rehacer or not os.path.exists(A+'luna-chica.txt'): de_la_foto(96,25,'-chica')
    if not os.path.exists(A+'vodkaboy.txt'): open(A+'vodkaboy.txt','w').write('\n'.join(NOMBRE)+'\n')
    if not os.path.exists(A+'estrellas.txt'):
        random.seed(8); T=[[' ']*96 for _ in range(32)]
        for _ in range(75): T[random.randrange(32)][random.randrange(96)]=random.choice(".·+*.·")
        open(A+'estrellas.txt','w').write('\n'.join(''.join(f).rstrip() for f in T)+'\n')

def imagenes():
    # ZapZap: pantalla sin chat, fondo de los chats y estrellas
    gris,color=retrato('',6,11,10,texto="selecciona un chat para empezar")
    gris.save(D+'/temas/zapzap-globo.png',optimize=True); color.save(D+'/temas/zapzap-acento.png',optimize=True)
    g,c=retrato('-chica',6,11,10,nombre=False); g.alpha_composite(c)
    a=g.getchannel('A').point(lambda v:v*52//255); g.putalpha(a); g.save(D+'/temas/zapzap-luna.png',optimize=True)
    E=vacio(700,700); capa(E,lee('estrellas'),4,4,7,21,13,alfa=45); E.save(D+'/temas/zapzap-estrellas.png',optimize=True)
    # pantalla de bloqueo
    gris,color=retrato('-chica',6,11,10)
    gris.save(D+'/inir/bloqueo/nubes.png',optimize=True); color.save(D+'/inir/bloqueo/luna.png',optimize=True)
    E=vacio(1920,1080); T=lee('estrellas')
    for i in range(2):
        for j in range(2): capa(E,T,i*960+(j*137)%300,j*540+i*61,10,17,14,alfa=110)
    E.save(D+'/inir/bloqueo/estrellas.png',optimize=True)
    # Spotify, página de inicio y demás: programas.py la pinta con el color del sistema
    gris,color=retrato('-chica',5,9,8,nombre=False)
    gris.save(D+'/temas/arte-gris.png',optimize=True); color.save(D+'/temas/arte-color.png',optimize=True)
    for f in('gris','color'):
        import shutil; shutil.copy(D+'/temas/arte-'+f+'.png',D+'/inicio/arte-'+f+'.png')

if __name__=="__main__":
    textos('rehacer' in sys.argv[1:]); imagenes(); print("arte generado")
