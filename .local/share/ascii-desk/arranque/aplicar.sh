#!/bin/sh
# Pone el tema de arranque: menú Limine + pantalla de carga. Usar con pkexec. Se puede repetir.
set -e
A=/home/vodkaboy/.local/share/ascii-desk/arranque; P=/usr/share/plymouth/themes/vodkaboy
snapper -c root create -d "antes del tema de arranque" && echo instantanea-ok
cp -n /boot/limine.conf /boot/limine.conf.antes-ascii; cp -n /etc/plymouth/plymouthd.conf /etc/plymouth/plymouthd.conf.antes-ascii; cp -n /etc/default/limine /etc/default/limine.antes-ascii
mkdir -p $P; cp $A/plymouth-vodkaboy/* $P/; chmod 755 $P; chmod 644 $P/*
sed -i 's/^Theme=.*/Theme=vodkaboy/' /etc/plymouth/plymouthd.conf; grep -q '^Theme=vodkaboy' /etc/plymouth/plymouthd.conf
grep -q '^FIND_BOOTLOADERS=' /etc/default/limine || echo 'FIND_BOOTLOADERS=no' >> /etc/default/limine
cp $A/limine-ascii.png $A/letra-8x16.bin /boot/
limine-mkinitcpio || { echo FALLO-mkinitcpio; sed -i 's/^Theme=.*/Theme=cachyos/' /etc/plymouth/plymouthd.conf; limine-mkinitcpio; exit 1; }
python3 -I $A/limine-edita.py /boot/limine.conf /boot/limine.conf.nueva; mv /boot/limine.conf.nueva /boot/limine.conf; sync
cmp $A/limine-ascii.png /boot/limine-ascii.png; cmp $A/letra-8x16.bin /boot/letra-8x16.bin; echo archivos-ok
for i in /boot/*/linux-cachyos*/initramfs; do echo "$i $(stat -c %s,%y $i) vodkaboy=$(lsinitcpio $i | grep -c themes/vodkaboy/)"; done
sed -n 1,45p /boot/limine.conf; grep -nE '^/' /boot/limine.conf; tail -4 /boot/limine.conf
sh /home/vodkaboy/.local/share/ascii-desk/login/aplicar.sh >/dev/null && cmp /home/vodkaboy/.local/share/ascii-desk/login/fondo-login.png /var/lib/noctalia-greeter/fondo-login.png && echo login-ok
