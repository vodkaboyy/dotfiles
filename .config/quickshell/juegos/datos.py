#!/usr/bin/env python3
"""datos.py [poner-al-dia]: junta los juegos de Steam y de Heroic (Epic, GOG, Amazon) en ~/.cache/juegos/juegos.json.
Sin argumentos solo lee lo que hay en el equipo (rápido). Con 'poner-al-dia' busca nombres y carátulas que falten."""
import glob,hashlib,json,os,re,sys,time,urllib.request
from concurrent.futures import ThreadPoolExecutor
H=os.path.expanduser('~'); C=H+'/.cache/juegos'; S=H+'/.local/share/Steam'; HE=H+'/.config/heroic/store_cache'; os.makedirs(C+'/caratulas',exist_ok=True)
def lee(p,d):
    try: return json.load(open(p))
    except (OSError,ValueError): return d
def guarda(p,o): open(p+'.tmp','w').write(json.dumps(o,ensure_ascii=False)); os.replace(p+'.tmp',p)
def trae(u):
    return urllib.request.urlopen(urllib.request.Request(u,headers={'User-Agent':'Mozilla/5.0'}),timeout=15).read()
NOM=lee(C+'/steam-nombres.json',{})
OCULTO=re.compile(r'^(Proton|Steam Linux Runtime|Steamworks)')
def steam():
    inst={}; libs=[S]
    try: libs=re.findall(r'"path"\s+"([^"]+)"',open(S+'/steamapps/libraryfolders.vdf').read()) or libs
    except OSError: pass
    for l in libs:
        for f in glob.glob(l+'/steamapps/appmanifest_*.acf'):
            k=dict(re.findall(r'"(appid|name|SizeOnDisk|LastPlayed)"\s+"([^"]*)"',open(f,errors='ignore').read()))
            if 'appid' in k: inst[k['appid']]=k; NOM.setdefault(k['appid'],[k.get('name',''),'game'])
    jug={}
    for f in glob.glob(S+'/userdata/[1-9]*/config/localconfig.vdf'):
        t=open(f,errors='ignore').read()
        for a,b in re.findall(r'\n\t{5}"(\d+)"\n\t{5}\{(.*?)\n\t{5}\}',t,re.S):
            p=re.search(r'"Playtime"\s+"(\d+)"',b); u=re.search(r'"LastPlayed"\s+"(\d+)"',b)
            if p or u: jug[a]=(int(p[1]) if p else 0,int(u[1]) if u else 0)
    ids=set(inst)|set(jug)|{d for d in os.listdir(S+'/appcache/librarycache') if d.isdigit()} if os.path.isdir(S+'/appcache/librarycache') else set(inst)|set(jug)
    R=[]
    for i in ids:
        n=NOM.get(i)
        if not n or n[1]!='game' or not n[0] or OCULTO.match(n[0]): continue
        c=glob.glob(f'{S}/appcache/librarycache/{i}/**/library_600x900*.jpg',recursive=True)+[f'{C}/caratulas/steam-{i}.jpg']; c=[x for x in c if os.path.isfile(x) and os.path.getsize(x)]
        m,u=jug.get(i,(0,0)); k=inst.get(i,{})
        R.append(dict(id='steam-'+i,nombre=n[0],tienda='Steam',instalado=i in inst,minutos=m,ultimo=max(u,int(k.get('LastPlayed',0) or 0)),gb=round(int(k.get('SizeOnDisk',0) or 0)/1e9,1),caratula=c[0] if c else '',abrir=f'steam://{"rungameid" if i in inst else "install"}/{i}'))
    return R,ids
