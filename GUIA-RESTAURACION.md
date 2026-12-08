# Guía de restauración del servidor gu01

Última revisión: 2026-12-07. Esta guía vive en GitHub (`Gabocota/backup_master`) y dentro de
cada respaldo, para que exista aunque el servidor no.

## 0. Lo que debe existir fuera del servidor

| Qué | Dónde |
|---|---|
| Contraseña de restic (sin ella el respaldo de Google Drive es ilegible) | Gestor de contraseñas |
| Cuenta de Google Drive con la carpeta `respaldos-gu01` | Google |
| Acceso a la organización `Grupo-Gomez-Urrea` en GitHub | GitHub |
| Acceso a Cloudflare (DNS de todos los dominios) | Cloudflare |
| Acceso al router (reenvío de puertos a 192.168.1.65) | Oficina |

## 1. ¿Qué tan grave es? Decide el camino

- **Falla solo el SSD, el disco `/bak` está sano:** restaurar desde `/bak` (lo más reciente, máximo 24 horas de pérdida).
- **Se perdió la máquina completa** (robo, incendio, descarga eléctrica, ransomware): restaurar desde Google Drive con restic.

Avisar a quien corresponda: todos los sitios están caídos. El correo entrante de segguros.mx
no se pierde durante unos 5 días: los servidores remitentes reintentan.

## 2. Sistema base

1. Instalar Ubuntu Server en el disco nuevo. Usuario `hermes`. IP fija `192.168.1.65` en el cable (`enp4s0`).
2. Paquetes: `sudo apt install nginx certbot python3-certbot-nginx sqlite3 fail2ban tinyproxy smartmontools git curl xvfb pulseaudio`.
   La lista completa de lo que había instalado está en `recolectado/paquetes-instalados.txt`.
3. Node 22 (estaba la versión 22.23.5 en `/usr/bin/node`), desde NodeSource.
4. Chrome (lo usan Daños, Sofía y los bots de WhatsApp): paquete `google-chrome-stable`.
5. Montar el disco de respaldo, si sobrevivió: `/dev/sda` en `/bak` (ver `recolectado/etc/fstab`).

## 3. Recuperar los datos

**Desde `/bak`:** cada ruta tiene hasta 7 copias con el nombre `_bakAAAA-MM-DD_HH_MM_SS`; usar la más reciente.
La configuración y los secretos están en `/bak/backup_master/recolectado/_bak…/`.

**Desde Google Drive:**

```bash
# instalar restic y rclone (binarios oficiales), luego autorizar Drive:
rclone config create gdrive drive scope=drive.file
export RESTIC_REPOSITORY=rclone:gdrive:respaldos-gu01
restic snapshots                    # pide la contraseña del gestor
restic restore latest --target /    # deja todo en /bak tal como estaba
```

## 4. Configuración del sistema (desde `recolectado/`)

1. `etc/nginx` → `/etc/nginx`; `etc/letsencrypt` → `/etc/letsencrypt` (si falta, `sudo certbot --nginx` por dominio).
2. `etc/systemd/system/*.service` → `/etc/systemd/system/`, luego `sudo systemctl daemon-reload`.
   Servicios propios: `sysc`, `login`, `ddns`, `watchdog`, `stalwart`, `hik-wifi`, `danios-xvfb`, `danios-pulseaudio`.
3. `etc/stalwart` → `/etc/stalwart`; binario de Stalwart en `/usr/local/bin/stalwart` (descargar la misma versión);
   datos del correo desde `/bak/stalwart/` hacia `/var/lib/stalwart` (ver `etc/stalwart/backup.sh`).
4. Cron: `crontab-hermes.txt` y `crontab-root.txt`; `etc/cron.d/`.
5. `etc/fail2ban/jail.local`, `etc/tinyproxy`.

## 5. Aplicaciones

Para cada aplicación de `/usr/local/bin` (la lista y su comando de arranque están en `recolectado/sysc-apps.db`):

```bash
git clone https://github.com/Grupo-Gomez-Urrea/<repositorio>.git /usr/local/bin/<carpeta>
cp recolectado/usr/local/bin/<carpeta>/.env /usr/local/bin/<carpeta>/
cp -a /bak/<carpeta>/<datos>/_bak<más reciente>/. /usr/local/bin/<carpeta>/<datos>/
cd /usr/local/bin/<carpeta> && npm ci && npm run build
```

Si existe una rama `respaldo-servidor-AAAA-MM-DD` más nueva que la rama principal, contiene el
trabajo que estaba en el servidor sin publicar: revisarla.

Las sesiones de WhatsApp y los perfiles de Chrome no se respaldan: se vuelve a escanear el QR.

## 6. Orden de arranque

1. `login` (puertos 1234 y 5678): todas las herramientas internas dependen de él.
2. `stalwart` (correo).
3. `sysc` (puerto 3004): arranca y vigila las demás aplicaciones de su lista.
4. `nginx`, después `ddns` (actualiza la IP en Cloudflare), `watchdog`, `hik-wifi`, `danios-xvfb`, `danios-pulseaudio`.
5. Router: reenviar 80, 443, 25, 465, 587 y 993 a 192.168.1.65.

## 7. Verificación

- `curl -I https://segguros.mx`, `https://g.gomezurrea.com`, `https://login.gomezurrea.com`, `https://tl-medik360.com`.
- Enviar y recibir un correo de prueba en segguros.mx.
- Revisar la consola de cada aplicación en sysc (`https://g.gomezurrea.com/sysc/`).
- Volver a activar el respaldo: `sudo bash /usr/local/bin/backup_master/instalar-como-root.sh`.

## Mantenimiento

- Respaldo diario a las 5:00 (root): `backup_master` → `/bak` (7 copias) → Google Drive (7 diarias, 4 semanales, 6 mensuales).
- Bitácora del respaldo remoto: `/bak/respaldo-remoto.log`. Alertas de disco: `/bak/ALERTA-DISCO.txt`.
- Rutas que se respaldan: `settings.json` (no está en git; su copia va dentro de `recolectado`).
- Simulacro de restauración en otra máquina: cada tres meses.
