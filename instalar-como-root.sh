#!/bin/bash
# Paso 5 del plan de emergencia. Ejecutar una sola vez: sudo bash instalar-como-root.sh
set -euo pipefail
[ "$(id -u)" = 0 ] || { echo "Ejecuta con sudo"; exit 1; }
cd /usr/local/bin/backup_master

# 1. Salud de los discos
apt-get install -y smartmontools
cat > /etc/smartd.conf <<'CONF'
/dev/nvme0n1 -a -W 0,65,75 -m root -M exec /usr/local/bin/backup_master/alerta-disco.sh
/dev/sda -a -o on -S on -s (S/../.././02|L/../../6/03) -W 0,50,60 -m root -M exec /usr/local/bin/backup_master/alerta-disco.sh
CONF
systemctl enable --now smartmontools 2>/dev/null || systemctl enable --now smartd
systemctl restart smartmontools 2>/dev/null || systemctl restart smartd

# 2. Herramientas y credenciales del respaldo remoto, solo de root
install -m755 -o root -g root /home/hermes/.local/bin/restic /home/hermes/.local/bin/rclone /usr/local/sbin/
mkdir -p /root/.config/restic /root/.config/rclone && chmod 700 /root/.config/restic /root/.config/rclone
[ -f /home/hermes/.config/restic/contrasena ] && mv /home/hermes/.config/restic/contrasena /root/.config/restic/contrasena
[ -f /home/hermes/.config/rclone/rclone.conf ] && mv /home/hermes/.config/rclone/rclone.conf /root/.config/rclone/rclone.conf
chmod 600 /root/.config/restic/contrasena /root/.config/rclone/rclone.conf 2>/dev/null || true
chown -R root:root /root/.config

# 3. El programa de respaldo y /bak pasan a root: hermes puede leer, no modificar ni borrar
chown -R root:root /usr/local/bin/backup_master /bak
chmod 755 /bak
chmod 700 /usr/local/bin/backup_master/.env /usr/local/bin/backup_master/recolectar.sh \
          /usr/local/bin/backup_master/respaldo-remoto.sh /usr/local/bin/backup_master/run.sh
chmod 755 /usr/local/bin/backup_master/alerta-disco.sh

# 4. root ya ejecuta run.sh cada hora desde su crontab; se quita la copia duplicada de hermes
crontab -u hermes -l | grep -v 'backup_master/run.sh' | crontab -u hermes -
crontab -l | grep -q 'backup_master/run.sh' || echo "AVISO: el crontab de root no ejecuta run.sh; agrégalo con crontab -e"

smartctl -H /dev/nvme0n1 | tail -2
smartctl -A /dev/nvme0n1 | grep -E 'Percentage Used|Media and Data|Available Spare:'
smartctl -H /dev/sda | tail -2
echo "Listo. Prueba de alerta: sudo SMARTD_DEVICE=prueba SMARTD_MESSAGE=prueba /usr/local/bin/backup_master/alerta-disco.sh"
