"""Tipografía de píxeles propia + dibujo fino con bloques 2x4 (octantes)."""
import unicodedata,re,subprocess
G={}
def _g(s):
    for blk in s.strip().split("\n\n"):
        L=blk.split("\n"); ks=L[0].split(" ")
        cols=[r.split("|") for r in L[1:]]
        for i,k in enumerate(ks): G[k]=[c[i] for c in cols]
_g('''A B C D E F G
.###.|####.|.####|####.|#####|#####|.####
#...#|#...#|#....|#...#|#....|#....|#....
#...#|#...#|#....|#...#|#....|#....|#....
#####|####.|#....|#...#|####.|####.|#..##
#...#|#...#|#....|#...#|#....|#....|#...#
#...#|#...#|#....|#...#|#....|#....|#...#
#...#|####.|.####|####.|#####|#....|.####

H I J K L M N
#...#|###|...#|#...#|#...|#.....#|#....#
#...#|.#.|...#|#..#.|#...|##...##|##...#
#...#|.#.|...#|#.#..|#...|#.#.#.#|#.#..#
#####|.#.|...#|##...|#...|#..#..#|#..#.#
#...#|.#.|...#|#.#..|#...|#.....#|#...##
#...#|.#.|#..#|#..#.|#...|#.....#|#....#
#...#|###|.##.|#...#|####|#.....#|#....#

O P Q R S T U
.###.|####.|.###.|####.|.####|#####|#...#
#...#|#...#|#...#|#...#|#....|..#..|#...#
#...#|#...#|#...#|#...#|#....|..#..|#...#
#...#|####.|#...#|####.|.###.|..#..|#...#
#...#|#....|#.#.#|#.#..|....#|..#..|#...#
#...#|#....|#..#.|#..#.|....#|..#..|#...#
.###.|#....|.##.#|#...#|####.|..#..|.###.

V W X Y Z ? !
#...#|#.....#|#...#|#...#|#####|.###.|#
#...#|#.....#|#...#|#...#|....#|#...#|#
#...#|#.....#|.#.#.|.#.#.|...#.|....#|#
#...#|#..#..#|..#..|..#..|..#..|...#.|#
#...#|#.#.#.#|.#.#.|..#..|.#...|..#..|#
.#.#.|##...##|#...#|..#..|#....|.....|.
..#..|#.....#|#...#|..#..|#####|..#..|#

0 1 2 3 4 5 6
.###.|.#.|.###.|####.|#..#.|#####|.###.
#...#|##.|#...#|....#|#..#.|#....|#....
#..##|.#.|....#|....#|#..#.|####.|#....
#.#.#|.#.|...#.|.###.|#####|....#|####.
##..#|.#.|..#..|....#|...#.|....#|#...#
#...#|.#.|.#...|....#|...#.|#...#|#...#
.###.|###|#####|####.|...#.|.###.|.###.

7 8 9 & $ % #
#####|.###.|.###.|.##..|..#..|#...#|.#.#.
....#|#...#|#...#|#..#.|.####|#..#.|#####
...#.|#...#|#...#|#.#..|#.#..|...#.|.#.#.
...#.|.###.|.####|.#...|.###.|..#..|.#.#.
..#..|#...#|....#|#.#.#|..#.#|.#...|.#.#.
..#..|#...#|....#|#..#.|####.|.#..#|#####
..#..|.###.|.###.|.##.#|..#..|#...#|.#.#.

, . : ; ' " -
..|.|.|..|#|#.#|...
..|.|.|..|#|#.#|...
..|.|#|.#|.|...|...
..|.|.|..|.|...|###
..|.|.|..|.|...|...
.#|.|#|.#|.|...|...
#.|#|.|#.|.|...|...

( ) / * + = _
.#|#.|....#|.....|.....|....|....
#.|.#|...#.|#.#.#|..#..|....|....
#.|.#|...#.|.###.|..#..|####|....
#.|.#|..#..|#####|#####|....|....
#.|.#|.#...|.###.|..#..|####|....
#.|.#|.#...|#.#.#|..#..|....|....
.#|#.|#....|.....|.....|....|####''')
G["¡"]=G["!"][::-1]; G["¿"]=[r[::-1] for r in G["?"][::-1]]; G[" "]=["..."]*7
G["Ç"]=G["C"]
AC={"\u0301":["...#.","..#.."],"\u0300":[".#...","..#.."],"\u0303":[".##.#","#.##."],"\u0308":[".#.#.","....."],"\u0302":["..#..",".#.#."]}
SUB={"’":"'","‘":"'","`":"'","´":"'","“":'"',"”":'"',"«":'"',"»":'"',"–":"-","—":"-","…":"...","[":"(","]":")","ß":"SS","Æ":"AE","Œ":"OE","Ø":"O"}
def clean(t):
    for a,b in SUB.items(): t=t.replace(a,b).replace(a.lower(),b)
    return re.sub(r"\s+"," ",t.upper()).strip()
