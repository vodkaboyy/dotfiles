#!/bin/sh
# Pone el aspecto del inicio de sesión. Usar con pkexec.
set -e
G=/var/lib/noctalia-greeter
cp -n $G/greeter.toml $G/greeter.toml.antes-arranque || true
cp $G/greeter.toml $G/greeter.toml.nuevo
python3 -I /home/vodkaboy/.local/share/ascii-desk/login/ajusta.py $G/greeter.toml.nuevo
cp /home/vodkaboy/.local/share/ascii-desk/login/fondo-login.png $G/fondo-login.png
chown greeter:greeter $G/greeter.toml.nuevo $G/fondo-login.png; chmod 644 $G/greeter.toml.nuevo $G/fondo-login.png
mv $G/greeter.toml.nuevo $G/greeter.toml
echo "== antes"; cat $G/greeter.toml.antes-arranque; echo "== ahora"; cat $G/greeter.toml; ls -la $G; cat /etc/locale.conf
