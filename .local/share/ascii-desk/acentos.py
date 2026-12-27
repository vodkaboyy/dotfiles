#!/usr/bin/env python3
"""acentos.py IMAGEN...: guarda en acentos.json el tono de acento de cada original a color.
Las imágenes sin color reciben un pastel variado, fijo para cada nombre."""
import sys,os,json,colorsys,zlib
from PIL import Image
F=os.path.join(os.path.dirname(os.path.abspath(__file__)),"acentos.json")
try: J=json.load(open(F))
except (OSError,ValueError): J={}
for p in sys.argv[1:]:
    n=os.path.splitext(os.path.basename(p))[0]; H=[0.0]*36
    im=Image.open(p).convert("RGB").resize((240,135),Image.BOX); b=im.tobytes()
    for i in range(0,len(b),3):
        h,s,v=colorsys.rgb_to_hsv(b[i]/255,b[i+1]/255,b[i+2]/255)
        if s>.22 and v>.12: H[int(h*36)%36]+=s*v*v
    if sum(H)<240*135*.004: h=(155,176,198,218,240,266,290,325,8,26,43,95)[zlib.crc32(n.encode())%12]/360; J[n]=[h,(h+.17)%1]; continue
    sm=[H[i-1]*.6+H[i]+H[(i+1)%36]*.6 for i in range(36)]; i=max(range(36),key=lambda k:sm[k]); j=max((k for k in range(36) if min((k-i)%36,(i-k)%36)>=5),key=lambda k:sm[k])
    if sm[j]<sm[i]*.12: j=(i+3)%36
    J[n]=[(i+.5)/36,(j+.5)/36]
json.dump(J,open(F,"w"),indent=0)