def heroic():
    R=[]; U={}; hist=lee(H+'/.config/heroic/store/timestamp.json',{})
    for f,q,t in (('legendary_library','legendary','Epic'),('gog_library','gog','GOG'),('nile_library','nile','Amazon')):
        j=lee(f'{HE}/{f}.json',{}); L=j.get('library') or j.get('games') or []
        for g in L:
            if (g.get('install') or {}).get('is_dlc') or g.get('app_name')=='gog-redist' or not g.get('title'): continue
            a=g['app_name']; c=f'{C}/caratulas/{q}-{hashlib.sha1(a.encode()).hexdigest()[:16]}.jpg'; U[c]=g.get('art_square') or g.get('art_cover') or ''
            h=hist.get(a,{}); u=0
            try: u=int(time.mktime(time.strptime(h['lastPlayed'][:19],'%Y-%m-%dT%H:%M:%S')))
            except (KeyError,ValueError): pass
            R.append(dict(id=q+'-'+a,nombre=g['title'],tienda=t,instalado=bool(g.get('is_installed')),minutos=int(h.get('totalPlayed',0) or 0),ultimo=u,gb=0,caratula=c if os.path.isfile(c) and os.path.getsize(c) else '',abrir=f'heroic://launch?appName={a}&runner={q}'))
    return R,U
def lutris():
    import sqlite3
    try:
        with sqlite3.connect(f'file:{H}/.local/share/lutris/pga.db?mode=ro',uri=True,timeout=2) as c: F=c.execute("select id,name,slug,lastplayed,playtime from games where installed=1 and coalesce(runner,'')!='steam'").fetchall()
    except sqlite3.Error: return []
    R=[]
    for i,n,s,u,h in F:
        c=next((x for x in (f'{H}/.local/share/lutris/coverart/{s}.jpg',f'{H}/.cache/lutris/coverart/{s}.jpg') if os.path.isfile(x)),'')
        R.append(dict(id=f'lutris-{i}',nombre=n or s,tienda='Lutris',instalado=True,minutos=int(float(h or 0)*60),ultimo=int(u or 0),gb=0,caratula=c,abrir=f'lutris:rungameid/{i}'))
    return R
def otros():
    """juegos que no son de ninguna tienda: se apuntan en otros.json"""
    R=[]
    for g in lee(H+'/.config/quickshell/juegos/otros.json',[]):
        R.append(dict(dict(tienda='Otros',instalado=True,minutos=0,ultimo=0,gb=0,caratula=''),**g))
    return R
def todo():
    a,_=steam(); b,_=heroic(); L=sorted(a+b+lutris()+otros(),key=lambda g:(not g['instalado'],-g['ultimo'],g['nombre'].lower())); guarda(C+'/juegos.json',L); return L
def alDia():
    _,ids=steam(); f=[i for i in ids if i not in NOM][:180]
    for n,i in enumerate(f):
        try:
            d=json.loads(trae(f'https://store.steampowered.com/api/appdetails?appids={i}&filters=basic&l=spanish'))[i]
            NOM[i]=[d['data']['name'],d['data']['type']] if d.get('success') else ['','']
        except urllib.error.HTTPError as e:
            if e.code==429: break
        except Exception: pass
        if n%10==9: guarda(C+'/steam-nombres.json',NOM); todo()
    guarda(C+'/steam-nombres.json',NOM)
    a,_=steam(); _,U=heroic(); T={C+'/caratulas/'+g['id']+'.jpg':'https://cdn.cloudflare.steamstatic.com/steam/apps/%s/library_600x900.jpg'%g['id'][6:] for g in a if not g['caratula']}
    for c,u in U.items():
        if u.startswith('https://') and not os.path.isfile(c): T[c]=u+('?h=640&w=480&resize=1' if 'epicgames.com' in u else '')
    def baja(x):
        try: b=trae(x[1])
        except urllib.error.HTTPError as e:
            if e.code!=404: return
            b=b''
        except Exception: return
        open(x[0]+'.tmp','wb').write(b); os.replace(x[0]+'.tmp',x[0])
    with ThreadPoolExecutor(6) as p: list(p.map(baja,T.items()))
import urllib.error
if sys.argv[1:]==['poner-al-dia']: alDia()
L=todo(); print(len(L),'juegos,',sum(g['instalado'] for g in L),'instalados,',sum(not g['caratula'] for g in L),'sin carátula')
