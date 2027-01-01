#!/bin/sh
# Pone en la pantalla de inicio de OnlyOffice el enlace al arte del tema. Se puede repetir. Usar con pkexec.
set -e
command -v snapper >/dev/null && snapper -c root create -d "antes del arte en OnlyOffice" || true
cat > /usr/local/bin/onlyoffice-arte <<'S'
#!/bin/sh
d=/opt/onlyoffice/desktopeditors; f=$d/index.html
[ -f "$f" ] || exit 0
ln -sfn /home/vodkaboy/.local/share/ascii-desk/onlyoffice-inicio.js "$d/tema-inicio.js"
grep -q tema-inicio.js "$f" || printf '\n<script src="tema-inicio.js"></script>\n' >> "$f"
S
chmod 755 /usr/local/bin/onlyoffice-arte
mkdir -p /etc/pacman.d/hooks
cat > /etc/pacman.d/hooks/onlyoffice-arte.hook <<'S'
[Trigger]
Operation = Install
Operation = Upgrade
Type = Package
Target = onlyoffice-bin

[Action]
Description = Vuelve a poner el arte del tema en OnlyOffice
When = PostTransaction
Exec = /usr/local/bin/onlyoffice-arte
S
/usr/local/bin/onlyoffice-arte
