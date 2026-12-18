//! Box art from libretro-thumbnails: a free, keyless archive named after the
//! No-Intro / Redump / MAME lists. Images and file lists come from its GitHub
//! repositories. One file list per system is kept on disk and reused.
use crate::{AppState, Game};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

const INDEX_TTL: Duration = Duration::from_secs(14 * 86_400);

#[derive(Clone)]
struct Entry {
    name: String,
    key: String,
    /// Regional names listed together, as in "Samurai Shodown _ Samurai Spirits".
    aliases: Vec<String>,
    link: bool,
}
type Index = Arc<Vec<Entry>>;
#[derive(Default)]
pub struct Runtime {
    indexes: tokio::sync::Mutex<HashMap<&'static str, (std::time::Instant, Index)>>,
}

pub fn repositories(platform: &str) -> &'static [&'static str] {
    match platform {
        "nes" => &["Nintendo_-_Nintendo_Entertainment_System"],
        "snes" => &["Nintendo_-_Super_Nintendo_Entertainment_System"],
        "n64" => &["Nintendo_-_Nintendo_64"],
        "gb" => &["Nintendo_-_Game_Boy"],
        "gbc" => &["Nintendo_-_Game_Boy_Color"],
        "gba" => &["Nintendo_-_Game_Boy_Advance"],
        "nds" => &["Nintendo_-_Nintendo_DS"],
        "n3ds" => &["Nintendo_-_Nintendo_3DS"],
        "wii" => &["Nintendo_-_Wii"],
        "gamecube" => &["Nintendo_-_GameCube"],
        "wiiu" => &["Nintendo_-_Wii_U"],
        "genesis" => &["Sega_-_Mega_Drive_-_Genesis"],
        "mastersystem" => &["Sega_-_Master_System_-_Mark_III"],
        "gamegear" => &["Sega_-_Game_Gear"],
        "segacd" => &["Sega_-_Mega-CD_-_Sega_CD"],
        "sega32x" => &["Sega_-_32X"],
        "saturn" => &["Sega_-_Saturn"],
        "dreamcast" => &["Sega_-_Dreamcast"],
        "psp" => &["Sony_-_PlayStation_Portable"],
        "ps1" => &["Sony_-_PlayStation"],
        "ps2" => &["Sony_-_PlayStation_2"],
        "ps3" => &["Sony_-_PlayStation_3"],
        "ps4" => &["Sony_-_PlayStation_4"],
        "xbox" => &["Microsoft_-_Xbox"],
        "xbox360" => &["Microsoft_-_Xbox_360"],
        "atari2600" => &["Atari_-_2600"],
        "atari7800" => &["Atari_-_7800"],
        "lynx" => &["Atari_-_Lynx"],
        "jaguar" => &["Atari_-_Jaguar"],
        "pcengine" => &["NEC_-_PC_Engine_-_TurboGrafx_16"],
        "neogeo" => &["SNK_-_Neo_Geo", "MAME"],
        "ngp" => &["SNK_-_Neo_Geo_Pocket_Color", "SNK_-_Neo_Geo_Pocket"],
        "arcade" => &["MAME"],
        "3do" => &["The_3DO_Company_-_3DO"],
        "wonderswan" => &["Bandai_-_WonderSwan_Color", "Bandai_-_WonderSwan"],
        "virtualboy" => &["Nintendo_-_Virtual_Boy"],
        "colecovision" => &["Coleco_-_ColecoVision"],
        "intellivision" => &["Mattel_-_Intellivision"],
        "msx" => &["Microsoft_-_MSX", "Microsoft_-_MSX2"],
        "c64" => &["Commodore_-_64"],
        "amiga" => &["Commodore_-_Amiga"],
        _ => &[],
    }
}

/// Comparable title: no region or dump tags, punctuation, or "the"/"and".
pub(crate) fn key(name: &str) -> String {
    let mut depth = 0u32;
    let mut plain = String::new();
    for c in name.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            '\'' | '’' => {}
            _ if depth == 0 => plain.extend(c.to_lowercase()),
            _ => {}
        }
    }
    plain
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !matches!(*w, "" | "the" | "and"))
        .collect()
}

/// The archive replaces these characters in file names.
fn sanitized(name: &str) -> String {
    name.chars()
        .map(|c| if "&*/:`<>?\\|\"".contains(c) { '_' } else { c })
        .collect()
}

