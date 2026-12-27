#!/usr/bin/env python3
"""Datos del equipo en JSON, una línea cada 1,5 s (los usa la ficha mientras está abierta)."""
import json,time,glob,os,subprocess,re,sys
def rd(p,d=""):
    try: return open(p).read().strip()
    except OSError: return d
def out(*a):
    try: return subprocess.run(a,capture_output=True,text=True,timeout=8).stdout.strip()
    except (OSError,subprocess.TimeoutExpired): return ""
hw={}
for h in glob.glob("/sys/class/hwmon/*"): hw.setdefault(rd(h+"/name"),h)
gpu=next((os.path.dirname(p) for p in glob.glob("/sys/class/drm/card*/device/gpu_busy_percent")),"")
def cpu():
    v=list(map(int,rd("/proc/stat").split("\n")[0].split()[1:9])); return sum(v),v[3]+v[4]
def net():
    r=t=0
    for l in rd("/proc/net/dev").split("\n")[2:]:
        n,x=l.split(":"); x=x.split()
        if os.path.exists(f"/sys/class/net/{n.strip()}/device"): r+=int(x[0]); t+=int(x[8])
    return r,t
temp=lambda n:int(rd(hw.get(n,"")+"/temp1_input","0") or 0)//1000
m=re.search(r"model name\s*: (.*)",rd("/proc/cpuinfo")); nombre=re.sub(r"\s*(with|\d+-Core).*","",m[1]) if m else ""
fijo=dict(cpu_n=nombre,nucleos=os.cpu_count(),kernel=os.uname().release,paq=out("pacman","-Qq").count("\n")+1,exp=out("pacman","-Qqe").count("\n")+1,flat=len([l for l in out("flatpak","list","--app","--columns=application").split("\n") if l]),niri=out("niri","--version").split(" (")[0])
o=out("niri","msg","--json","outputs")
try: x=next(iter(json.loads(o).values())); q=x["modes"][x["current_mode"]]; fijo["pantalla"]=f'{q["width"]}x{q["height"]} @ {round(q["refresh_rate"]/1000)} Hz'
except (ValueError,StopIteration,KeyError,TypeError): fijo["pantalla"]="?"
fijo["gpu_n"]=(re.search(r"\[(Radeon[^\]/]*(?:/[^\]]*)?)\]",out("lspci")) or [0,"Radeon"])[1]
import signal; signal.signal(signal.SIGPIPE,signal.SIG_DFL)
a=cpu(); b=net(); t=time.time(); time.sleep(.25)
while True:
    c=cpu(); d=net(); n=time.time(); dt=max(.01,n-t); M=dict((l.split(":")[0],int(l.split()[1])) for l in rd("/proc/meminfo").split("\n")); s=os.statvfs("/"); up=int(float(rd("/proc/uptime","0").split()[0]))
    print(json.dumps(dict(fijo,cpu=round(100*(1-(c[1]-a[1])/max(1,c[0]-a[0]))),cpu_t=temp("k10temp"),gpu=int(rd(gpu+"/gpu_busy_percent","0") or 0),gpu_t=temp("amdgpu"),vram=round(int(rd(gpu+"/mem_info_vram_used","0"))/2**30,1),vram_t=round(int(rd(gpu+"/mem_info_vram_total","0"))/2**30),
        ram=round((M["MemTotal"]-M["MemAvailable"])/2**20,1),ram_t=round(M["MemTotal"]/2**20),disco=round((s.f_blocks-s.f_bfree)*s.f_frsize/2**30),disco_t=round(s.f_blocks*s.f_frsize/2**30),disco_c=temp("nvme"),baja=(d[0]-b[0])/dt,sube=(d[1]-b[1])/dt,up=f"{up//3600} h {up%3600//60} min")),flush=True)
    a,b,t=c,d,n; time.sleep(1.5)
