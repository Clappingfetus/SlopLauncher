//! LaunchBox Games Database. It has no web lookup; it publishes one daily
//! archive, which the person chooses to download. The parts used here are kept
//! in a small local database, so lookups work offline and send nothing.
use crate::Game;
use rusqlite::{params, Connection, OpenFlags};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::{BufReader, Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        OnceLock, RwLock,
    },
    time::Duration,
};

const ARCHIVE: &str = "https://gamesdb.launchbox-app.com/Metadata.zip";
const MAX_ARCHIVE: u64 = 600 * 1024 * 1024;
static DATABASE: OnceLock<PathBuf> = OnceLock::new();
/// Readers share it; replacing or removing the database takes it alone.
static FILE: RwLock<()> = RwLock::new(());
static BUSY: AtomicBool = AtomicBool::new(false);

pub fn init(directory: &Path) {
    let _ = DATABASE.set(directory.join("launchbox.sqlite3"));
}
fn path() -> Option<&'static PathBuf> {
    DATABASE.get()
}
pub fn installed() -> bool {
    path().is_some_and(|p| p.is_file())
}

fn platform_names(platform: &str) -> &'static [&'static str] {
    match platform {
        "nes" => &["Nintendo Entertainment System"],
        "snes" => &["Super Nintendo Entertainment System"],
        "n64" => &["Nintendo 64"],
        "gb" => &["Nintendo Game Boy"],
        "gbc" => &["Nintendo Game Boy Color"],
        "gba" => &["Nintendo Game Boy Advance"],
        "nds" => &["Nintendo DS"],
        "n3ds" => &["Nintendo 3DS"],
        "wii" => &["Nintendo Wii"],
        "wiiu" => &["Nintendo Wii U"],
        "gamecube" => &["Nintendo GameCube"],
        "switch" => &["Nintendo Switch"],
        "genesis" => &["Sega Genesis"],
        "mastersystem" => &["Sega Master System"],
        "gamegear" => &["Sega Game Gear"],
        "segacd" => &["Sega CD"],
        "sega32x" => &["Sega 32X"],
        "saturn" => &["Sega Saturn"],
        "dreamcast" => &["Sega Dreamcast"],
        "ps1" => &["Sony Playstation"],
        "ps2" => &["Sony Playstation 2"],
        "ps3" => &["Sony Playstation 3"],
        "ps4" => &["Sony Playstation 4"],
        "psp" => &["Sony PSP"],
        "xbox" => &["Microsoft Xbox"],
        "xbox360" => &["Microsoft Xbox 360"],
        "atari2600" => &["Atari 2600"],
        "atari7800" => &["Atari 7800"],
        "lynx" => &["Atari Lynx"],
        "jaguar" => &["Atari Jaguar"],
        "pcengine" => &["NEC TurboGrafx-16"],
        "neogeo" => &["SNK Neo Geo AES", "SNK Neo Geo MVS"],
        "ngp" => &["SNK Neo Geo Pocket Color", "SNK Neo Geo Pocket"],
        "arcade" => &["Arcade"],
        "3do" => &["3DO Interactive Multiplayer"],
        "wonderswan" => &["WonderSwan Color", "WonderSwan"],
        "virtualboy" => &["Nintendo Virtual Boy"],
        "colecovision" => &["ColecoVision"],
        "intellivision" => &["Mattel Intellivision"],
        "msx" => &["Microsoft MSX", "Microsoft MSX2"],
        "c64" => &["Commodore 64"],
        "amiga" => &["Commodore Amiga"],
        _ => &[],
    }
}
const IMAGE_TYPES: &[&str] = &[
    "Box - Front",
    "Box - Front - Reconstructed",
    "Fanart - Box - Front",
    "Fanart - Background",
    "Screenshot - Gameplay",
];

/// The text children of each top-level record.
fn records(xml: impl Read, mut each: impl FnMut(&str, &HashMap<String, String>) -> Result<(), String>) -> Result<(), String> {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_reader(BufReader::with_capacity(1 << 16, xml));
    let (mut buffer, mut depth) = (Vec::new(), 0u32);
    let (mut record, mut field, mut text) = (String::new(), String::new(), String::new());
    let mut fields = HashMap::new();
    let unreadable = || "The LaunchBox database could not be read.".to_string();
    loop {
        match reader.read_event_into(&mut buffer).map_err(|_| unreadable())? {
            Event::Start(e) => {
                depth += 1;
                let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                match depth {
                    2 => record = name,
                    3 => field = name,
                    _ => {}
                }
                text.clear();
            }
            Event::Text(t) if depth == 3 => text.push_str(&t.unescape().map_err(|_| unreadable())?),
            Event::CData(t) if depth == 3 => text.push_str(&String::from_utf8_lossy(&t)),
            Event::End(_) => {
                match depth {
                    3 if !text.trim().is_empty() => {
                        fields.insert(std::mem::take(&mut field), text.trim().to_string());
                    }
                    2 => {
                        each(&record, &fields)?;
                        fields.clear();
                    }
                    _ => {}
                }
                text.clear();
                depth = depth.saturating_sub(1);
            }
            Event::Eof => return Ok(()),
            _ => {}
        }
        buffer.clear();
    }
}