fn entry(name: String, link: bool) -> Option<Entry> {
    let stem = name.strip_suffix(".png")?;
    let titles = stem.split(" (").next().unwrap_or(stem);
    let aliases = if titles.contains(" _ ") {
        titles.split(" _ ").map(key).collect()
    } else {
        Vec::new()
    };
    Some(Entry { key: key(stem), aliases, name, link })
}

/// Lower is better: the ROM's own region, then a plain retail release.
fn rank(name: &str, rom: &str) -> (u8, u8, usize) {
    let odd = [
        "(Beta", "(Proto", "(Demo", "(Sample", "(Hack", "(Pirate", "(Unl", "(Aftermarket",
        "Virtual Console", "(Kiosk", "[b", "[h", "[p",
    ]
    .iter()
    .any(|tag| name.contains(tag) && !rom.contains(tag)) as u8;
    let regions = ["USA", "World", "Europe", "Japan"];
    let tagged = |text: &str, region: &str| {
        text.split('(')
            .skip(1)
            .filter_map(|part| part.split(')').next())
            .any(|tag| tag.split(',').any(|t| t.trim() == region))
    };
    let region = if regions.iter().any(|r| tagged(rom, r) && tagged(name, r)) {
        0
    } else {
        regions
            .iter()
            .position(|r| tagged(name, r))
            .map_or(6, |i| i as u8 + 1)
    };
    (odd, region, name.len())
}

/// An exact ROM file name wins; otherwise the same title, never a near miss.
fn select<'a>(entries: &'a [Entry], title: &str, rom: &str) -> Option<&'a Entry> {
    if !rom.is_empty() {
        let exact = format!("{}.png", sanitized(rom));
        if let Some(found) = entries.iter().find(|e| e.name.eq_ignore_ascii_case(&exact)) {
            return Some(found);
        }
    }
    let wanted = [key(title), key(rom)];
    let wanted = || wanted.iter().filter(|w| !w.is_empty());
    let best = |matches: &dyn Fn(&Entry) -> bool| {
        entries
            .iter()
            .filter(|e| matches(e))
            .min_by_key(|e| rank(&e.name, rom))
    };
    wanted()
        .find_map(|w| best(&|e| &e.key == w))
        .or_else(|| wanted().find_map(|w| best(&|e| e.aliases.contains(w))))
}

