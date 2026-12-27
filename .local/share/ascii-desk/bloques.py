"""Letra de bloques, igual a la de lrcpop (github.com/SlurryMixx/-tacos-terminal-lyrics-SPOTIFYPORT, MIT;
basado en tacos-terminal-lyrics de tacoproz1). Añade ñ, acentos, ¿ ¡ y corrige glifos descuadrados."""
import unicodedata,letras
F={'A':["▄▀▄","█▀█","▀ ▀"],'B':["█▀▄","█▀▄","▀▀ "],'C':["▄▀▀","█  ","▀▀▀"],'D':["█▀▄","█ █","▀▀ "],'E':["█▀▀","█▀ ","▀▀▀"],'F':["█▀▀","█▀ ","▀  "],
'G':["▄▀▀","█ ▀","▀▀▀"],'H':["█ █","█▀█","▀ ▀"],'I':["█","█","▀"],'J':[" █"," █","▀ "],'K':["█ █","█▀▄","▀ ▀"],'L':["█  ","█  ","▀▀▀"],
'M':["█▄▀▄█","█ ▀ █","▀   ▀"],'N':["█▄ █","█ ▀█","▀  ▀"],'O':["▄▀▀▄","█  █"," ▀▀ "],'P':["█▀▄","█▀ ","▀  "],'Q':["▄▀▀▄","█ ▀█"," ▀▀▀"],'R':["█▀▄","█▀▄","▀ ▀"],
'S':["▄▀▀"," ▀▄","▀▀ "],'T':["▀█▀"," █ "," ▀ "],'U':["█ █","█ █","▀▀▀"],'V':["█ █","█ █"," ▀ "],'W':["█   █","█ ▄ █"," ▀ ▀ "],'X':["█ █"," █ ","▀ ▀"],
'Y':["█ █"," █ "," ▀ "],'Z':["▀▀█"," █ ","▀▀▀"],' ':["  ","  ","  "],'0':["▄▀▀▄","█  █"," ▀▀ "],'1':["▄█ "," █ ","▀▀▀"],'2':["▀▀▄","▄▀ ","▀▀▀"],
'3':["▀▀▄"," ▀▄","▀▀ "],'4':["█ █","▀▀█","  ▀"],'5':["█▀▀","▀▀▄","▀▀ "],'6':["▄▀▀","█▀▄","▀▀ "],'7':["▀▀█","  █","  ▀"],'8':["▄▀▄","▄▀▄"," ▀ "],
'9':["▄▀▄","▀▀█","▀▀ "],'!':["█","█","▀"],'?':["▀▀▄"," ▄▀"," ▀ "],'.':[" "," ","▀"],',':["  "," ▄","▀ "],"'":["█"," "," "],'"':["█ █","   ","   "],
'-':["   ","▀▀▀","   "],':':[" ","▀","▀"],';':[" ","▀","█"],'(':["▄▀","█ "," ▀"],')':["▀▄"," █","▀ "],'&':["▄▀▄ ","▄▀▄▀"," ▀ ▀"],'/':["  █"," █ ","▀  "],
'¡':["▄","█","▀"],'¿':[" ▄ ","▄▀ ","▀▀▀"],'$':["▄█▀"," █▄","▀▀ "],'%':["█ ▄","▄▀ ","▀ ▀"],'+':["   ","▀█▀","   "],'*':["▀▄▀","▀ ▀","   "],'#':["█▄█","█▄█","▀ ▀"],'=':["▄▄▄","▄▄▄","   "],'_':["   ","   ","▀▀▀"]}
F['Ç']=F['C']
AC={"\u0301":" ▄▀","\u0300":"▀▄ ","\u0303":"▄▀▄▀","\u0308":"▄ ▄","\u0302":"▄▀▄"}
def cs(t):
    o=[]
    for c in unicodedata.normalize("NFD",t):
        if unicodedata.combining(c):
            if o and c in AC: o[-1]=(o[-1][0],c)
        elif c in F: o.append((c,None))
        elif c.isalpha(): return None
    return o
def width(t): return sum(len(F[c][0])+1 for c,_ in cs(t))-1 if cs(t) else 0
def pixels(txt,W,H,cap=7):
    """Frase lo más grande posible en una rejilla de W x H puntos -> {(x,y): palabra} o None"""
    t=letras.clean(txt)
    if not cs(t): return None
    words=t.split(" ")
    for s in range(cap,0,-1):
        for m in range(1,min(6,(H//s+2)//8)+1):
            L=letras.split(words,m,width)
            if len(L)>m or max(map(width,L))*s>W: continue
            P={}; top=2 if any(a for _,a in cs(L[0])) else 0; y=(H//s-(top+8*len(L)-2))//2+top; oy=(H%s)//2
            if y-top<0: continue
            def dot(ux,uy,w):
                for j in range(s):
                    for i in range(s): P[ux+i,uy*s+oy+j]=w
            for l in L:
                x=(W-width(l)*s)//2
                for w in l.split(" "):
                    for c,a in cs(w):
                        g=F[c]; rows=[(y+2*r,g[r],0) for r in range(3)]
                        if a: rows.append((y-2,AC[a],(len(g[0])-len(AC[a]))*s//2))
                        for ry,txt_,dx in rows:
                            for i,ch in enumerate(txt_):
                                if ch in "█▀": dot(x+dx+i*s,ry,w)
                                if ch in "█▄": dot(x+dx+i*s,ry+1,w)
                        x+=(len(g[0])+1)*s
                    x+=3*s
                y+=8
            return P
    return None
def layout(txt,W,H):
    """-> [(y,x,texto,palabra)] centrado, o None si no cabe / es otro alfabeto"""
    t=letras.clean(txt)
    if not cs(t): return None
    words=t.split(" ")
    for m in range(1,H//3+1):
        L=letras.split(words,m,width)
        if len(L)<=m and max(map(width,L))<=W: break
    else: return None
    up=[1 if i or any(a for _,a in cs(l)) else 0 for i,l in enumerate(L)]; tot=sum(up)+3*len(L)
    if tot>H: return None
    y=(H-tot)//2; o=[]
    for l,u in zip(L,up):
        y+=u; x=(W-width(l))//2
        for w in l.split(" "):
            for c,a in cs(w):
                g=F[c]
                for r in range(3): o.append((y+r,x,g[r],w))
                if a: o.append((y-1,x+(len(g[0])-len(AC[a]))//2,AC[a],w))
                x+=len(g[0])+1
            x+=3
        y+=3
    return o
