#!/usr/bin/env python3
"""limine-edita.py ENTRADA SALIDA: tema ASCII en blanco y negro; quita la entrada muerta de Windows y el "EFI fallback" (solo reabre este menú). No toca Linux ni las instantáneas."""
import sys,re
t=open(sys.argv[1],encoding='utf8').read(); L=lambda s:re.findall(r'^\s*(?:protocol: linux|kernel_path:.*|path:.*vmlinuz.*|module_path:.*|cmdline:.*|kernel_cmdline:.*)$',s,re.M); antes=L(t)
t,q=re.subn(r'^/\+Other systems and bootloaders\n//Windows Boot Manager\n(?:[ \t]+[^\n]*\n)+','',t,flags=re.M)
t,f=re.subn(r'^/EFI fallback\n(?:(?!/)[^\n]*(?:\n|\Z))*','',t,flags=re.M)
TEMA='''# Tema ASCII propio (vodkaboy)
term_palette: 0a0a0b;c4c4ca;c4c4ca;c4c4ca;86868e;86868e;86868e;d8d8dd
term_palette_bright: 55555d;ffffff;ffffff;ffffff;ffffff;ffffff;ffffff;ffffff
term_background: ff0a0a0b
term_foreground: d8d8dd
term_background_bright: ff2c2c31
term_foreground_bright: ffffff
term_font: boot():/letra-8x16.bin
term_font_size: 8x16
term_font_scale: 1x1
term_font_spacing: 0
term_margin: 340
term_margin_gradient: 0
interface_resolution: 1920x1080
interface_branding:
interface_help_hidden: yes
interface_help_colour: 86868e
interface_help_colour_bright: ffffff
wallpaper: boot():/limine-ascii.png
'''
t,w=re.subn(r'^# (?:CachyOS Limine theme|Tema ASCII propio).*?^wallpaper: [^\n]*\n',lambda m:TEMA,t,count=1,flags=re.M|re.S)
assert w==1 and antes and L(t)==antes and '//linux-cachyos\n' in t,'no cuadra: no se cambia nada'
open(sys.argv[2],'w',encoding='utf8').write(t); print('windows:',q,'fallback:',f,'tema:',w,'líneas de Linux iguales:',len(antes))
