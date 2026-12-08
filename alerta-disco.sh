#!/bin/bash
# smartd llama a este script cuando un disco reporta un problema de salud.
mensaje="$(date '+%F %T') ALERTA DE DISCO en $(hostname): ${SMARTD_DEVICE:-?} - ${SMARTD_MESSAGE:-sin detalle}"
echo "$mensaje" >> /bak/ALERTA-DISCO.txt
logger -p daemon.crit -t alerta-disco "$mensaje"
wall "$mensaje" 2>/dev/null
correo_alerta=""   # Dirección que recibe el aviso; vacío = solo registro y archivo.
[ -n "$correo_alerta" ] && printf 'Subject: %s\n\n%s\n\n%s\n' "Alerta de disco en $(hostname)" "$mensaje" "${SMARTD_FULLMESSAGE:-}" \
  | curl -s --url smtp://127.0.0.1:25 --mail-from "alertas@segguros.mx" --mail-rcpt "$correo_alerta" -T -
exit 0
