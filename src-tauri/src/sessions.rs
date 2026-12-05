//! Times play sessions by watching for processes that run from a launched game's
//! own folder. Store clients that start games elsewhere are simply not timed.
use crate::{err, now, AppState, Game};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

const POLL: Duration = Duration::from_secs(5);
const START_WINDOW: Duration = Duration::from_secs(240);
const SAVE_EVERY: u64 = 60;
static ACTIVE: Mutex<Option<HashSet<String>>> = Mutex::new(None);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    game_id: String,
    running: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tracked_play: Option<Value>,
}

/// What to watch: a whole game folder, or one executable (a shared emulator).
pub enum Target {
    Folder(PathBuf),
    File(PathBuf),
}

fn normal(path: &Path) -> String {
    let text = path.to_string_lossy().replace('/', "\\");
    // Saved paths may carry the verbatim prefix; process paths never do.
    text.strip_prefix(r"\\?\")
        .unwrap_or(&text)
        .trim_end_matches('\\')
        .to_lowercase()
}

impl Target {
    pub fn matches(&self, process: &Path) -> bool {
        let process = normal(process);
        match self {
            Target::File(file) => process == normal(file),
            Target::Folder(folder) => process.starts_with(&format!("{}\\", normal(folder))),
        }
    }
}

/// Drive roots and shallow system folders would match unrelated programs.
pub fn folder_target(path: &Path) -> Option<Target> {
    let text = normal(path);
    let parts = text.split('\\').filter(|p| !p.is_empty()).count();
    let broad = ["\\windows", "\\program files", "\\program files (x86)", "\\desktop", "\\downloads", "\\system32", "\\steamapps\\common"]
        .iter()
        .any(|suffix| text.ends_with(suffix));
    (parts >= 2 && !broad).then(|| Target::Folder(path.to_path_buf()))
}

pub fn target(game: &Game, copy_id: &str, db: &rusqlite::Connection) -> Option<Target> {
    let copy = game.copies.iter().find(|c| c.id == copy_id && c.installed)?;
    if copy.source == "emulated" {
        return crate::emulation::executable(copy, db).map(Target::File);
    }
    if let Some(folder) = copy.install_path.as_deref().filter(|p| Path::new(p).is_dir()) {
        return folder_target(Path::new(folder));
    }
    folder_target(Path::new(copy.executable.as_deref()?).parent()?)
}

#[cfg(windows)]
fn running(target: &Target) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::{Diagnostics::ToolHelp::*, Threading::*},
    };
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let own = std::process::id();
        let mut found = false;
        let mut more = Process32FirstW(snapshot, &mut entry);
        let mut buffer = vec![0u16; 32768];
        while more != 0 && !found {
            if entry.th32ProcessID != own {
                let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                if !process.is_null() {
                    let mut length = buffer.len() as u32;
                    if QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length) != 0 {
                        let path = PathBuf::from(String::from_utf16_lossy(&buffer[..length as usize]));
                        found = target.matches(&path);
                    }
                    CloseHandle(process);
                }
            }
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
        found
    }
}
#[cfg(not(windows))]
fn running(_: &Target) -> bool {
    false
}

/// Seconds played per game per local day, for the stats page.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayDay {
    pub game_id: String,
    pub day: String,
    pub seconds: u64,
}

pub fn setup_schema(db: &rusqlite::Connection) -> Result<(), String> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS play_log(game_id TEXT NOT NULL, day TEXT NOT NULL, seconds INTEGER NOT NULL, PRIMARY KEY(game_id,day));")
        .map_err(err)
}

pub fn log(db: &rusqlite::Connection) -> Result<Vec<PlayDay>, String> {
    let mut query = db
        .prepare("SELECT game_id,day,seconds FROM play_log ORDER BY day")
        .map_err(err)?;
    let rows = query
        .query_map([], |r| {
            Ok(PlayDay {
                game_id: r.get(0)?,
                day: r.get(1)?,
                seconds: r.get::<_, i64>(2)?.max(0) as u64,
            })
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    Ok(rows)
}

#[tauri::command]
pub fn play_log(state: tauri::State<'_, AppState>) -> Result<Vec<PlayDay>, String> {
    log(&*state.db.lock().map_err(err)?)
}

/// Adds time to the saved game without rewriting anything else about it.
pub fn add_time(db: &rusqlite::Connection, game_id: &str, seconds: u64, new_session: bool) -> Result<Option<Value>, String> {
    let raw = db.query_row(
        "SELECT json_extract(data,'$.trackedPlay') FROM games WHERE id=?1",
        [game_id],
        |r| r.get::<_, Option<String>>(0),
    );
    let old: Value = match raw {
        Ok(text) => text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null),
        Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None),
        Err(e) => return Err(err(e)),
    };
    let next = json!({
        "totalSeconds": old["totalSeconds"].as_u64().unwrap_or(0).saturating_add(seconds),
        "sessionCount": old["sessionCount"].as_u64().unwrap_or(0) + u64::from(new_session),
        "lastSessionAt": now(),
    });
    db.execute(
        "UPDATE games SET data=json_set(data,'$.trackedPlay',json(?2)) WHERE id=?1",
        rusqlite::params![game_id, next.to_string()],
    )
    .map_err(err)?;
    if seconds > 0 {
        db.execute(
            "INSERT INTO play_log(game_id,day,seconds)VALUES(?1,date('now','localtime'),?2) ON CONFLICT(game_id,day) DO UPDATE SET seconds=seconds+excluded.seconds",
            rusqlite::params![game_id, seconds as i64],
        )
        .map_err(err)?;
    }
    Ok(Some(next))
}

