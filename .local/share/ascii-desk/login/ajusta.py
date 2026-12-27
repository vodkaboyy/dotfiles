#!/usr/bin/env python3
"""ajusta.py greeter.toml: aspecto ASCII en blanco y negro, igual que el arranque. Conserva teclado, sesión, usuario y lo demás."""
import sys,tomllib
p=sys.argv[1]
try: d=tomllib.load(open(p,'rb'))
except FileNotFoundError: d={}
antes={k:d.get(k) for k in('session','user','keyboard','output','auth')}
a=d.setdefault('appearance',{}); a.update(scheme='Synced',theme_mode='dark',password_style='default',hide_logo=True,scheme_selector_position='hidden',power_buttons_position='bottom-right',corner_radius_scale=0.0,font_family='JetBrainsMono Nerd Font Mono')
a['palette']=dict(primary='#ececf0',on_primary='#0a0a0b',secondary='#c4c4ca',on_secondary='#0a0a0b',tertiary='#c4c4ca',on_tertiary='#0a0a0b',error='#e6a3a3',on_error='#0a0a0b',surface='#0a0a0b',on_surface='#ececf0',surface_variant='#151517',on_surface_variant='#96969e',outline='#4a4a52',shadow='#000000',hover='#2c2c31',on_hover='#ffffff')
a['wallpaper']=dict(path='/var/lib/noctalia-greeter/fondo-login.png',fill_mode='crop',fill_color='#0a0a0b')
d.setdefault('user',{}).setdefault('default','vodkaboy')
d['clock']=dict(enabled=True,position='above-panel',time_format='{:%H:%M}',date_format='%A, %d de %B',time_font_size=52,date_font_size=15)
assert all((d.get(k) or None)==(v or None) or k=='user' for k,v in antes.items())
def v(x):
    if isinstance(x,bool): return str(x).lower()
    if isinstance(x,(int,float)): return repr(x)
    if isinstance(x,list): return '['+', '.join(map(v,x))+']'
    return '"'+str(x).replace('\\','\\\\').replace('"','\\"')+'"'
def q(k): return k if k.replace('-','').replace('_','').isalnum() else v(k)
def saca(t,pre):
    o=[f'{q(k)} = {v(x)}' for k,x in t.items() if not isinstance(x,dict)]; r=(['['+'.'.join(map(q,pre))+']'] if pre and o else [])+o+([''] if o else [])
    for k,x in t.items():
        if isinstance(x,dict): r+=saca(x,pre+[k])
    return r
s='\n'.join(saca(d,[]))+'\n'; assert tomllib.loads(s)==d; open(p,'w').write(s); print('sesión:',d.get('session'),'teclado:',d.get('keyboard'),'usuario:',d.get('user'))
