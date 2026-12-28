//! Read-only observation of installs and updates that other launchers run.
//!
//! Steam writes live progress into each game's appmanifest, so those downloads
//! are tracked for real. Other stores only expose "installed or not", so the
//! frontend shows their requests as waiting on the store's own client.

use crate::vdf;
use serde::Serialize;
use std::{collections::BTreeSet, fs, path::PathBuf};

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DownloadItem {
    /// Copy identity, e.g. `steam:620`; matches `Copy.id` in the library.
    pub copy_id: String,
    pub source: String,
    pub source_id: String,
    pub title: String,
    /// `install` for a new game, `update` for one that is already installed.
    pub kind: &'static str,
    /// `active`, `queued`, `paused` or `pending` (an update is waiting).
    pub state: &'static str,
    pub bytes_done: Option<u64>,
    pub bytes_total: Option<u64>,
}

// Steam's EAppState bits.
const UPDATE_REQUIRED: u32 = 2;
const FULLY_INSTALLED: u32 = 4;
const UPDATE_RUNNING: u32 = 256;
const UPDATE_PAUSED: u32 = 512;
const UPDATE_STARTED: u32 = 1024;
const VALIDATING: u32 = 131072;
const ADDING_FILES: u32 = 262144;
const PREALLOCATING: u32 = 524288;
const DOWNLOADING: u32 = 1048576;
const STAGING: u32 = 2097152;
const COMMITTING: u32 = 4194304;
const WORKING: u32 = DOWNLOADING | STAGING | COMMITTING | PREALLOCATING | ADDING_FILES | VALIDATING;

fn number(app: &vdf::Value, key: &str) -> Option<u64> {
    app.get(key)?
        .text()?
        .parse::<u64>()
        .ok()
        .filter(|n| *n <= 9_007_199_254_740_991)
}

/// Classifies one manifest; `None` when nothing is being downloaded or waiting.
pub fn classify_steam(text: &str) -> Option<DownloadItem> {
    let root = vdf::parse(text).ok()?;
    let app = root.get("AppState")?;
    let id = app.get("appid")?.text()?;
    id.parse::<u32>().ok()?;
    let flags = number(app, "StateFlags")? as u32;
    let installed = flags & FULLY_INSTALLED != 0;
    let state = if flags & UPDATE_PAUSED != 0 {
        "paused"
    } else if flags & (WORKING | UPDATE_RUNNING) != 0 {
        "active"
    } else if flags & UPDATE_STARTED != 0 {
        "queued"
    } else if flags & UPDATE_REQUIRED != 0 {
        "pending"
    } else {
        return None;
    };
    let total = number(app, "BytesToDownload").filter(|n| *n > 0);
    let done = number(app, "BytesDownloaded");
    Some(DownloadItem {
        copy_id: format!("steam:{id}"),
        source: "steam".into(),
        source_id: id.into(),
        title: app
            .get("name")
            .and_then(|v| v.text())
            .unwrap_or(id)
            .to_string(),
        kind: if installed { "update" } else { "install" },
        state,
        bytes_done: total.and(done).map(|d| d.min(total.unwrap_or(d))),
        bytes_total: total,
    })
}

fn steam_libraries(extra: &[String]) -> Vec<PathBuf> {
    let mut roots = BTreeSet::<PathBuf>::new();
    if let Ok(p) = std::env::var("PROGRAMFILES(X86)") {
        roots.insert(PathBuf::from(p).join("Steam"));
    }
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam") {
            if let Ok(p) = k.get_value::<String, _>("SteamPath") {
                roots.insert(PathBuf::from(p));
            }
        }
    }
    roots.extend(extra.iter().map(PathBuf::from));
    let mut libraries = BTreeSet::<PathBuf>::new();
    for root in roots {
        let root = if root
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("steamapps"))
        {
            root.parent().map(PathBuf::from).unwrap_or(root)
        } else {
            root
        };
        if root.is_dir() {
            libraries.insert(root.clone());
        }
        let Ok(text) = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) else {
            continue;
        };
        if let Some(folders) = vdf::parse(&text)
            .ok()
            .and_then(|v| v.get("libraryfolders").and_then(|v| v.object()).cloned())
        {
            for (key, val) in folders {
                if key.chars().all(|c| c.is_ascii_digit()) {
                    if let Some(p) = val.get("path").and_then(|v| v.text()).or_else(|| val.text()) {
                        libraries.insert(PathBuf::from(p));
                    }
                }
            }
        }
    }
    libraries.into_iter().collect()
}

