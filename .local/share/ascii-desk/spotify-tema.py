#!/usr/bin/env python3
"""Une spotify.css al tema de Spicetify (se puede repetir; sustituye la parte anterior)."""
import os,re
h=os.path.expanduser("~/"); p=h+".config/spicetify/Themes/InirTUI/user.css"; t=open(p).read(); n=open(h+".local/share/ascii-desk/spotify.css").read()
t=re.sub(r"\n*/\* === vodkaboy:.*?=== fin vodkaboy === \*/\n?","",t,flags=re.S).rstrip()+"\n\n"+n
open(p,"w").write(t)
