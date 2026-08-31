use dotenvy::dotenv;
use serde_json::Value;
use std::fs::{self, create_dir_all};
use rusqlite::{params, Connection, Result};
use std::time::{SystemTime, UNIX_EPOCH};
use std::path::Path;
use chrono::{Local};
use walkdir::WalkDir;

const MAX_COPIES: usize = 2;

fn track_and_prune(db: &Connection, target: &str, path: &str, created_at: i64) -> Result<(), Box<dyn std::error::Error>> {
    db.execute(
        "INSERT INTO backups (target, path, created_at) VALUES (?1, ?2, ?3)",
        params![target, path, created_at],
    )?;

    let mut stmt = db.prepare(
        "SELECT path FROM backups WHERE target = ?1 ORDER BY created_at ASC",
    )?;
    let paths: Vec<String> = stmt
        .query_map(params![target], |row| row.get(0))?
        .filter_map(|r| r.ok())
        .collect();

    if paths.len() > MAX_COPIES {
        let to_delete = &paths[..paths.len() - MAX_COPIES];
        for old_path in to_delete {
            let p = Path::new(old_path);
            let removed = if p.is_dir() {
                fs::remove_dir_all(p)
            } else if p.is_file() {
                fs::remove_file(p)
            } else {
                Ok(())
            };
            // Si la poda falla (por ejemplo, por permisos), se conserva la fila
            // para reintentar en la siguiente corrida y no se aborta el respaldo.
            match removed {
                Ok(()) => {
                    db.execute("DELETE FROM backups WHERE path = ?1", params![old_path])?;
                    println!("PRUNED old backup: {}", old_path);
                }
                Err(e) => eprintln!("ERROR podando {}: {}", old_path, e),
            }
        }
    }

    Ok(())
}

fn copy(src: &str, targ: &str) -> Result<(), Box<dyn std::error::Error>> {
    let source = Path::new(src);
    let destination = Path::new(targ);

    if !source.exists() {
        return Err(format!("Source {} does not exist", src).into());
    }

    if source.is_file() {
        if let Some(parent) = destination.parent() {
            create_dir_all(parent).map_err(|e| {
                format!("Failed to create parent directory {:?}: {}", parent, e)
            })?;
        }
        fs::copy(&source, &destination).map_err(|e| {
            format!("Failed to copy file {} to {}: {}", src, targ, e)
        })?;
    } else if source.is_dir() {
        for entry in WalkDir::new(source) {
            let entry = entry.map_err(|e| {
                format!("Failed to walk directory {}: {}", src, e)
            })?;
            let rel_path = entry.path().strip_prefix(source)?;
            let dest_path = destination.join(rel_path);

            if entry.path().is_dir() {
                create_dir_all(&dest_path).map_err(|e| {
                    format!("Failed to create directory {:?}: {}", dest_path, e)
                })?;
            } else if !entry.file_type().is_file() {
                // Sockets, tuberías y enlaces simbólicos de sesiones de Chromium
                // (SingletonSocket, SingletonCookie) no son copiables ni respaldables.
                continue;
            } else {
                if let Some(parent) = dest_path.parent() {
                    create_dir_all(parent).map_err(|e| {
                        format!("Failed to create parent directory {:?}: {}", parent, e)
                    })?;
                }
                fs::copy(entry.path(), &dest_path).map_err(|e| {
                    format!("Failed to copy {:?} to {:?}: {}", entry.path(), dest_path, e)
                })?;
            }
        }
    } else {
        return Err(format!("Source {} is neither a file nor a directory", src).into());
    }
    println!("BACKUP = {} -> {}", src, targ);
    Ok(())
}


fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    let data: String = fs::read_to_string(std::env::var("SETTINGS")?)?;
    let targets: Vec<Value> = serde_json::from_str(&data)?;

    let db = Connection::open(std::env::var("TIMINGS")?)?;

    db.execute(
        "CREATE TABLE IF NOT EXISTS timings (
            target TEXT PRIMARY KEY,
            next INT
        )",
        (),
    )?;

    db.execute(
        "CREATE TABLE IF NOT EXISTS backups (
            target TEXT,
            path TEXT,
            created_at INT
        )",
        (),
    )?;

    let now = Local::now();
    let formatted = now.format("%Y-%m-%d_%H_%M_%S").to_string();

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_millis() as i64;

    for target in targets {
        let source_str = target["source"].as_str().unwrap();
        let orig_target_str = target["target"].as_str().unwrap();

        let new_string = if Path::new(orig_target_str).is_dir() {
            format!("{}_bak{}", orig_target_str, formatted)
        } else {
            let (base, ext) = match orig_target_str.rfind('.') {
                Some(pos) => (&orig_target_str[..pos], &orig_target_str[pos..]),
                None => (orig_target_str, ""),
            };
            format!("{}_bak{}_{}", base, formatted, ext)
        };

        let target_str: &str = &new_string;

        let interval: i64 = target["interval"].as_i64().unwrap();
        
       let next_result: Result<i64> = db.query_row(
            "SELECT next FROM timings WHERE target = ?1",
            params![orig_target_str],
            |row| row.get(0),
        );

        match next_result {
            Ok(next) => {
                if next > now_ms {
                    continue;
                }
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                // Un origen faltante no debe abortar la corrida completa:
                // los objetivos restantes de la lista se quedarían sin respaldo.
                if let Err(e) = copy(source_str, target_str) {
                    eprintln!("ERROR respaldando {}: {}", source_str, e);
                    continue;
                }
                track_and_prune(&db, orig_target_str, target_str, now_ms)?;
                db.execute(
                    "INSERT INTO timings (target, next) VALUES (?1, ?2)",
                    params![orig_target_str, now_ms],
                )?;
                continue;
            }
            Err(e) => return Err(Box::new(e)),
        }

        if let Err(e) = copy(source_str, target_str) {
            eprintln!("ERROR respaldando {}: {}", source_str, e);
            continue;
        }
        track_and_prune(&db, orig_target_str, target_str, now_ms)?;

        db.execute(
            "UPDATE timings SET next = ?1 WHERE target = ?2",
            params![now_ms+interval, orig_target_str],
        )?;

    }

    Ok(())
}
