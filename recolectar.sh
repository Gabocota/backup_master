#!/bin/bash
# Junta en una sola carpeta lo que no vive en ninguna aplicación pero hace falta
# para reconstruir el servidor: secretos (.env), configuración del sistema y cron.
# Corre antes de backup_master; la carpeta "recolectado" está fuera de git.
destino=/usr/local/bin/backup_master/recolectado
rm -rf "$destino"; mkdir -p "$destino"; chmod 700 "$destino"
copiar() { [ -r "$1" ] && cp -a --parents "$1" "$destino" 2>/dev/null; }

find /usr/local/bin /home/hermes/talent_lab -maxdepth 4 -name node_modules -prune -o \
     -type f \( -name '.env' -o -name '*.env' \) -print | while read -r f; do copiar "$f"; done
for f in /usr/local/bin/hik-urrea/{wifi-connect.sh,wifi-up.sh,install-wifi.sh,password.jpg,deviceqr.jpg} \
         /usr/local/bin/hik-urrea/private /usr/local/bin/ggu_bot_stresser/private /usr/local/bin/ddns \
         /etc/nginx /etc/stalwart /etc/cron.d /etc/fstab /etc/fail2ban/jail.local /etc/tinyproxy \
         /etc/letsencrypt /var/spool/cron/crontabs; do copiar "$f"; done
for f in /etc/systemd/system/*.service; do [ -L "$f" ] || copiar "$f"; done
rm -rf "$destino/usr/local/bin/ddns/bin" "$destino/usr/local/bin/ddns/lib"   # entorno virtual de Python, se recrea
for u in root hermes; do crontab -u "$u" -l > "$destino/crontab-$u.txt" 2>/dev/null; done
dpkg --get-selections > "$destino/paquetes-instalados.txt"
snap list > "$destino/snaps-instalados.txt" 2>/dev/null
node --version > "$destino/version-node.txt"
cp /usr/local/bin/sysc/apps.db "$destino/sysc-apps.db"
cp /usr/local/bin/backup_master/settings.json /usr/local/bin/backup_master/GUIA-RESTAURACION.md "$destino/"