/// Writes a new database from the archive's XML; returns how many games it holds.
fn build(xml: impl Read, database: &Path) -> Result<u64, String> {
    let failed = |_| "The LaunchBox database could not be saved.".to_string();
    let _ = std::fs::remove_file(database);
    let mut db = Connection::open(database).map_err(failed)?;
    db.execute_batch(
        "CREATE TABLE game(id INTEGER PRIMARY KEY,platform TEXT,name TEXT,data TEXT);
         CREATE TABLE title(platform TEXT,key TEXT,id INTEGER);
         CREATE TABLE alias(id INTEGER,name TEXT);
         CREATE TABLE image(id INTEGER,type TEXT,region TEXT,file TEXT);",
    )
    .map_err(failed)?;
    let wanted: std::collections::HashSet<String> = ALL.iter().flat_map(|p| platform_names(p)).map(|n| n.to_lowercase()).collect();
    let tx = db.transaction().map_err(failed)?;
    records(xml, |record, f| {
        let get = |name: &str| f.get(name).map(String::as_str);
        let Some(id) = get("DatabaseID").and_then(|v| v.parse::<i64>().ok()) else {
            return Ok(());
        };
        let saved = match record {
            "Game" => {
                let (Some(name), Some(platform)) = (get("Name"), get("Platform").map(str::to_lowercase)) else {
                    return Ok(());
                };
                if !wanted.contains(&platform) {
                    return Ok(());
                }
                let data = json!({
                    "summary": get("Overview"), "developer": get("Developer"), "publisher": get("Publisher"),
                    "genres": get("Genres").map(|g| g.split(';').map(str::trim).filter(|g| !g.is_empty()).collect::<Vec<_>>()),
                    "released": get("ReleaseDate"), "year": get("ReleaseYear").and_then(|y| y.parse::<u32>().ok()),
                    "score": get("CommunityRating").and_then(|v| v.parse::<f64>().ok()),
                    "scoreCount": get("CommunityRatingCount").and_then(|v| v.parse::<u64>().ok()),
                });
                tx.prepare_cached("INSERT OR REPLACE INTO game VALUES(?1,?2,?3,?4)")
                    .and_then(|mut s| s.execute(params![id, platform, name, data.to_string()]))
                    .and_then(|_| {
                        tx.prepare_cached("INSERT INTO title VALUES(?1,?2,?3)")?
                            .execute(params![platform, crate::libretro::key(name), id])
                    })
            }
            "GameAlternateName" => match get("AlternateName") {
                Some(name) => tx.prepare_cached("INSERT INTO alias VALUES(?1,?2)").and_then(|mut s| s.execute(params![id, name])),
                None => return Ok(()),
            },
            "GameImage" => match (get("Type"), get("FileName")) {
                (Some(kind), Some(file)) if IMAGE_TYPES.contains(&kind) => tx
                    .prepare_cached("INSERT INTO image VALUES(?1,?2,?3,?4)")
                    .and_then(|mut s| s.execute(params![id, kind, get("Region").unwrap_or(""), file])),
                _ => return Ok(()),
            },
            _ => return Ok(()),
        };
        saved.map(|_| ()).map_err(failed)
    })?;
    // Other names become further titles; rows for other systems are dropped.
    let aliases: Vec<(String, String, i64)> = {
        let mut query = tx
            .prepare("SELECT game.platform,alias.name,game.id FROM alias JOIN game USING(id)")
            .map_err(failed)?;
        let rows = query
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(failed)?;
        rows.collect::<Result<_, _>>().map_err(failed)?
    };
    for (platform, name, id) in aliases {
        tx.prepare_cached("INSERT INTO title VALUES(?1,?2,?3)")
            .and_then(|mut s| s.execute(params![platform, crate::libretro::key(&name), id]))
            .map_err(failed)?;
    }
    tx.execute_batch(
        "DROP TABLE alias;
         DELETE FROM image WHERE id NOT IN (SELECT id FROM game);
         CREATE INDEX title_key ON title(platform,key);
         CREATE INDEX image_game ON image(id);",
    )
    .map_err(failed)?;
    let count: u64 = tx.query_row("SELECT COUNT(*) FROM game", [], |r| r.get::<_, i64>(0)).map_err(failed)? as u64;
    tx.commit().map_err(failed)?;
    if count == 0 {
        return Err("The LaunchBox database held no games for any console.".into());
    }
    Ok(count)
}
const ALL: &[&str] = &[
    "nes", "snes", "n64", "gb", "gbc", "gba", "nds", "n3ds", "wii", "wiiu", "gamecube", "switch",
    "genesis", "mastersystem", "gamegear", "segacd", "sega32x", "saturn", "dreamcast", "ps1", "ps2",
    "ps3", "ps4", "psp", "xbox", "xbox360", "atari2600", "atari7800", "lynx", "jaguar", "pcengine",
    "neogeo", "ngp", "arcade", "3do", "wonderswan", "virtualboy", "colecovision", "intellivision",
    "msx", "c64", "amiga",
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    installed: bool,
    games: u64,
    updated_at: u64,
}
fn open() -> Option<Connection> {
    Connection::open_with_flags(path()?, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()
}
fn status() -> Status {
    let _guard = FILE.read().unwrap_or_else(|e| e.into_inner());
    let games = open()
        .and_then(|db| db.query_row("SELECT COUNT(*) FROM game", [], |r| r.get::<_, i64>(0)).ok())
        .unwrap_or(0) as u64;
    let updated_at = path()
        .and_then(|p| p.metadata().ok())
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64);
    Status { installed: installed(), games, updated_at }
}
#[tauri::command]
pub fn launchbox_status() -> Status {
    status()
}

