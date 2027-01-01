#!/bin/sh
# Actualiza el sistema un minuto después de prender (solo repositorios configurados en pacman, sin AUR). Usar con pkexec.
# Quitarlo: pkexec systemctl disable --now actualizar-al-prender.timer
set -e
snapper -c root create -d "antes de activar las actualizaciones al prender"

cat > /usr/local/bin/actualizar-al-prender <<'S'
#!/bin/sh
aviso() { systemd-run --quiet --machine=vodkaboy@.host --user notify-send -a "Actualizaciones" "$1" "$2" 2>/dev/null || true; }
nm-online -q -t 120 || exit 0
[ -e /var/lib/pacman/db.lck ] && exit 0                                   # otro instalador está trabajando
[ "$(df --output=avail -k / | tail -1)" -lt 5000000 ] && { aviso "No se actualizó" "Queda poco espacio en el disco."; exit 0; }
aviso "Actualizando el sistema" "No apagues el equipo todavía."
antes=$(uname -r)
if pacman -Syu --noconfirm --noprogressbar; then          # snap-pac hace la instantánea antes y después
    if [ -d "/usr/lib/modules/$antes" ]; then aviso "Sistema al día" "Listo."
    else aviso "Sistema al día" "Reinicia cuando puedas para terminar."; fi
else
    aviso "No se pudo actualizar" "No se cambió nada a la fuerza. Pide ayuda en el chat."
    exit 1
fi
S
chmod 755 /usr/local/bin/actualizar-al-prender

cat > /etc/systemd/system/actualizar-al-prender.service <<'S'
[Unit]
Description=Actualizar el sistema al prender
Wants=network-online.target
After=network-online.target

[Service]
Type=oneshot
ExecStart=/usr/bin/systemd-inhibit --what=shutdown:sleep --mode=block --who=Actualizaciones --why="Actualizando el sistema" /usr/local/bin/actualizar-al-prender
S
cat > /etc/systemd/system/actualizar-al-prender.timer <<'S'
[Unit]
Description=Actualizar el sistema un minuto después de prender

[Timer]
OnBootSec=1min

[Install]
WantedBy=timers.target
S
systemctl daemon-reload
# sin --now: la primera vez será al volver a prender
systemctl enable actualizar-al-prender.timer