def chars(t):
    """[(glifo,acento)] o None si hay letras de otro alfabeto."""
    o=[]
    for c in unicodedata.normalize("NFD",t):
        if unicodedata.combining(c):
            if o and c in AC: o[-1]=(o[-1][0],c)
        elif c in G: o.append((c,None))
        elif c.isalpha(): return None
    return o
def width(cs,s): return sum(len(G[c][0])*s+s//2+s for c,_ in cs)-s
def split(words,n,w):
    """Reparte palabras en n líneas lo más parejas posible (minimiza la más larga)."""
    lo=max(w(x) for x in words); hi=w(" ".join(words))
    def lay(m):
        L=[];cur=""
        for x in words:
            k=(cur+" "+x).strip()
            if cur and w(k)>m: L.append(cur);cur=x
            else: cur=k
        return L+[cur]
    while lo<hi:
        m=(lo+hi)//2
        if len(lay(m))<=n: hi=m
        else: lo=m+1
    return lay(lo)
def raster(text,W,H):
    """-> (filas de bits HxW, [(y0,y1,x0,x1)] por línea)"""
    t=clean(text); B=[bytearray(W) for _ in range(H)]; sp=[]
    if chars(t) is None: return other(text,W,H)
    words=t.split(" "); best=None
    wid=lambda s:(lambda x:width(chars(x),s) if chars(x) else 0)
    for s in (6,5,4,3,2,1):
        n=(H-2*s+3*s)//(10*s)
        if n<1: continue
        for m in range(1,n+1):      # los menos renglones posibles, bien repartidos
            L=split(words,m,wid(s))
            if len(L)<=m and max(wid(s)(l) for l in L)<=W: best=(s,L); break
        if best: break
    if not best: return B,sp
    s,L=best; b=s//2; y=(H-(len(L)*10*s-3*s))//2
    for l in L:
        cs=chars(l); w=width(cs,s); x=x0=(W-w)//2
        def dots(rows,X,Y):
            for j,r in enumerate(rows):
                for i,c in enumerate(r):
                    if c=="#":
                        for yy in range(Y+j*s,Y+j*s+s):
                            if 0<=yy<H:
                                for xx in range(max(0,X+i*s),min(W,X+i*s+s+b)): B[yy][xx]=1
        for c,a in cs:
            g=G[c]; dots(g,x,y)
            if a: dots(AC[a],x+(len(g[0])-5)*s//2,y-2*s-(s+1)//3)
            x+=len(g[0])*s+b+s
        sp.append((y-3*s,y+7*s,x0,x0+w)); y+=10*s
    return B,sp
def other(text,W,H):
    """Japonés, coreano, cirílico...: usa la fuente del sistema."""
    from PIL import Image,ImageDraw,ImageFont
    cp=max((ord(c) for c in text if c.isalpha()),default=65)
    p,i=(subprocess.run(["fc-match","-f","%{file}|%{index}",f"sans:bold:charset={cp:x}"],capture_output=True,text=True).stdout.split("|")+["0"])[:2]
    cjk=not " " in text.strip(); words=list(text.strip()) if cjk else text.split()
    for px in (52,44,38,32,27,22,18,14):
        f=ImageFont.truetype(p,px,index=int(i)&0xffff); ls=[];cur=""
        for w in words:
            k=cur+w if cjk else (cur+" "+w).strip()
            if cur and f.getlength(k)>W-4: ls.append(cur);cur=w
            else: cur=k
        ls.append(cur); h=int(px*1.25)
        if h*len(ls)<=H and all(f.getlength(l)<=W for l in ls): break
    im=Image.new("L",(W,H),0); d=ImageDraw.Draw(im); y=(H-h*len(ls))//2; sp=[]
    for l in ls:
        w=f.getlength(l); x=int((W-w)//2); d.text((x,y+h//2),l,fill=255,font=f,anchor="lm"); sp.append((y,y+h,x,int(x+w))); y+=h
    q=im.tobytes(); return [bytearray(v>120 for v in q[r*W:(r+1)*W]) for r in range(H)],sp
# --- octantes: bits 1..8 = (fila,columna) de arriba a abajo, izquierda a derecha
OCT=[None]*256
def _o():
    m=lambda s:sum(1<<(int(c)-1) for c in s)
    q={"":" ","12345678":"█","1234":"▀","5678":"▄","1357":"▌","2468":"▐","13":"▘","24":"▝","57":"▖","68":"▗","1368":"▚","2457":"▞","123457":"▛","123468":"▜","135678":"▙","245678":"▟",
       "78":"▂","345678":"▆","12":"\U0001FB82","123456":"\U0001FB85","1":"\U0001CEA8","2":"\U0001CEAB","7":"\U0001CEA3","8":"\U0001CEA0","35":"\U0001FBE6","46":"\U0001FBE7"}
    for k,v in q.items(): OCT[m(k)]=v
    rest=[i for i in range(256) if OCT[i] is None]
    for n,i in enumerate(rest): OCT[i]=chr(0x1CD00+n)
_o()
