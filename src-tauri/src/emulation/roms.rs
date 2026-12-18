//! ROM folder scanning: lists only the game files an emulator accepts, then
//! imports the ones the person picks. Nothing is read beyond file names.
use super::{arcade, copy_for, extensions, profile, settings, Profile};
use crate::{AppState, Game};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use tauri::State;

const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: usize = 60_000;
const MAX_GAMES: usize = 20_000;

/// A saved ROM folder; the console decides which emulator profiles can run it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RomFolder {
    pub id: String,
    pub path: String,
    pub platform: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
}
pub fn validate_folders(folders: &[RomFolder]) -> Result<(), String> {
    if folders.len() > 256 {
        return Err("Keep at most 256 ROM folders.".into());
    }
    let mut ids = HashSet::new();
    for f in folders {
        if f.id.is_empty()
            || f.id.len() > 128
            || !ids.insert(&f.id)
            || !Path::new(&f.path).is_absolute()
            || f.path.len() > 32767
            || f.path.contains('\0')
            || !(super::platform_id(&f.platform).is_some() || f.platform == "other")
        {
            return Err("Invalid or duplicate ROM folder.".into());
        }
    }
    Ok(())
}

/// Files that are never games: pictures, documents, data lists, saves, videos and audio.
const NOT_GAMES: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "webp", "ico", "svg", "tga", "tif", "tiff", "txt", "pdf",
    "doc", "docx", "rtf", "md", "nfo", "html", "htm", "xml", "json", "ini", "cfg", "conf", "log",
    "dat", "db", "csv", "sav", "srm", "state", "sta", "mcr", "mcd", "sps", "eep", "fla", "nv",
    "rtc", "bak", "tmp", "mp4", "avi", "mkv", "mov", "wmv", "mpg", "mpeg", "webm", "flv", "m4v",
    "mp3", "wav", "ogg", "flac", "m4a", "url", "lnk", "exe", "bat", "cmd", "msi", "dll", "sh",
    "ps1", "ico", "torrent", "sfv", "md5", "sha1", "crc", "ccd", "sub", "mds",
];
/// Folders that only hold scraped media or manuals.
const MEDIA_DIRS: &[&str] = &[
    "media", "images", "image", "videos", "video", "manuals", "manual", "snaps", "snap",
    "boxart", "covers", "cover", "marquees", "marquee", "screenshots", "downloaded_images",
    "downloaded_media", "thumbnails", "titles", "wheel", "fanart", "gamelists", "saves", "states",
    "savestates", "bios", "cheats", "extras", "extra", "miximages", "3dboxes", "physicalmedia",
];
/// Extra pieces of a disc image that are covered by their .cue, .gdi or .m3u file.
const DISC_PARTS: &[&str] = &["bin", "img", "raw", "wav", "ape", "iso", "chd"];
const DISC_SHEETS: &[&str] = &["cue", "gdi", "m3u"];

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RomFile {
    pub path: String,
    pub title: String,
    pub size: Option<u64>,
    pub in_library: bool,
    /// Region or revision of an arcade set, to tell same-named sets apart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// Every disc of a multi-disc game in play order. Empty for single files.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub discs: Vec<String>,
}
#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Scan {
    pub items: Vec<RomFile>,
    pub truncated: bool,
}

fn ext(p: &Path) -> String {
    p.extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}
