//! Play time as each game's own launcher, emulator or RetroAchievements records
//! it. Everything here is read-only; SlopLauncher's timer stays in `sessions`.
use crate::{err, AppState, Copy, Game};
use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// RetroAchievements allows few requests, so a large library fills in over runs.
const RA_LOOKUPS_PER_RUN: usize = 40;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlayRecord {
    pub copy_id: String,
    /// The copy's source id when read, so a rematched copy drops the old time.
    #[serde(rename = "ref")]
    pub reference: String,
    pub provider: String,
    pub seconds: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ra_id: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Patch {
    pub game_id: String,
    pub records: Vec<PlayRecord>,
}

type Times = HashMap<String, u64>;

/// `None` from a reader means "could not look", which keeps the earlier numbers.
#[derive(Default)]
struct Local {
    galaxy: Option<Times>,
    itch: Option<Times>,
    /// Lower-case content name to (core folder, seconds).
    retroarch: HashMap<String, Vec<(String, u64)>>,
    /// Lower-case RetroArch core file name to the folder its logs go in.
    core_names: HashMap<String, String>,
}

fn read_only(path: &Path) -> Option<Connection> {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()
}

fn pairs(db: &Connection, sql: &str, scale: u64) -> Option<Times> {
    let mut query = db.prepare(sql).ok()?;
    let rows = query
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .ok()?;
    let mut times = Times::new();
    for (key, value) in rows.flatten() {
        let seconds = u64::try_from(value).unwrap_or(0).saturating_mul(scale);
        let entry = times.entry(key).or_insert(0);
        *entry = (*entry).max(seconds);
    }
    Some(times)
}

fn galaxy_times() -> Option<Times> {
    let root = std::env::var_os("ProgramData")?;
    let db = read_only(&PathBuf::from(root).join(r"GOG.com\Galaxy\storage\galaxy-2.0.db"))?;
    pairs(&db, "SELECT releaseKey,minutesInGame FROM GameTimes", 60)
}

fn itch_times() -> Option<Times> {
    let root = std::env::var_os("APPDATA")?;
    let db = read_only(&PathBuf::from(root).join(r"itch\db\butler.db"))?;
    pairs(&db, "SELECT CAST(game_id AS TEXT),SUM(seconds_run) FROM caves GROUP BY game_id", 1)
}

fn config_value(config: &str, key: &str) -> Option<String> {
    config.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == key).then(|| value.trim().trim_matches('"').to_string())
    })
}

/// A retroarch.cfg folder; ":" at the start means the RetroArch folder.
fn config_dir(config: &str, key: &str, root: &Path, fallback: &str) -> PathBuf {
    match config_value(config, key) {
        Some(value) if !value.is_empty() && value != "default" => match value.strip_prefix(':') {
            Some(rest) => root.join(rest.trim_start_matches(['\\', '/'])),
            None => PathBuf::from(value),
        },
        _ => root.join(fallback),
    }
}

/// `H:MM:SS`, as RetroArch writes it.
fn runtime_seconds(text: &str) -> Option<u64> {
    let parts: Vec<u64> = text.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    match parts[..] {
        [h, m, s] if m < 60 && s < 60 && h < 1_000_000 => Some(h * 3600 + m * 60 + s),
        _ => None,
    }
}

fn read_logs(dir: &Path, core: &str, depth: u8, out: &mut HashMap<String, Vec<(String, u64)>>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth > 0 {
                read_logs(&path, &entry.file_name().to_string_lossy().to_lowercase(), depth - 1, out);
            }
            continue;
        }
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lrtl")) {
            continue;
        }
        let Some(seconds) = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|v| runtime_seconds(v["runtime"].as_str()?))
        else {
            continue;
        };
        if let Some(name) = path.file_stem() {
            out.entry(name.to_string_lossy().to_lowercase())
                .or_default()
                .push((core.to_string(), seconds));
        }
    }
}

fn file_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_lowercase()
}