async fn fetch(target: &Path) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .referer(false)
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(60))
        .user_agent(concat!("SlopLauncher/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| "LaunchBox is unavailable")?;
    let mut response = client
        .get(ARCHIVE)
        .send()
        .await
        .ok()
        .filter(|r| r.status().is_success())
        .ok_or("The LaunchBox database could not be downloaded. Try again later.")?;
    let mut file = std::fs::File::create(target).map_err(|_| "The download could not be saved.")?;
    let mut size = 0u64;
    while let Some(chunk) = response.chunk().await.map_err(|_| "The LaunchBox download was interrupted.")? {
        size += chunk.len() as u64;
        if size > MAX_ARCHIVE {
            return Err("The LaunchBox download is larger than expected.".into());
        }
        file.write_all(&chunk).map_err(|_| "The download could not be saved.")?;
    }
    Ok(())
}
fn unpack(archive: &Path, database: &Path) -> Result<u64, String> {
    let unreadable = |_| "The LaunchBox download could not be opened.".to_string();
    let file = std::fs::File::open(archive).map_err(|_| "The download could not be read.")?;
    let mut zip = zip::ZipArchive::new(file).map_err(unreadable)?;
    let xml = zip.by_name("Metadata.xml").map_err(unreadable)?;
    build(xml, database)
}
async fn update(database: &'static Path) -> Result<(), String> {
    let archive = database.with_extension("zip.part");
    let next = database.with_extension("sqlite3.part");
    let result = async {
        fetch(&archive).await?;
        let (from, to) = (archive.clone(), next.clone());
        tauri::async_runtime::spawn_blocking(move || {
            unpack(&from, &to)?;
            let _guard = FILE.write().unwrap_or_else(|e| e.into_inner());
            std::fs::rename(&to, database).map_err(|_| "The LaunchBox database could not be replaced.".to_string())
        })
        .await
        .map_err(|_| "The LaunchBox database could not be prepared.")?
    }
    .await;
    let _ = std::fs::remove_file(&archive);
    let _ = std::fs::remove_file(&next);
    result
}
/// Downloads the archive (about 110 MB) and rebuilds the local database.
#[tauri::command]
pub async fn download_launchbox() -> Result<Status, String> {
    let database = path().ok_or("LaunchBox storage is unavailable")?;
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err("The LaunchBox database is already downloading.".into());
    }
    let result = update(database).await;
    BUSY.store(false, Ordering::SeqCst);
    result.map(|_| status())
}
#[tauri::command]
pub fn remove_launchbox() -> Result<Status, String> {
    {
        let _guard = FILE.write().unwrap_or_else(|e| e.into_inner());
        if let Some(p) = path().filter(|p| p.is_file()) {
            std::fs::remove_file(p).map_err(|_| "The LaunchBox database could not be removed.")?;
        }
    }
    Ok(status())
}