fn save(app: &AppHandle, game_id: &str, seconds: u64, new_session: bool) -> Option<Value> {
    let state = app.state::<AppState>();
    let db = state.db.lock().ok()?;
    add_time(&db, game_id, seconds, new_session).ok().flatten()
}

fn emit(app: &AppHandle, game_id: &str, running: bool, tracked_play: Option<Value>) {
    let _ = app.emit_to("main", "play-session", Session { game_id: game_id.into(), running, tracked_play });
}

pub fn watch(app: AppHandle, game_id: String, target: Target) {
    if !ACTIVE.lock().map(|mut a| a.get_or_insert_with(HashSet::new).insert(game_id.clone())).unwrap_or(false) {
        return;
    }
    std::thread::spawn(move || {
        let asked = Instant::now();
        let mut found = running(&target);
        while !found && asked.elapsed() < START_WINDOW {
            std::thread::sleep(POLL);
            found = running(&target);
        }
        if found {
            emit(&app, &game_id, true, save(&app, &game_id, 0, true));
            let mut counted = Instant::now();
            let mut misses = 0;
            // A few misses allow a game to hand over from its own launcher.
            while misses < 3 {
                std::thread::sleep(POLL);
                if running(&target) {
                    misses = 0;
                    let seconds = counted.elapsed().as_secs();
                    if seconds >= SAVE_EVERY {
                        // A long gap means the PC slept; do not count it as play.
                        let seconds = if seconds > SAVE_EVERY * 3 { 0 } else { seconds };
                        emit(&app, &game_id, true, save(&app, &game_id, seconds, false));
                        counted = Instant::now();
                    }
                } else {
                    misses += 1;
                }
            }
            let seconds = counted.elapsed().as_secs().saturating_sub(misses * POLL.as_secs()).min(SAVE_EVERY * 3);
            emit(&app, &game_id, false, save(&app, &game_id, seconds, false));
        } else {
            emit(&app, &game_id, false, None);
        }
        if let Ok(mut active) = ACTIVE.lock() {
            if let Some(set) = active.as_mut() {
                set.remove(&game_id);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_only_programs_inside_the_game_folder() {
        let target = folder_target(Path::new(r"D:\Games\Trash Tycoon")).unwrap();
        assert!(target.matches(Path::new(r"d:\games\trash tycoon\bin\game.exe")));
        assert!(!target.matches(Path::new(r"D:\Games\Trash Tycoon 2\game.exe")));
        assert!(folder_target(Path::new(r"\\?\D:\Games\Trash Tycoon"))
            .unwrap()
            .matches(Path::new(r"D:\Games\Trash Tycoon\game.exe")));
        assert!(folder_target(Path::new(r"\\?\C:\")).is_none());
        assert!(folder_target(Path::new(r"C:\")).is_none());
        assert!(folder_target(Path::new(r"C:\Program Files")).is_none());
        assert!(folder_target(Path::new(r"C:\Users\x\Downloads")).is_none());
    }

    #[test]
    fn time_accumulates_without_touching_other_fields() {
        let db = crate::db_open(Path::new(":memory:")).unwrap();
        db.execute("INSERT INTO games(id,data)VALUES('g','{\"notes\":\"keep\"}')", []).unwrap();
        add_time(&db, "g", 0, true).unwrap();
        let total = add_time(&db, "g", 90, false).unwrap().unwrap();
        assert_eq!(total["totalSeconds"], 90);
        assert_eq!(total["sessionCount"], 1);
        let raw: String = db.query_row("SELECT data FROM games WHERE id='g'", [], |r| r.get(0)).unwrap();
        assert!(raw.contains("keep"));
        let days = log(&db).unwrap();
        assert_eq!((days.len(), days[0].seconds), (1, 90));
        assert!(add_time(&db, "missing", 5, true).unwrap().is_none());
    }
}