pub fn scan_steam(extra: &[String]) -> Vec<DownloadItem> {
    let mut found = Vec::new();
    for library in steam_libraries(extra) {
        let Ok(entries) = fs::read_dir(library.join("steamapps")) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with("appmanifest_") || !name.ends_with(".acf") {
                continue;
            }
            // Manifests are rewritten constantly; skip a half-written one.
            let Ok(meta) = entry.metadata() else { continue };
            if meta.len() > 1024 * 1024 {
                continue;
            }
            if let Some(item) = fs::read_to_string(entry.path())
                .ok()
                .and_then(|text| classify_steam(&text))
            {
                found.push(item);
            }
        }
    }
    found.sort_by(|a, b| a.copy_id.cmp(&b.copy_id));
    found.dedup_by(|a, b| a.copy_id == b.copy_id);
    found
}

#[tauri::command]
pub async fn scan_downloads(
    library_folders: Option<crate::folders::LibraryFolders>,
) -> Result<Vec<DownloadItem>, String> {
    let extra = library_folders
        .and_then(|f| f.get("steam").cloned())
        .unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || scan_steam(&extra))
        .await
        .map_err(|e| e.to_string())
}

/// Asks Steam to start, resume or show a download. Only a validated numeric
/// app id ever reaches the URI.
#[tauri::command]
pub fn steam_download_action(app_id: String, action: String) -> Result<(), String> {
    let uri = steam_uri(&app_id, &action)?;
    crate::open_uri(&uri).map_err(|_| "Steam could not be reached. Open Steam and try again.".into())
}

fn steam_uri(app_id: &str, action: &str) -> Result<String, String> {
    let id = app_id.parse::<u32>().ok().filter(|n| *n > 0 && n.to_string() == app_id);
    match (action, id) {
        // Installing an installed game asks Steam to apply its pending update.
        ("start", Some(id)) => Ok(format!("steam://install/{id}")),
        ("show", _) => Ok("steam://open/downloads".into()),
        (_, None) => Err("Invalid Steam application id".into()),
        _ => Err("Unknown download action".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn manifest(flags: u32, extra: &str) -> String {
        format!(
            "\"AppState\" {{ \"appid\" \"42\" \"name\" \"Future\" \"StateFlags\" \"{flags}\" {extra} }}"
        )
    }
    #[test]
    fn installed_and_idle_games_are_not_downloads() {
        assert!(classify_steam(&manifest(4, "")).is_none());
    }
    #[test]
    fn steam_progress_and_states_are_read_from_the_manifest() {
        let active = classify_steam(&manifest(
            1048582,
            "\"BytesToDownload\" \"1000\" \"BytesDownloaded\" \"250\"",
        ))
        .unwrap();
        assert_eq!((active.state, active.kind), ("active", "update"));
        assert_eq!((active.bytes_done, active.bytes_total), (Some(250), Some(1000)));
        assert_eq!(classify_steam(&manifest(1026, "")).unwrap().state, "queued");
        assert_eq!(classify_steam(&manifest(6, "")).unwrap().state, "pending");
        let paused = classify_steam(&manifest(1536, "")).unwrap();
        assert_eq!((paused.state, paused.kind), ("paused", "install"));
    }
    #[test]
    fn steam_uris_only_carry_validated_ids() {
        assert_eq!(steam_uri("620", "start").unwrap(), "steam://install/620");
        assert_eq!(steam_uri("x", "show").unwrap(), "steam://open/downloads");
        for id in ["", "0", "1/../x", "1 2", "01", "4294967296"] {
            assert!(steam_uri(id, "start").is_err());
        }
        assert!(steam_uri("620", "rm").is_err());
    }
    #[test]
    fn bogus_progress_never_exceeds_the_total() {
        let item = classify_steam(&manifest(
            1048578,
            "\"BytesToDownload\" \"100\" \"BytesDownloaded\" \"900\"",
        ))
        .unwrap();
        assert_eq!(item.bytes_done, Some(100));
    }
}
