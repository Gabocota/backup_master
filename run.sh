#!/bin/bash
source /usr/local/bin/backup_master/.env
/usr/local/bin/backup_master/recolectar.sh
/usr/local/bin/backup_master/target/debug/backup_master
[ "$(date +%H)" = 05 ] && /usr/local/bin/backup_master/respaldo-remoto.sh >> /bak/respaldo-remoto.log 2>&1