/// "Super Mario (USA) [!]_v1.1" becomes "Super Mario v1.1".
pub fn clean_title(stem: &str) -> String {
    let mut out = String::new();
    let mut depth = 0u32;
    for c in stem.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(if c == '_' { ' ' } else { c }),
            _ => {}
        }
    }
    let t = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let t = t.trim_matches(|c: char| c == '-' || c == '.' || c.is_whitespace());
    if t.is_empty() { stem.trim().to_string() } else { t.to_string() }
}
fn accepted(profile: &Profile, platform: &str) -> Vec<String> {
    if !profile.extensions.is_empty() {
        return profile.extensions.iter().map(|e| e.to_ascii_lowercase()).collect();
    }
    extensions(platform).iter().map(|e| e.to_string()).collect()
}
fn is_game_dir(platform: &str, dir: &Path) -> bool {
    match platform {
        "ps3" => ["PS3_GAME/USRDIR/EBOOT.BIN", "USRDIR/EBOOT.BIN", "EBOOT.BIN"]
            .iter()
            .any(|p| dir.join(p).is_file()),
        "ps4" => dir.join("eboot.bin").is_file(),
        "wiiu" => {
            let code = dir.join("code");
            std::fs::read_dir(if code.is_dir() { code } else { dir.to_path_buf() })
                .map(|r| {
                    r.flatten().any(|e| {
                        e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("rpx"))
                    })
                })
                .unwrap_or(false)
        }
        _ => false,
    }
}
fn listed_in_playlists(files: &[PathBuf]) -> HashSet<PathBuf> {
    let mut covered = HashSet::new();
    for sheet in files.iter().filter(|f| ext(f) == "m3u" || ext(f) == "cue" || ext(f) == "gdi") {
        let Ok(text) = std::fs::read_to_string(sheet) else { continue };
        let dir = sheet.parent().unwrap_or(Path::new(""));
        for line in text.lines() {
            let line = line.trim();
            let name = if ext(sheet) == "cue" {
                line.strip_prefix("FILE").map(|r| {
                    let r = r.trim();
                    r.strip_prefix('"').and_then(|x| x.split('"').next()).unwrap_or(r).to_string()
                })
            } else if ext(sheet) == "gdi" {
                line.split('"').nth(1).map(str::to_string)
            } else if line.is_empty() || line.starts_with('#') {
                None
            } else {
                Some(line.to_string())
            };
            if let Some(name) = name {
                if let Some(file) = Path::new(&name).file_name() {
                    covered.insert(dir.join(file));
                }
            }
        }
    }
    covered
}
fn walk(
    platform: &str,
    dir: &Path,
    depth: usize,
    allow: &[String],
    seen: &mut usize,
    out: &mut Vec<PathBuf>,
    truncated: &mut bool,
) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    let entries: Vec<_> = read.flatten().collect();
    let mut files = vec![];
    for e in &entries {
        *seen += 1;
        if *seen > MAX_ENTRIES || out.len() >= MAX_GAMES {
            *truncated = true;
            return;
        }
        let path = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name.starts_with('$') {
            continue;
        }
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if matches!(platform, "ps3" | "ps4" | "wiiu") && is_game_dir(platform, &path) {
                out.push(path);
            } else if depth < MAX_DEPTH && !MEDIA_DIRS.contains(&name.to_ascii_lowercase().as_str())
            {
                walk(platform, &path, depth + 1, allow, seen, out, truncated);
            }
        } else if kind.is_file() {
            files.push(path);
        }
    }
    let covered = listed_in_playlists(&files);
    let has_sheet = files.iter().any(|f| DISC_SHEETS.contains(&ext(f).as_str()));
    for f in files {
        let x = ext(&f);
        if x.is_empty() || NOT_GAMES.contains(&x.as_str()) {
            continue;
        }
        if !allow.is_empty() && !allow.contains(&x) {
            continue;
        }
        if covered.contains(&f) && !DISC_SHEETS.contains(&x.as_str()) {
            continue;
        }
        if has_sheet && DISC_PARTS.contains(&x.as_str()) && !DISC_SHEETS.contains(&x.as_str()) {
            // A disc image beside a cue/gdi/m3u is one of that game's pieces.
            let stem = f.file_stem().map(|s| s.to_ascii_lowercase());
            let sibling_sheet = out_has_sheet_for(&f, &stem);
            if sibling_sheet || covered.contains(&f) {
                continue;
            }
        }
        // m3u playlists cover every disc listed in them, even when the discs are cue files.
        if x == "cue" && covered.contains(&f) {
            continue;
        }
        if arcade::is_part_of_set(platform, &f) {
            continue;
        }
        out.push(f);
    }
}
fn out_has_sheet_for(file: &Path, stem: &Option<std::ffi::OsString>) -> bool {
    let Some(dir) = file.parent() else { return false };
    let Some(stem) = stem else { return false };
    DISC_SHEETS.iter().any(|s| {
        std::fs::read_dir(dir)
            .map(|r| {
                r.flatten().any(|e| {
                    let p = e.path();
                    ext(&p) == *s && p.file_stem().map(|x| x.to_ascii_lowercase()).as_ref() == Some(stem)
                })
            })
            .unwrap_or(false)
    })
}
pub(crate) fn known_paths(db: &rusqlite::Connection) -> HashSet<String> {
    let mut known = HashSet::new();
    if let Ok(mut q) = db.prepare("SELECT data FROM games") {
        if let Ok(rows) = q.query_map([], |r| r.get::<_, String>(0)) {
            for data in rows.flatten() {
                if let Ok(g) = serde_json::from_str::<Game>(&data) {
                    for c in g.copies {
                        if let Some(e) = c.emulation {
                            known.insert(e.game_path.to_ascii_lowercase());
                        }
                    }
                }
            }
        }
    }
    // A playlist stands for all of its discs.
    for playlist in known.iter().filter(|p| p.ends_with(".m3u")).cloned().collect::<Vec<_>>() {
        if let Ok(text) = std::fs::read_to_string(&playlist) {
            if text.len() < 65_536 {
                known.extend(text.lines().map(|l| l.trim().to_ascii_lowercase()).filter(|l| !l.is_empty() && !l.starts_with('#')));
            }
        }
    }
    known
}
/// Splits a file name into the name without its disc tag and the disc number,
/// for "Game (Disc 2)", "Game [Disk 2 of 3]", "Game - CD2" and similar.
pub fn split_disc(stem: &str) -> Option<(String, u32)> {
    use std::sync::OnceLock;
    static TAG: OnceLock<regex::Regex> = OnceLock::new();
    let tag = TAG.get_or_init(|| {
        regex::Regex::new(r"(?i)[\s._-]*[(\[]?\s*\b(?:disc|disk|cd)\s*[-_ ]?0*(\d{1,2})(?:\s*(?:of|/)\s*\d{1,2})?\s*[)\]]?").unwrap()
    });
    let caps = tag.captures(stem)?;
    let number: u32 = caps[1].parse().ok().filter(|n| (1..=99).contains(n))?;
    let whole = caps.get(0)?;
    let rest = format!("{} {}", &stem[..whole.start()], &stem[whole.end()..]);
    let rest = rest.split_whitespace().collect::<Vec<_>>().join(" ");
    let rest = rest.trim_matches(|c: char| c == '-' || c == '_' || c == '.' || c.is_whitespace()).to_string();
    (!rest.is_empty()).then_some((rest, number))
}
/// Turns "Game (Disc 1)", "Game (Disc 2)" into one entry that remembers every disc.
fn group_discs(items: Vec<RomFile>) -> Vec<RomFile> {
    use std::collections::BTreeMap;
    let mut groups: BTreeMap<(String, String), Vec<(u32, RomFile)>> = BTreeMap::new();
    let mut out = vec![];
    for item in items {
        let path = Path::new(&item.path);
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let Some((rest, number)) = split_disc(&stem) else {
            out.push(item);
            continue;
        };
        // Discs may sit in one folder or in "Disc 1", "Disc 2" subfolders.
        let mut dir = path.parent().unwrap_or(Path::new("")).to_path_buf();
        if dir.file_name().and_then(|n| n.to_str()).is_some_and(|n| split_disc(&format!("x {n}")).is_some()) {
            dir = dir.parent().unwrap_or(Path::new("")).to_path_buf();
        }
        let key = (dir.to_string_lossy().to_ascii_lowercase(), rest.to_ascii_lowercase());
        groups.entry(key).or_default().push((number, item));
    }
    for (_, mut parts) in groups {
        parts.sort_by_key(|(n, _)| *n);
        let distinct = parts.windows(2).all(|w| w[0].0 != w[1].0);
        if parts.len() < 2 || !distinct {
            out.extend(parts.into_iter().map(|(_, i)| i));
            continue;
        }
        let stem = Path::new(&parts[0].1.path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let title = clean_title(&split_disc(&stem).map(|(r, _)| r).unwrap_or(stem));
        let discs: Vec<String> = parts.iter().map(|(_, i)| i.path.clone()).collect();
        let size = parts.iter().map(|(_, i)| i.size).try_fold(0u64, |a, s| s.map(|s| a + s));
        out.push(RomFile { path: discs[0].clone(), title, size, in_library: parts[0].1.in_library, variant: None, discs });
    }
    out
}
pub fn scan(folder: &Path, platform: &str, p: &Profile, known: &HashSet<String>) -> Scan {
    let allow = accepted(p, platform);
    let (mut found, mut seen, mut truncated) = (vec![], 0usize, false);
    walk(platform, folder, 0, &allow, &mut seen, &mut found, &mut truncated);
    let mut items: Vec<RomFile> = found
        .into_iter()
        .filter_map(|f| {
            let set = arcade::for_file(platform, &f);
            if set == Some(arcade::Set::Support) {
                return None;
            }
            let stem = if f.is_dir() {
                f.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
            } else {
                f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
            };
            let shown = super::regular_path(&f);
            let (title, variant) = match set {
                Some(arcade::Set::Game { title, variant }) => (title, variant),
                _ => (clean_title(&stem), None),
            };
            Some(RomFile {
                in_library: known.contains(&shown.to_ascii_lowercase()),
                size: std::fs::metadata(&f).ok().filter(|m| m.is_file()).map(|m| m.len()),
                title,
                variant,
                path: shown,
                discs: vec![],
            })
        })
        .collect();
    if allow.iter().any(|e| e == "m3u") {
        items = group_discs(items);
    }
    items.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()).then(a.path.cmp(&b.path)));
    Scan { items, truncated }
}
#[tauri::command]
pub async fn list_subfolders(path: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = PathBuf::from(&path);
        if !root.is_absolute() || !root.is_dir() {
            return Err("Choose an existing folder.".to_string());
        }
        let mut names: Vec<String> = std::fs::read_dir(&root)
            .map_err(|_| "That folder could not be read.".to_string())?
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| !n.starts_with('.') && !n.starts_with('$'))
            .take(500)
            .collect();
        names.sort_by_key(|n| n.to_lowercase());
        Ok(names)
    })
    .await
    .map_err(crate::err)?
}
#[tauri::command]
pub async fn scan_rom_folder(
    path: String,
    platform: String,
    profile_id: String,
    state: State<'_, AppState>,
) -> Result<Scan, String> {
    let (p, known) = {
        let db = state.db.lock().map_err(crate::err)?;
        let s = settings(&db)?;
        let p = profile(&s.emulators, &profile_id)?.clone();
        (p, known_paths(&db))
    };
    if !p.serves(&platform) {
        return Err("This emulator profile is not set up for that console.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let folder = PathBuf::from(&path);
        if !folder.is_absolute() || !folder.is_dir() {
            return Err("The ROM folder was not found. Reconnect its drive or choose it again.".to_string());
        }
        Ok(scan(&folder, &platform, &p, &known))
    })
    .await
    .map_err(crate::err)?
}
/// Writes one playlist for a multi-disc game in the app's own folder, never in the ROM folder.
fn playlist_for(app: &tauri::AppHandle, pick: &Pick, allow: &[String]) -> Result<String, String> {
    use tauri::Manager;
    if pick.discs.len() > 32 {
        return Err("Too many discs.".into());
    }
    let mut lines = vec![];
    for d in &pick.discs {
        let p = Path::new(d);
        if !p.is_absolute() || !p.is_file() || d.contains(['\n', '\r']) || !allow.contains(&ext(p)) {
            return Err("A disc could not be used.".into());
        }
        lines.push(d.clone());
    }
    let dir = app.path().app_data_dir().map_err(crate::err)?.join("playlists");
    std::fs::create_dir_all(&dir).map_err(crate::err)?;
    let safe: String = clean_title(&pick.title).chars().map(|c| if c.is_alphanumeric() || c == ' ' { c } else { '_' }).take(60).collect();
    let file = dir.join(format!("{}-{}.m3u", safe.trim(), &uuid::Uuid::new_v4().to_string()[..8]));
    std::fs::write(&file, lines.join("\r\n") + "\r\n").map_err(crate::err)?;
    Ok(super::regular_path(&file))
}
#[derive(Deserialize)]
pub struct Pick {
    title: String,
    path: String,
    /// Discs of a multi-disc game; they are bundled into one playlist.
    #[serde(default)]
    discs: Vec<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    games: Vec<Game>,
    failed: Vec<String>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dropped {
    pub path: String,
    pub title: String,
    /// Systems whose emulators accept this file type, best guesses first.
    pub platforms: Vec<String>,
    /// The name to use instead if the person picks an arcade system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arcade_title: Option<String>,
    pub in_library: bool,
}
const SYSTEM_IDS: &[&str] = &["ps1", "ps2", "ps3", "ps4", "switch", "gamecube", "wiiu"];
/// Names the files and folders a person dropped and guesses their systems from the file type.
/// Reads only names, never file contents.
#[tauri::command]
pub async fn inspect_dropped(paths: Vec<String>, state: State<'_, AppState>) -> Result<Vec<Dropped>, String> {
    let db = state.db.lock().map_err(crate::err)?;
    let known = known_paths(&db);
    let mut ids: Vec<&str> = SYSTEM_IDS.to_vec();
    ids.extend(super::MORE_SYSTEMS.iter().map(|s| s.0));
    let mut out = vec![];
    for raw in paths.into_iter().take(500) {
        let path = PathBuf::from(&raw);
        if !path.is_absolute() {
            continue;
        }
        let stem = |p: &Path| p.file_stem().or(p.file_name()).and_then(|n| n.to_str()).unwrap_or_default().to_string();
        let (title, platforms) = if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            let hits = ["ps3", "ps4", "wiiu"].into_iter().filter(|p| is_game_dir(p, &path)).map(String::from).collect();
            (clean_title(&name), hits)
        } else if path.is_file() {
            let e = ext(&path);
            if NOT_GAMES.contains(&e.as_str()) || e.is_empty() {
                continue;
            }
            let mut hits: Vec<String> = ids.iter().filter(|id| extensions(id).contains(&e.as_str())).map(|s| s.to_string()).collect();
            // Shared containers like zip fit nearly every console: leave the choice to the person.
            if hits.len() > 6 {
                hits.clear();
            }
            (clean_title(&stem(&path)), hits)
        } else {
            continue;
        };
        let in_library = known.contains(&raw.to_ascii_lowercase());
        let arcade_title = arcade::arcade_title(raw.clone(), "arcade".into());
        out.push(Dropped { path: raw, title, platforms, arcade_title, in_library });
    }
    Ok(out)
}
#[tauri::command]
pub async fn add_emulated_batch(
    picks: Vec<Pick>,
    profile_id: String,
    platform: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<Imported, String> {
    if picks.len() > MAX_GAMES {
        return Err("Import at most 20,000 games at a time.".into());
    }
    let db = state.db.lock().map_err(crate::err)?;
    let s = settings(&db)?;
    let p = profile(&s.emulators, &profile_id)?;
    let mut known = known_paths(&db);
    let (mut games, mut failed) = (vec![], vec![]);
    let allow = accepted(p, &platform);
    for mut pick in picks {
        if pick.discs.len() > 1 {
            match playlist_for(&app, &pick, &allow) {
                Ok(list) => pick.path = list,
                Err(_) => {
                    failed.push(pick.path);
                    continue;
                }
            }
        }
        let title = pick.title.trim();
        if title.is_empty() || title.len() > 300 {
            failed.push(pick.path);
            continue;
        }
        let id = format!("emulated:{}", uuid::Uuid::new_v4());
        match copy_for(p, &pick.path, id.clone(), Some(&platform)) {
            Ok(copy) => {
                let shown = copy.emulation.as_ref().unwrap().game_path.to_ascii_lowercase();
                if known.insert(shown) {
                    games.push(crate::discovery::base(id, title.into(), copy));
                }
            }
            Err(_) => failed.push(pick.path),
        }
    }
    Ok(Imported { games, failed })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn profile(kind: &str, platform: &str, exts: &[&str]) -> Profile {
        Profile {
            id: "p".into(),
            name: "p".into(),
            platform: platform.into(),
            kind: kind.into(),
            executable: String::new(),
            core_path: None,
            arguments: vec!["{game}".into()],
            extra_platforms: vec![],
            extensions: exts.iter().map(|e| e.to_string()).collect(),
            working_dir: None,
        }
    }
    fn tree() -> PathBuf {
        let root = std::env::temp_dir().join(format!("slop-roms-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        root
    }
    fn touch(root: &Path, rel: &str, body: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }
    #[test]
    fn discs_of_one_game_become_one_entry() {
        assert_eq!(split_disc("Final Fantasy VII (USA) (Disc 2)"), Some(("Final Fantasy VII (USA)".into(), 2)));
        assert_eq!(split_disc("Game [Disk 1 of 3]"), Some(("Game".into(), 1)));
        assert_eq!(split_disc("Game - CD2"), Some(("Game".into(), 2)));
        assert_eq!(split_disc("Discworld"), None);
        let root = tree();
        for f in ["FF7 (USA) (Disc 1).cue", "FF7 (USA) (Disc 2).cue", "FF7 (USA) (Disc 3).cue", "FF7 (Europe) (Disc 1).cue", "Solo.cue", "Other/G (Disc 1)/g.cue"] {
            touch(&root, f, "x");
        }
        touch(&root, "Other/G (Disc 2)/g (Disc 2).cue", "x");
        let p = profile("duckstation", "ps1", &[]);
        let found = scan(&root, "ps1", &p, &HashSet::new());
        let titles: Vec<_> = found.items.iter().map(|i| (i.title.as_str(), i.discs.len())).collect();
        assert!(titles.contains(&("FF7 (USA)", 3)) || titles.contains(&("FF7", 3)), "{titles:?}");
        assert!(titles.iter().any(|(t, n)| t.starts_with("FF7") && *n == 0), "{titles:?}");
        assert!(titles.contains(&("Solo", 0)));
        let _ = std::fs::remove_dir_all(root);
    }
    #[test]
    fn titles_lose_region_tags_and_underscores() {
        assert_eq!(clean_title("Super_Mario World (USA) [!]"), "Super Mario World");
        assert_eq!(clean_title("(Demo)"), "(Demo)");
    }
    #[test]
    fn scans_only_rom_files_for_the_emulator_and_skips_extras() {
        let r = tree();
        touch(&r, "Super Mario World (USA).sfc", "x");
        touch(&r, "Zelda.smc", "x");
        touch(&r, "Zelda.png", "x");
        touch(&r, "manual.pdf", "x");
        touch(&r, "notes.txt", "x");
        touch(&r, "gamelist.xml", "x");
        touch(&r, "roms.dat", "x");
        touch(&r, "trailer.mp4", "x");
        touch(&r, "media/images/Mario.sfc", "x");
        touch(&r, "Sub/Metroid.sfc", "x");
        touch(&r, "Metroid.srm", "x");
        let s = scan(&r, "snes", &profile("snes9x", "snes", &[]), &HashSet::new());
        let titles: Vec<_> = s.items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(titles, ["Metroid", "Super Mario World", "Zelda"]);
        let _ = std::fs::remove_dir_all(r);
    }
    #[test]
    fn disc_pieces_and_playlist_members_are_one_game() {
        let r = tree();
        let cue = "FILE \"Crash (Track 1).bin\" BINARY\n  TRACK 01 MODE2/2352\n";
        touch(&r, "Crash.cue", cue);
        touch(&r, "Crash (Track 1).bin", "x");
        touch(&r, "FF7 (Disc 1).chd", "x");
        touch(&r, "FF7 (Disc 2).chd", "x");
        touch(&r, "FF7.m3u", "FF7 (Disc 1).chd\nFF7 (Disc 2).chd\n");
        touch(&r, "Lone.chd", "x");
        let s = scan(&r, "ps1", &profile("duckstation", "ps1", &[]), &HashSet::new());
        let titles: Vec<_> = s.items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(titles, ["Crash", "FF7", "Lone"]);
        let _ = std::fs::remove_dir_all(r);
    }
    #[test]
    fn custom_file_types_and_library_marks_apply() {
        let r = tree();
        touch(&r, "A.abc", "x");
        touch(&r, "B.sfc", "x");
        let a = super::super::regular_path(&r.join("A.abc"));
        let known: HashSet<String> = [a.to_ascii_lowercase()].into();
        let s = scan(&r, "snes", &profile("custom", "snes", &["abc"]), &known);
        assert_eq!(s.items.len(), 1);
        assert!(s.items[0].in_library);
        let _ = std::fs::remove_dir_all(r);
    }
    #[test]
    fn arcade_sets_get_titles_and_lose_bios_and_disc_parts() {
        let r = tree();
        for f in ["sf2.zip", "sf2ce.zip", "neogeo.zip", "qsound.zip", "kinst.zip", "kinst/kinst.chd", "my hack (v2).zip"] {
            touch(&r, f, "x");
        }
        let s = scan(&r, "arcade", &profile("retroarch", "arcade", &[]), &HashSet::new());
        let titles: Vec<_> = s.items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(titles.len(), 4, "{titles:?}");
        assert!(titles.contains(&"Street Fighter II: The World Warrior"), "{titles:?}");
        assert!(titles.contains(&"Killer Instinct"), "{titles:?}");
        assert!(titles.contains(&"my hack"), "{titles:?}");
        assert!(s.items.iter().any(|i| i.variant.as_deref() == Some("World 910522")));
        let _ = std::fs::remove_dir_all(r);
    }
    #[test]
    fn folder_games_are_found_for_ps4() {
        let r = tree();
        touch(&r, "CUSA1 Game/eboot.bin", "x");
        touch(&r, "CUSA1 Game/sce_sys/icon0.png", "x");
        let s = scan(&r, "ps4", &profile("shadps4", "ps4", &[]), &HashSet::new());
        assert_eq!(s.items.len(), 1);
        assert_eq!(s.items[0].title, "CUSA1 Game");
        let _ = std::fs::remove_dir_all(r);
    }
}
