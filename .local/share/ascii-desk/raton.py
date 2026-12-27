"""Posición del cursor para los widgets. La escribe medusa/shell.qml en $XDG_RUNTIME_DIR/ascii-raton; desk.py pasa el sitio de cada widget en ASCII_SITIO."""
import os,time,math
F=os.environ.get("XDG_RUNTIME_DIR","/tmp")+"/ascii-raton"
class Raton:
    def __init__(s):
        try: s.r=tuple(map(int,os.environ["ASCII_SITIO"].split(",")))
        except (KeyError,ValueError): s.r=None
        s.k=0.0; s.x=s.y=-99.0; s.t=time.time(); s.cerca=False
    def __call__(s,W,H,margen=45):
        """-> (columna, fila, fuerza 0-1). La fuerza sube y baja con suavidad"""
        n=time.time(); dt=min(.2,n-s.t); s.t=n; s.cerca=False
        if s.r:
            try: a,b=map(float,open(F).read().split())
            except (OSError,ValueError): a=b=-9999
            X,Y,w,h=s.r
            if X-margen<=a<=X+w+margen and Y-margen<=b<=Y+h+margen:
                x,y=(a-X)/w*W,(b-Y)/h*H; q=1-math.exp(-dt*18) if s.k>.05 else 1
                s.x+=(x-s.x)*q; s.y+=(y-s.y)*q; s.cerca=True
        s.k+=((1 if s.cerca else 0)-s.k)*(1-math.exp(-dt*(9 if s.cerca else 4)))
        if s.k<.01 and not s.cerca: s.k=0.0
        return s.x,s.y,s.k
    def espera(s,secs):
        """duerme, pero despierta enseguida si llega el cursor"""
        f=time.time()+secs
        while (q:=f-time.time())>0:
            time.sleep(min(q,.08)); s(1,1)
            if s.cerca: return
