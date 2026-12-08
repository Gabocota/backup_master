#!/bin/bash
# Copia cifrada de /bak en Google Drive con restic. /bak ya contiene copias
# consistentes de las bases (VACUUM INTO); restic solo sube los bloques nuevos.
# Sin la contraseña de $HOME/.config/restic/contrasena el respaldo es ilegible:
# debe existir también fuera de este servidor (gestor de contraseñas).
set -euo pipefail
export PATH=/usr/local/sbin:/home/hermes/.local/bin:$PATH
export RCLONE_CONFIG=$HOME/.config/rclone/rclone.conf
export RESTIC_REPOSITORY=rclone:gdrive:respaldos-gu01
export RESTIC_PASSWORD_FILE=$HOME/.config/restic/contrasena
export RESTIC_CACHE_DIR=$HOME/.cache/restic

restic cat config >/dev/null 2>&1 || restic init
restic backup --quiet --host gu01 /bak
restic forget --quiet --host gu01 --keep-daily 7 --keep-weekly 4 --keep-monthly 6 --prune
[ "$(date +%u)" = 7 ] && restic check --read-data-subset=5%
echo "Respaldo remoto terminado: $(date '+%F %T')"
