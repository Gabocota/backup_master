#!/bin/bash
source /usr/local/bin/backup_master/.env
/usr/local/bin/backup_master/recolectar.sh
/usr/local/bin/backup_master/target/debug/backup_master
