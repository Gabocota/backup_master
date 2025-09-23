use dotenvy::dotenv;
use serde_json::Value;
use std::fs;
use rusqlite::{params, Connection, Result};
use std::time::{SystemTime, UNIX_EPOCH};
use std::path::Path;
use chrono::{Local};

fn copy(src: &str, targ: &str) -> Result<(), Box<dyn std::error::Error>> {
    let source = Path::new(src);
        let destination = Path::new(targ);

    fs::copy(&source, &destination)?;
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

    let now = Local::now();
    let formatted = now.format("%Y-%m-%d_%H_%M_%S").to_string();

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_millis() as i64;

    for target in targets {
        let source_str = target["source"].as_str().unwrap();
        let orig_target_str = target["target"].as_str().unwrap();
        let (base, ext) = match orig_target_str.rfind('.') {
            Some(pos) => (&orig_target_str[..pos], &orig_target_str[pos..]),
            None => (orig_target_str, ""),
        };
        let new_string = format!("{}_bak{}_{}", base, formatted, ext);
        let target_str: &str =  &new_string;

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
                copy(source_str, target_str)?;
                db.execute(
                    "INSERT INTO timings (target, next) VALUES (?1, ?2)",
                    params![orig_target_str, now_ms],
                )?;
                continue;
            }
            Err(e) => return Err(Box::new(e)),
        }

        copy(source_str, target_str)?;

        db.execute(
            "UPDATE timings SET next = ?1 WHERE target = ?2",
            params![now_ms+interval, orig_target_str],
        )?;

    }

    Ok(())
}