fn stem(path: &str) -> String {
    let name = file_name(path);
    name.rsplit_once('.').map(|(s, _)| s.to_string()).unwrap_or(name)
}

fn retroarch(executables: &[String], local: &mut Local) {
    let mut seen = vec![];
    for exe in executables {
        let Some(root) = Path::new(exe).parent() else { continue };
        if seen.contains(&root) {
            continue;
        }
        seen.push(root);
        let config = std::fs::read_to_string(root.join("retroarch.cfg")).unwrap_or_default();
        let logs = match config_value(&config, "runtime_log_directory") {
            Some(v) if !v.is_empty() && v != "default" => {
                config_dir(&config, "runtime_log_directory", root, "playlists/logs")
            }
            _ => config_dir(&config, "playlist_directory", root, "playlists").join("logs"),
        };
        read_logs(&logs, "", 1, &mut local.retroarch);
        let info = config_dir(&config, "libretro_info_path", root, "info");
        let Ok(entries) = std::fs::read_dir(info) else { continue };
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().to_lowercase();
            let Some(core) = file.strip_suffix(".info") else { continue };
            let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
            if let Some(name) = config_value(&text, "corename") {
                local.core_names.insert(format!("{core}.dll"), name.to_lowercase());
            }
        }
    }
}

/// Time RetroArch recorded for one game file. When two consoles share a file
/// name, only the cores this console is set up with count.
fn retroarch_seconds(local: &Local, path: &str, shared: bool, cores: &[String]) -> u64 {
    let Some(logs) = local.retroarch.get(&stem(path)) else { return 0 };
    let folders: Vec<&String> = cores
        .iter()
        .filter_map(|c| local.core_names.get(&file_name(c)))
        .collect();
    logs.iter()
        .filter(|(folder, _)| !shared || folders.contains(&folder))
        .map(|(_, seconds)| seconds)
        .sum()
}

fn previous<'a>(old: &'a [PlayRecord], copy: &Copy, provider: &str) -> Option<&'a PlayRecord> {
    old.iter()
        .find(|r| r.copy_id == copy.id && r.reference == copy.source_id && r.provider == provider)
}

fn record(copy: &Copy, provider: &str, seconds: u64, ra_id: Option<u32>) -> Option<PlayRecord> {
    (seconds > 0).then(|| PlayRecord {
        copy_id: copy.id.clone(),
        reference: copy.source_id.clone(),
        provider: provider.into(),
        seconds,
        ra_id,
    })
}

/// The new records for one game's copies.
fn gather(
    copies: &[Copy],
    old: &[PlayRecord],
    local: &Local,
    epic: Option<&Times>,
    achievements: &HashMap<String, (u32, u64)>,
    retro: impl Fn(&Copy) -> u64,
) -> Vec<PlayRecord> {
    let mut records = vec![];
    for copy in copies {
        let kept = |provider: &str| previous(old, copy, provider).cloned();
        let id = &copy.source_id;
        match copy.source.as_str() {
            "gog" => records.extend(match &local.galaxy {
                Some(t) => record(copy, "gog", t.get(&format!("gog_{id}")).copied().unwrap_or(0), None),
                None => kept("gog"),
            }),
            "itch" => records.extend(match &local.itch {
                // A game removed from the itch app keeps the time it had.
                Some(t) => match t.get(id) {
                    Some(s) => record(copy, "itch", *s, None),
                    None => kept("itch"),
                },
                None => kept("itch"),
            }),
            // Epic's own service first; Galaxy's copy of it only until that answers.
            "epic" => records.extend(match epic {
                Some(t) => record(copy, "epic", t.get(id).copied().unwrap_or(0), None),
                None => kept("epic").or_else(|| {
                    let seconds = local.galaxy.as_ref()?.get(&format!("epic_{id}"))?;
                    record(copy, "epic", *seconds, None)
                }),
            }),
            "emulated" => {
                records.extend(record(copy, "retroarch", retro(copy), None));
                records.extend(match achievements.get(&copy.id) {
                    Some((ra, seconds)) => record(copy, "retroachievements", *seconds, Some(*ra)),
                    None => kept("retroachievements"),
                });
            }
            _ => {}
        }
    }
    records
}