fn image_url(file: &str) -> Option<String> {
    let mut url = reqwest::Url::parse("https://images.launchbox-app.com/").ok()?;
    let parts: Vec<&str> = file.split(['/', '\\']).collect();
    if parts.iter().any(|p| matches!(*p, "" | "." | "..")) {
        return None;
    }
    url.path_segments_mut().ok()?.pop_if_empty().extend(parts);
    Some(url.into())
}
/// Images of one game, the file's own region first.
fn images(db: &Connection, id: i64, kinds: &[&str], rom: &str) -> Vec<String> {
    let Ok(mut query) = db.prepare_cached("SELECT type,region,file FROM image WHERE id=?1") else {
        return vec![];
    };
    let mut rows: Vec<(String, String, String)> = query
        .query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default();
    let own = ["(USA", "(Europe", "(Japan"].iter().position(|t| rom.contains(t)).map(|i| ["North America", "Europe", "Japan"][i]);
    let region = |r: &str| {
        if Some(r) == own {
            return 0;
        }
        ["North America", "United States", "World", "", "Europe", "Japan"]
            .iter()
            .position(|x| *x == r)
            .map_or(9, |i| i + 1)
    };
    rows.retain(|r| kinds.contains(&r.0.as_str()));
    rows.sort_by_key(|r| (kinds.iter().position(|k| *k == r.0), region(&r.1), r.2.clone()));
    rows.iter().filter_map(|r| image_url(&r.2)).collect()
}
const COVERS: &[&str] = &["Box - Front", "Box - Front - Reconstructed", "Fanart - Box - Front"];

