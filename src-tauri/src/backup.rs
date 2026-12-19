//! Library backups: games, notes, collections, preferences and play history as
//! one JSON file. Accounts and API keys are never included.
use crate::{err, now, read_library, store_library, AppState, Library};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashSet, path::Path};
use tauri::Manager;

const APP: &str = "SlopLauncher";
const MAX_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Backup {
    app: String,
    format: u32,
    created_at: u64,
    library: Library,
    #[serde(default)]
    play_log: Vec<crate::sessions::PlayDay>,
}

fn write(db: &Connection, path: &Path) -> Result<usize, String> {
    let backup = Backup {
        app: APP.into(),
        format: 1,
        created_at: now(),
        library: read_library(db)?,
        play_log: crate::sessions::log(db)?,
    };
    let count = backup.library.games.len();
    let partial = path.with_extension("partial");
    std::fs::write(&partial, serde_json::to_vec(&backup).map_err(err)?).map_err(err)?;
    std::fs::rename(&partial, path).map_err(err)?;
    Ok(count)
}

fn parse(bytes: &[u8]) -> Result<Backup, String> {
    let backup: Backup = serde_json::from_slice(bytes)
        .map_err(|_| "That file is not a SlopLauncher backup, or it is damaged.")?;
    if backup.app != APP || backup.format != 1 {
        return Err("That backup was made by a version this app cannot read.".into());
    }
    Ok(backup)
}

/// The backup wins for every game it holds; games added since are kept.
fn apply(db: &mut Connection, mut backup: Backup) -> Result<usize, String> {
    let count = backup.library.games.len();
    let held: HashSet<String> = backup.library.games.iter().map(|g| g.id.clone()).collect();
    let tracked: Vec<(String, Value)> = backup
        .library
        .games
        .iter()
        .filter_map(|g| g.tracked_play.clone().map(|t| (g.id.clone(), t)))
        .collect();
    backup.library.games.extend(
        read_library(db)?
            .games
            .into_iter()
            .filter(|g| !held.contains(&g.id)),
    );
    store_library(&backup.library, db)?;
    for (id, play) in tracked {
        db.execute(
            "UPDATE games SET data=json_set(data,'$.trackedPlay',json(?2)) WHERE id=?1 AND COALESCE(json_extract(data,'$.trackedPlay.totalSeconds'),0)<?3",
            params![id, play.to_string(), play["totalSeconds"].as_u64().unwrap_or(0) as i64],
        )
        .map_err(err)?;
    }
    for day in backup.play_log {
        db.execute(
            "INSERT INTO play_log(game_id,day,seconds)VALUES(?1,?2,?3) ON CONFLICT(game_id,day) DO UPDATE SET seconds=MAX(seconds,excluded.seconds)",
            params![day.game_id, day.day, day.seconds as i64],
        )
        .map_err(err)?;
    }
    Ok(count)
}

/// A library that cannot be read is renamed, never deleted, and a fresh one
/// takes its place so the backup has somewhere to go.
fn set_aside(db: &mut Connection, dir: &Path, stamp: u64) -> Result<(), String> {
    let path = dir.join("library.sqlite3");
    // The damaged file has to be closed before Windows lets it move.
    *db = Connection::open_in_memory().map_err(err)?;
    let moved = ["", "-wal", "-shm"].iter().try_for_each(|suffix| {
        let from = dir.join(format!("library.sqlite3{suffix}"));
        if !from.exists() {
            return Ok(());
        }
        std::fs::rename(&from, dir.join(format!("library-damaged-{stamp}.sqlite3{suffix}")))
            .map_err(err)
    });
    *db = crate::db_open(&path)?;
    moved
}

#[tauri::command]
pub async fn export_backup(app: tauri::AppHandle) -> Result<Option<usize>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Save a library backup")
            .add_filter("SlopLauncher backup", &["json"])
            .set_file_name("SlopLauncher-backup.json")
            .save_file()
        else {
            return Ok(None);
        };
        let state = app.state::<AppState>();
        let db = state.db.lock().map_err(err)?;
        write(&db, &path).map(Some)
    })
    .await
    .map_err(err)?
}

#[tauri::command]
pub async fn restore_backup(app: tauri::AppHandle) -> Result<Option<usize>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Restore a library backup")
            .add_filter("SlopLauncher backup", &["json"])
            .pick_file()
        else {
            return Ok(None);
        };
        if std::fs::metadata(&path).map_err(err)?.len() > MAX_BYTES {
            return Err("That file is too large to be a library backup.".into());
        }
        let backup = parse(&std::fs::read(&path).map_err(err)?)?;
        let folder = app.path().app_data_dir().map_err(err)?.join("backups");
        std::fs::create_dir_all(&folder).map_err(err)?;
        let state = app.state::<AppState>();
        let mut db = state.db.lock().map_err(err)?;
        if read_library(&db).is_ok() {
            // A copy of what is about to change, in case the wrong file was picked.
            write(&db, &folder.join(format!("before-restore-{}.json", now())))?;
        } else {
            let dir = app.path().app_data_dir().map_err(err)?;
            set_aside(&mut db, &dir, now())?;
        }
        apply(&mut db, backup).map(Some)
    })
    .await
    .map_err(err)?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str, notes: &str, seconds: u64) -> crate::Game {
        serde_json::from_value(serde_json::json!({"id":id,"title":id,"copies":[],"genres":[],"screenshots":[],"favorite":false,"status":"unplayed","notes":notes,"addedAt":1,"userRating":4,"trackedPlay":{"totalSeconds":seconds,"sessionCount":1,"lastSessionAt":1}})).unwrap()
    }

    #[test]
    fn an_unreadable_library_is_set_aside_not_deleted() {
        let dir = std::env::temp_dir().join(format!("slop-recover-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("library.sqlite3");
        let mut db = crate::db_open(&path).unwrap();
        db.execute("INSERT INTO games(id,data)VALUES('bad','not json')", []).unwrap();
        assert!(read_library(&db).is_err());
        set_aside(&mut db, &dir, 7).unwrap();
        assert!(read_library(&db).unwrap().games.is_empty());
        assert!(dir.join("library-damaged-7.sqlite3").exists());
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn restore_brings_back_notes_and_time_and_keeps_newer_games() {
        let mut db = crate::db_open(Path::new(":memory:")).unwrap();
        let mut library = read_library(&db).unwrap();
        library.games = vec![game("old", "from backup", 600)];
        let backup = Backup {
            app: APP.into(),
            format: 1,
            created_at: 1,
            library,
            play_log: vec![crate::sessions::PlayDay { game_id: "old".into(), day: "2026-01-02".into(), seconds: 600 }],
        };
        let bytes = serde_json::to_vec(&backup).unwrap();
        let mut now = read_library(&db).unwrap();
        now.games = vec![game("old", "changed", 0), game("added-later", "keep", 0)];
        store_library(&now, &mut db).unwrap();
        assert_eq!(apply(&mut db, parse(&bytes).unwrap()).unwrap(), 1);
        let restored = read_library(&db).unwrap().games;
        assert_eq!(restored.len(), 2);
        let old = restored.iter().find(|g| g.id == "old").unwrap();
        assert_eq!(old.notes, "from backup");
        assert_eq!(old.user_rating, Some(4));
        assert_eq!(old.tracked_play.as_ref().unwrap()["totalSeconds"], 600);
        assert_eq!(crate::sessions::log(&db).unwrap().len(), 1);
        assert!(parse(b"{}").is_err());
    }
}