fn stored(value: &Option<Value>) -> Vec<PlayRecord> {
    value
        .clone()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

fn games(db: &Connection) -> Result<Vec<Game>, String> {
    let mut query = db.prepare("SELECT data FROM games").map_err(err)?;
    let rows = query
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(err)?;
    Ok(rows.flatten().filter_map(|raw| serde_json::from_str(&raw).ok()).collect())
}

/// Saves only the play records, and only for games whose numbers changed. The
/// game is read again so a removal or rematch during the lookups wins.
fn save(db: &mut Connection, found: Vec<(String, Vec<PlayRecord>)>) -> Result<Vec<Patch>, String> {
    let tx = db.transaction().map_err(err)?;
    let mut patches = vec![];
    for (game_id, mut records) in found {
        let Ok(raw) = tx.query_row("SELECT data FROM games WHERE id=?1", [&game_id], |r| r.get::<_, String>(0))
        else {
            continue;
        };
        let Ok(game) = serde_json::from_str::<Game>(&raw) else { continue };
        records.retain(|r| game.copies.iter().any(|c| c.id == r.copy_id && c.source_id == r.reference));
        if records == stored(&game.source_play) {
            continue;
        }
        tx.execute(
            "UPDATE games SET data=json_set(data,'$.sourcePlay',json(?2)) WHERE id=?1",
            params![game_id, json!(records).to_string()],
        )
        .map_err(err)?;
        patches.push(Patch { game_id, records });
    }
    tx.commit().map_err(err)?;
    Ok(patches)
}

#[tauri::command]
pub async fn sync_play_time(state: tauri::State<'_, AppState>) -> Result<Vec<Patch>, String> {
    let (games, settings) = {
        let db = state.db.lock().map_err(err)?;
        (games(&db)?, crate::read_settings(&db)?)
    };
    let profiles = settings.emulators;
    let executables: Vec<String> = profiles
        .iter()
        .filter(|p| p.kind == "retroarch")
        .map(|p| p.executable.clone())
        .collect();
    let local = tauri::async_runtime::spawn_blocking(move || {
        let mut local = Local { galaxy: galaxy_times(), itch: itch_times(), ..Default::default() };
        retroarch(&executables, &mut local);
        local
    })
    .await
    .map_err(err)?;
    let epic = if games.iter().any(|g| g.copies.iter().any(|c| c.source == "epic")) {
        crate::accounts::epic_playtime(&state).await
    } else {
        None
    };

    // Which consoles use each file name.
    let mut consoles: HashMap<String, Vec<&str>> = HashMap::new();
    for e in games.iter().flat_map(|g| &g.copies).filter_map(|c| c.emulation.as_ref()) {
        let list = consoles.entry(stem(&e.game_path)).or_default();
        if !list.contains(&e.platform.as_str()) {
            list.push(&e.platform);
        }
    }
    let retro = |copy: &Copy| -> u64 {
        let Some(e) = copy.emulation.as_ref() else { return 0 };
        let shared = consoles.get(&stem(&e.game_path)).is_some_and(|l| l.len() > 1);
        let mut cores: Vec<String> = profiles
            .iter()
            .filter(|p| p.kind == "retroarch" && (p.id == e.profile_id || p.platform == e.platform))
            .filter_map(|p| p.core_path.clone())
            .collect();
        cores.extend(e.core.clone());
        retroarch_seconds(&local, &e.game_path, shared, &cores)
    };

    // RetroAchievements: linked games, and unlinked ones that were played here.
    let mut wanted = vec![];
    for game in &games {
        for copy in &game.copies {
            let Some(e) = copy.emulation.as_ref() else { continue };
            let linked = e.retro_achievements_game_id.filter(|id| *id > 0);
            if linked.is_some() || game.tracked_play.is_some() || retro(copy) > 0 {
                wanted.push((copy.id.clone(), linked, e.platform.clone(), e.game_path.clone()));
                // Games played here are looked up before the rest of the budget goes.
                if game.tracked_play.is_some() || retro(copy) > 0 {
                    wanted.rotate_right(1);
                }
            }
        }
    }
    let achievements = crate::retroachievements::playtimes(&state, wanted, RA_LOOKUPS_PER_RUN).await;

    let found = games
        .iter()
        .filter_map(|game| {
            let old = stored(&game.source_play);
            let records = gather(&game.copies, &old, &local, epic.as_ref(), &achievements, retro);
            (records != old).then(|| (game.id.clone(), records))
        })
        .collect();
    save(&mut *state.db.lock().map_err(err)?, found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy(source: &str, id: &str) -> Copy {
        serde_json::from_value(json!({"id":format!("{source}:{id}"),"source":source,"sourceId":id,"installed":true})).unwrap()
    }

    #[test]
    fn reads_runtimes_and_keeps_shared_names_to_their_own_cores() {
        assert_eq!(runtime_seconds("1:02:03"), Some(3723));
        assert_eq!(runtime_seconds("0:99:00"), None);
        let dir = std::env::temp_dir().join(format!("slop-lrtl-{}", std::process::id()));
        for (core, time) in [("Mesen", "0:01:00"), ("Gambatte", "0:05:00")] {
            std::fs::create_dir_all(dir.join(core)).unwrap();
            std::fs::write(dir.join(core).join("Tetris.lrtl"), format!(r#"{{"runtime":"{time}"}}"#)).unwrap();
        }
        let mut local = Local::default();
        read_logs(&dir, "", 1, &mut local.retroarch);
        local.core_names.insert("mesen_libretro.dll".into(), "mesen".into());
        let cores = vec![r"C:\RetroArch\cores\mesen_libretro.dll".to_string()];
        assert_eq!(retroarch_seconds(&local, r"D:\nes\Tetris.nes", false, &cores), 360);
        assert_eq!(retroarch_seconds(&local, r"D:\nes\Tetris.nes", true, &cores), 60);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failed_reader_keeps_old_time_and_a_rematch_drops_it() {
        let gog = copy("gog", "1");
        let old = vec![record(&gog, "gog", 600, None).unwrap()];
        let none = HashMap::new();
        let mut local = Local::default();
        let run = |copies: &[Copy], local: &Local| gather(copies, &old, local, None, &none, |_| 0);
        assert_eq!(run(std::slice::from_ref(&gog), &local), old);
        assert!(run(&[copy("gog", "2")], &local).is_empty());
        local.galaxy = Some(Times::from([("gog_1".into(), 1200), ("epic_app".into(), 60)]));
        assert_eq!(run(&[gog], &local)[0].seconds, 1200);
        // Galaxy stands in for Epic only while Epic itself has not answered.
        assert_eq!(run(&[copy("epic", "app")], &local)[0].seconds, 60);
        let epic = Times::from([("app".to_string(), 90)]);
        assert_eq!(gather(&[copy("epic", "app")], &[], &local, Some(&epic), &none, |_| 0)[0].seconds, 90);
    }

    #[test]
    #[ignore = "reads this PC's launcher and RetroArch files"]
    fn live_local_sources_read_only() {
        let mut local = Local { galaxy: galaxy_times(), itch: itch_times(), ..Default::default() };
        retroarch(&[r"C:\RetroArch-Win64\retroarch.exe".to_string()], &mut local);
        let played = |t: &Option<Times>| t.as_ref().map(|t| t.values().filter(|s| **s > 0).count());
        println!("galaxy {:?} itch {:?} retroarch {:?} cores {}", played(&local.galaxy), played(&local.itch), local.retroarch, local.core_names.len());
    }
}