/// One game, or none when nothing or several games fit.
fn matching(db: &Connection, platform: &str, title: &str, rom: &str) -> Option<i64> {
    for wanted in [title, rom].map(crate::libretro::key) {
        if wanted.is_empty() {
            continue;
        }
        let mut found: Vec<(i64, String)> = vec![];
        for name in platform_names(platform) {
            let mut query = db
                .prepare_cached("SELECT DISTINCT game.id,game.name FROM title JOIN game USING(id) WHERE title.platform=?1 AND title.key=?2")
                .ok()?;
            let rows = query.query_map(params![name.to_lowercase(), wanted], |r| Ok((r.get(0)?, r.get(1)?))).ok()?;
            found.extend(rows.flatten());
        }
        if found.len() > 1 {
            found.retain(|(_, name)| name.eq_ignore_ascii_case(title));
        }
        if let [(id, _)] = found[..] {
            return Some(id);
        }
    }
    None
}
fn find(db: &Connection, platform: &str, title: &str, rom: &str) -> Option<Value> {
    let id = matching(db, platform, title, rom)?;
    let (name, data): (String, String) = db
        .query_row("SELECT name,data FROM game WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
        .ok()?;
    let data: Value = serde_json::from_str(&data).ok()?;
    let release = data["released"].as_str().and_then(|d| crate::release_dates::text(d.get(..10)?));
    let screenshots: Vec<String> = images(db, id, &["Screenshot - Gameplay"], rom).into_iter().take(6).collect();
    Some(json!({
        "id": id, "title": name, "url": format!("https://gamesdb.launchbox-app.com/games/dbid/{id}"),
        "summary": data["summary"], "developer": data["developer"], "publisher": data["publisher"],
        "genres": data["genres"], "tags": data["genres"],
        "year": release.map(|r| u64::from(r.year as u32)).or_else(|| data["year"].as_u64()),
        "releasedAt": release.and_then(|r| r.at),
        // Out of five.
        "score": data["score"], "scoreCount": data["scoreCount"],
        "cover": images(db, id, COVERS, rom).first(),
        "hero": images(db, id, &["Fanart - Background"], rom).first(),
        "screenshots": screenshots,
    }))
}

pub(crate) fn lookup(game: &Game) -> Option<Value> {
    let platform = crate::emulation::platform(game)?;
    let rom = game
        .copies
        .iter()
        .find_map(|c| c.emulation.as_ref())
        .and_then(|e| Path::new(&e.game_path).file_stem())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let _guard = FILE.read().unwrap_or_else(|e| e.into_inner());
    find(&open()?, platform, &game.title, &rom)
}

/// Box art (or backgrounds) of games whose title contains the typed words.
pub(crate) fn search(query: &str, platform: &str, cover: bool) -> Vec<(String, String, String)> {
    let _guard = FILE.read().unwrap_or_else(|e| e.into_inner());
    let Some(db) = open() else { return vec![] };
    let wanted = crate::libretro::key(query);
    if wanted.is_empty() {
        return vec![];
    }
    let mut found = vec![];
    for name in platform_names(platform) {
        let Ok(mut statement) = db.prepare(
            "SELECT DISTINCT game.id,game.name FROM title JOIN game USING(id) WHERE title.platform=?1 AND instr(title.key,?2)>0 ORDER BY length(title.key) LIMIT 12",
        ) else {
            break;
        };
        let rows: Vec<(i64, String)> = statement
            .query_map(params![name.to_lowercase(), wanted], |r| Ok((r.get(0)?, r.get(1)?)))
            .map(|rows| rows.flatten().collect())
            .unwrap_or_default();
        let kinds: &[&str] = if cover { COVERS } else { &["Fanart - Background"] };
        for (id, title) in rows {
            for url in images(&db, id, kinds, "").into_iter().take(3) {
                found.push((title.clone(), url, format!("https://gamesdb.launchbox-app.com/games/dbid/{id}")));
            }
        }
    }
    found.truncate(24);
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    const XML: &str = r#"<?xml version="1.0" standalone="yes"?><LaunchBox>
<Game><Name>Sweet Home</Name><ReleaseDate>1989-12-15T00:00:00-08:00</ReleaseDate><Overview>A mansion &amp; a fire.</Overview><DatabaseID>1</DatabaseID><CommunityRating>4.1</CommunityRating><CommunityRatingCount>50</CommunityRatingCount><Platform>Nintendo Entertainment System</Platform><Genres>Horror; Role-Playing</Genres></Game>
<Game><Name>Sweet Home</Name><DatabaseID>2</DatabaseID><Platform>Windows</Platform></Game>
<GameAlternateName><AlternateName>Suito Homu</AlternateName><DatabaseID>1</DatabaseID></GameAlternateName>
<GameImage><DatabaseID>1</DatabaseID><FileName>jp.jpg</FileName><Type>Box - Front</Type><Region>Japan</Region></GameImage>
<GameImage><DatabaseID>1</DatabaseID><FileName>us.jpg</FileName><Type>Box - Front</Type><Region>North America</Region></GameImage>
<GameImage><DatabaseID>1</DatabaseID><FileName>..</FileName><Type>Box - Front</Type></GameImage>
<GameImage><DatabaseID>1</DatabaseID><FileName>back.jpg</FileName><Type>Box - Back</Type></GameImage>
</LaunchBox>"#;
    #[test]
    fn builds_from_the_archive_and_matches_by_console_and_name() {
        let dir = std::env::temp_dir().join(format!("slop-launchbox-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let archive = dir.join("a.zip");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
        zip.start_file("Metadata.xml", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(XML.as_bytes()).unwrap();
        zip.finish().unwrap();
        let database = dir.join("launchbox.sqlite3");
        assert_eq!(unpack(&archive, &database).unwrap(), 1);
        let db = Connection::open(&database).unwrap();
        let found = find(&db, "nes", "Sweet Home", "Sweet Home (Japan) [T-En]").unwrap();
        assert_eq!(found["summary"], "A mansion & a fire.");
        assert_eq!(found["year"], 1989);
        assert_eq!(found["cover"], "https://images.launchbox-app.com/jp.jpg");
        assert_eq!(find(&db, "nes", "x", "Suito Homu (USA)").unwrap()["cover"], "https://images.launchbox-app.com/us.jpg");
        assert!(find(&db, "snes", "Sweet Home", "").is_none());
        assert!(find(&db, "nes", "Sweet", "").is_none());
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    #[ignore = "Needs LAUNCHBOX_ZIP set to a downloaded Metadata.zip"]
    fn real_archive() {
        let archive = PathBuf::from(std::env::var("LAUNCHBOX_ZIP").unwrap());
        let database = archive.with_extension("sqlite3");
        println!("games: {}", unpack(&archive, &database).unwrap());
        let db = Connection::open(&database).unwrap();
        for (platform, title) in [("snes", "Super Metroid"), ("nes", "Sweet Home"), ("ps1", "Castlevania: Symphony of the Night"), ("genesis", "Gunstar Heroes"), ("arcade", "Street Fighter II")] {
            println!("{title}: {}", find(&db, platform, title, "").map(|v| v.to_string()).unwrap_or_else(|| "none".into()));
        }
    }
}