fn image_url(repository: &str, name: &str) -> String {
    let mut url = reqwest::Url::parse("https://raw.githubusercontent.com/libretro-thumbnails/")
        .expect("constant URL");
    url.path_segments_mut()
        .expect("https URL")
        .pop_if_empty()
        .extend([repository, "master", "Named_Boxarts", name]);
    url.into()
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .referer(false)
        .timeout(Duration::from_secs(30))
        .user_agent(concat!("SlopLauncher/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| "The box art archive is unavailable".into())
}

async fn body(url: &str, limit: usize) -> Result<Vec<u8>, String> {
    let mut response = client()?
        .get(url)
        .send()
        .await
        .map_err(|_| "The box art archive could not be reached. A retry is scheduled.")?;
    // GitHub allows a limited number of file listings per hour without sign-in.
    if matches!(response.status().as_u16(), 403 | 429) {
        return Err("rate-limit:3600".into());
    }
    if !response.status().is_success() {
        return Err("The box art archive could not complete the request.".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "The box art download was interrupted.")?
    {
        if bytes.len() + chunk.len() > limit {
            return Err("The box art file list is too large.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

fn parse_tree(bytes: &[u8]) -> Option<Vec<(String, bool)>> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    Some(
        value["tree"]
            .as_array()?
            .iter()
            .filter(|v| v["type"] == "blob")
            .filter_map(|v| Some((v["path"].as_str()?.to_owned(), v["mode"] == "120000")))
            .collect(),
    )
}

fn read_saved(path: &Path, fresh_only: bool) -> Option<Vec<(String, bool)>> {
    if fresh_only
        && path.metadata().ok()?.modified().ok()?.elapsed().ok()? > INDEX_TTL
    {
        return None;
    }
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

async fn download(repository: &str, path: PathBuf) -> Result<Vec<(String, bool)>, String> {
    let url = format!(
        "https://api.github.com/repos/libretro-thumbnails/{repository}/git/trees/master:Named_Boxarts"
    );
    let bytes = body(&url, 32 * 1024 * 1024).await?;
    let rows = parse_tree(&bytes).ok_or("The box art file list could not be read.")?;
    if let (Some(dir), Ok(saved)) = (path.parent(), serde_json::to_vec(&rows)) {
        // A missing cache only costs another download.
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(&path, saved);
    }
    Ok(rows)
}

async fn index(state: &AppState, repository: &'static str) -> Result<Index, String> {
    // One lock for all systems: simultaneous games share a single download.
    let mut indexes = state.providers.libretro.indexes.lock().await;
    if let Some((loaded, index)) = indexes.get(repository) {
        if loaded.elapsed() < INDEX_TTL {
            return Ok(index.clone());
        }
    }
    let path = state
        .artwork_dir
        .join("libretro-index")
        .join(format!("{repository}.json"));
    let rows = match read_saved(&path, true) {
        Some(rows) => rows,
        None => match download(repository, path.clone()).await {
            Ok(rows) => rows,
            // An old list is better than none while offline.
            Err(message) => read_saved(&path, false).ok_or(message)?,
        },
    };
    let index: Index = Arc::new(rows.into_iter().filter_map(|(n, l)| entry(n, l)).collect());
    indexes.insert(repository, (std::time::Instant::now(), index.clone()));
    Ok(index)
}

/// Every word typed must appear in the file name.
fn matching<'a>(entries: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    let words: Vec<String> = query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<_> = entries
        .iter()
        // Links name another file in the same list, so they only repeat it.
        .filter(|e| !e.link)
        .filter(|e| {
            let name = e.name.to_lowercase().replace('\'', "");
            words.iter().all(|w| name.contains(w.as_str()))
        })
        .collect();
    found.sort_by_key(|e| rank(&e.name, ""));
    found.truncate(24);
    found
}

/// Box art on one console whose name contains the typed words, for picking by hand.
pub async fn search(query: &str, platform: &str, state: &AppState) -> Result<Vec<(String, String, String)>, String> {
    let mut results = Vec::new();
    for repository in repositories(platform) {
        let index = index(state, repository).await?;
        results.extend(matching(&index, query).into_iter().map(|e| {
            (
                e.name.trim_end_matches(".png").to_string(),
                image_url(repository, &e.name),
                format!("https://github.com/libretro-thumbnails/{repository}"),
            )
        }));
    }
    Ok(results)
}

/// Returns `None` when the archive has no art for this title on this console.
pub async fn lookup(game: &Game, state: &AppState) -> Result<Option<Value>, String> {
    let Some(platform) = crate::emulation::platform(game) else {
        return Ok(None);
    };
    let rom = game
        .copies
        .iter()
        .find_map(|c| c.emulation.as_ref())
        .and_then(|e| Path::new(&e.game_path).file_stem())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    for repository in repositories(platform) {
        let index = index(state, repository).await?;
        let Some(found) = select(&index, &game.title, &rom) else {
            continue;
        };
        let mut name = found.name.clone();
        // Aliases are stored as links: the file's content is the real name.
        if found.link {
            let bytes = body(&image_url(repository, &name), 1024).await?;
            name = String::from_utf8(bytes)
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| s.ends_with(".png") && !s.contains(['/', '\\']))
                .ok_or("The box art entry could not be read.")?;
        }
        return Ok(Some(json!({
            "title": name.trim_end_matches(".png"),
            "cover": image_url(repository, &name),
            "url": format!("https://github.com/libretro-thumbnails/{repository}"),
        })));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entries(names: &[&str]) -> Vec<Entry> {
        names
            .iter()
            .filter_map(|n| entry((*n).into(), false))
            .collect()
    }
    fn pick<'a>(all: &'a [Entry], title: &str, rom: &str) -> Option<&'a str> {
        select(all, title, rom).map(|e| e.name.as_str())
    }
    #[test]
    fn matches_rom_names_titles_and_regions_without_near_misses() {
        let all = entries(&[
            "Legend of Zelda, The - A Link to the Past (Europe).png",
            "Legend of Zelda, The - A Link to the Past (USA).png",
            "Legend of Zelda, The - A Link to the Past (USA) (Beta).png",
            "Ren _ Stimpy (USA).png",
            "Super Mario World (Japan).png",
            "Super Mario World (USA).png",
            "Super Mario World 2 - Yoshi's Island (USA).png",
        ]);
        let usa = Some("Legend of Zelda, The - A Link to the Past (USA).png");
        assert_eq!(pick(&all, "The Legend of Zelda: A Link to the Past", "zelda3"), usa);
        assert_eq!(
            pick(&all, "Zelda", "Legend of Zelda, The - A Link to the Past (Europe)"),
            Some("Legend of Zelda, The - A Link to the Past (Europe).png")
        );
        assert_eq!(
            pick(&all, "Super Mario World", "Super Mario World (Japan) [!]"),
            Some("Super Mario World (Japan).png")
        );
        assert_eq!(pick(&all, "Ren & Stimpy", "Ren & Stimpy (USA)"), Some("Ren _ Stimpy (USA).png"));
        assert_eq!(pick(&all, "Super Mario", "sm"), None);
        assert_eq!(pick(&all, "", ""), None);
        let arcade = entries(&["Aero Fighters 2 _ Sonic Wings 2.png", "Aero Fighters (World).png"]);
        let second = Some("Aero Fighters 2 _ Sonic Wings 2.png");
        assert_eq!(pick(&arcade, "Aero Fighters 2", "sonicwi2"), second);
        assert_eq!(pick(&arcade, "Sonic Wings 2", "x"), second);
    }
    #[test]
    fn manual_search_lists_every_title_containing_the_words() {
        let all = entries(&[
            "Tiny Toon Adventures (Europe).png",
            "Tiny Toon Adventures (USA).png",
            "Yoshi's Island (USA).png",
        ]);
        let names = |q| matching(&all, q).iter().map(|e| e.name.as_str()).collect::<Vec<_>>();
        assert_eq!(names("toon adven"), ["Tiny Toon Adventures (USA).png", "Tiny Toon Adventures (Europe).png"]);
        assert_eq!(names("yoshis"), ["Yoshi's Island (USA).png"]);
        assert!(names("  ").is_empty());
    }
    #[test]
    fn file_lists_and_image_addresses_are_parsed_safely() {
        let rows = parse_tree(br#"{"tree":[{"path":"A.png","mode":"120000","type":"blob"},{"path":"d","mode":"040000","type":"tree"}]}"#).unwrap();
        assert_eq!(rows, vec![("A.png".to_string(), true)]);
        let url = image_url("MAME", "What? #1 (World).png");
        assert_eq!(
            url,
            "https://raw.githubusercontent.com/libretro-thumbnails/MAME/master/Named_Boxarts/What%3F%20%231%20(World).png"
        );
        assert!(crate::artwork::allowed_url(&url));
        assert!(!crate::artwork::allowed_url(
            "https://raw.githubusercontent.com/someone-else/repo/master/a.png"
        ));
    }
    /// `cargo test libretro -- --ignored` checks matching against the live archive.
    #[test]
    #[ignore = "uses the network"]
    fn live_archive_matches_common_titles() {
        let dir = std::env::temp_dir().join(format!("slop-libretro-{}", uuid::Uuid::new_v4()));
        for (platform, title, rom) in [
            ("snes", "Super Mario World", "smw"),
            ("genesis", "Sonic The Hedgehog 2", "Sonic the Hedgehog 2 (World)"),
            ("ps1", "Metal Gear Solid", "Metal Gear Solid (USA) (Disc 1)"),
            ("arcade", "Street Fighter II: The World Warrior", "sf2"),
        ] {
            let repository = repositories(platform)[0];
            let saved = dir.join(format!("{repository}.json"));
            let rows = tauri::async_runtime::block_on(download(repository, saved))
                .unwrap();
            let all: Vec<_> = rows.into_iter().filter_map(|(n, l)| entry(n, l)).collect();
            let found = select(&all, title, rom).map(|e| (e.name.clone(), e.link));
            println!("{platform} {title}: {} files, {found:?}", all.len());
            assert!(found.is_some());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn every_supported_console_except_switch_has_an_archive() {
        for (platform, ..) in crate::emulation::MORE_SYSTEMS {
            assert!(!repositories(platform).is_empty(), "{platform}");
        }
        assert!(repositories("switch").is_empty());
        assert!(repositories("other").is_empty());
    }
}
