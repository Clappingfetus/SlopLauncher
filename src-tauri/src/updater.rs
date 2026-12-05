//! In-app updates for the portable executable. Releases come from GitHub, the
//! download must match the SHA-256 GitHub records for the asset, and only the
//! running executable is replaced. The library, artwork cache and settings live
//! in the app data folders, which an update never touches.

use crate::{err, AppState};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tauri::{Manager, State};

const RELEASES_API: &str =
    "https://api.github.com/repos/Clappingfetus/SlopLauncher/releases?per_page=30";
const RELEASES_PAGE: &str = "https://github.com/Clappingfetus/SlopLauncher/releases";
const DOWNLOAD_PREFIX: &str = "https://github.com/Clappingfetus/SlopLauncher/releases/download/";
const MAX_DOWNLOAD: u64 = 200 * 1024 * 1024;

static INSTALLING: AtomicBool = AtomicBool::new(false);

#[derive(Deserialize)]
pub struct Release {
    tag_name: String,
    draft: bool,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

struct Candidate {
    version: String,
    notes: String,
    url: String,
    size: u64,
    sha256: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    version: String,
    notes: String,
    size: u64,
}

/// Only plain `X.Y.Z` releases are offered; suffixed tags such as overnight
/// builds are ignored.
fn parse_version(value: &str) -> Option<[u64; 3]> {
    let mut parts = value.strip_prefix('v').unwrap_or(value).split('.');
    let mut version = [0; 3];
    for slot in &mut version {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *slot = part.parse().ok()?;
    }
    parts.next().is_none().then_some(version)
}

/// The newest release above `current` that has a verifiable Windows download.
/// Current releases are all marked as prereleases, so that flag is ignored.
fn newest(releases: &[Release], current: &str) -> Option<Candidate> {
    let current = parse_version(current)?;
    releases
        .iter()
        .filter(|release| !release.draft)
        .filter_map(|release| {
            let parsed = parse_version(&release.tag_name).filter(|v| *v > current)?;
            let version = format!("{}.{}.{}", parsed[0], parsed[1], parsed[2]);
            let name = format!("SlopLauncher-{version}-windows-x64.exe");
            let asset = release.assets.iter().find(|asset| asset.name == name)?;
            let sha256 = asset.digest.as_deref()?.strip_prefix("sha256:")?;
            (asset.browser_download_url.starts_with(DOWNLOAD_PREFIX)
                && sha256.len() == 64
                && (1..=MAX_DOWNLOAD).contains(&asset.size))
            .then(|| {
                (
                    parsed,
                    Candidate {
                        version,
                        notes: release.body.clone().unwrap_or_default(),
                        url: asset.browser_download_url.clone(),
                        size: asset.size,
                        sha256: sha256.to_ascii_lowercase(),
                    },
                )
            })
        })
        .max_by_key(|(version, _)| *version)
        .map(|(_, candidate)| candidate)
}

fn client() -> Result<reqwest::Client, String> {
    // Release downloads redirect to GitHub's asset hosts; follow nowhere else.
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let url = attempt.url();
            let trusted = url.scheme() == "https"
                && url
                    .host_str()
                    .is_some_and(|h| h == "github.com" || h.ends_with(".githubusercontent.com"));
            if trusted && attempt.previous().len() < 5 {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(60))
        .user_agent(concat!("SlopLauncher/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(err)
}

async fn latest(client: &reqwest::Client) -> Result<Option<Candidate>, String> {
    let response = client
        .get(RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|_| "Could not reach GitHub to check for updates.")?;
    if !response.status().is_success() {
        return Err(format!(
            "GitHub could not check for updates ({}). Try again later.",
            response.status().as_u16()
        ));
    }
    let releases: Vec<Release> = response
        .json()
        .await
        .map_err(|_| "GitHub returned an unreadable release list.")?;
    Ok(newest(&releases, env!("CARGO_PKG_VERSION")))
}

fn sibling(executable: &Path, suffix: &str) -> PathBuf {
    let mut path = executable.as_os_str().to_owned();
    path.push(suffix);
    path.into()
}

/// Windows allows renaming a running executable, so the old build moves aside
/// and the download takes its place. A failed move restores the old build.
fn swap(executable: &Path, download: &Path) -> Result<(), String> {
    let old = sibling(executable, ".old");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(executable, &old)
        .map_err(|e| format!("Could not replace SlopLauncher: {e}"))?;
    if let Err(e) = std::fs::rename(download, executable) {
        let _ = std::fs::rename(&old, executable);
        return Err(format!("Could not install the update: {e}"));
    }
    Ok(())
}

async fn download(
    client: &reqwest::Client,
    candidate: &Candidate,
    target: &Path,
) -> Result<(), String> {
    let failed = || "The update download was interrupted. Try again.".to_string();
    let mut response = client
        .get(&candidate.url)
        .send()
        .await
        .map_err(|_| failed())?;
    if !response.status().is_success() {
        return Err(failed());
    }
    let mut file = std::fs::File::create(target).map_err(|e| {
        format!("SlopLauncher cannot write to its folder ({e}). Download the update manually.")
    })?;
    let mut hash = Sha256::new();
    let mut size = 0u64;
    let mut magic: Vec<u8> = Vec::with_capacity(2);
    while let Some(chunk) = response.chunk().await.map_err(|_| failed())? {
        size += chunk.len() as u64;
        if size > candidate.size {
            return Err("The download does not match the published release.".into());
        }
        magic.extend(chunk.iter().take(2 - magic.len()));
        hash.update(&chunk);
        file.write_all(&chunk).map_err(err)?;
    }
    file.sync_all().map_err(err)?;
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if size != candidate.size || digest != candidate.sha256 || magic != b"MZ" {
        return Err("The download does not match the published release.".into());
    }
    Ok(())
}

/// One rolling copy of the library from just before the newest update, in case
/// a new version changes saved data in an unwanted way.
fn backup_library(db: &rusqlite::Connection, dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(err)?;
    let target = dir.join("library-before-update.sqlite3");
    let partial = dir.join("library-before-update.sqlite3.partial");
    let _ = std::fs::remove_file(&partial);
    db.execute("VACUUM INTO ?1", [partial.to_string_lossy()])
        .map_err(err)?;
    std::fs::rename(partial, target).map_err(err)
}

/// Removes the previous build and any abandoned download. The old process can
/// take a moment to exit after a restart, so retry briefly.
pub fn cleanup() {
    let Ok(executable) = std::env::current_exe() else {
        return;
    };
    tauri::async_runtime::spawn(async move {
        let _ = std::fs::remove_file(sibling(&executable, ".update"));
        let old = sibling(&executable, ".old");
        for _ in 0..10 {
            if !old.exists() || std::fs::remove_file(&old).is_ok() {
                break;
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    });
}

#[tauri::command]
pub async fn check_update() -> Result<Option<UpdateInfo>, String> {
    Ok(latest(&client()?).await?.map(|c| UpdateInfo {
        version: c.version,
        notes: c.notes,
        size: c.size,
    }))
}

#[tauri::command]
pub fn open_releases_page() -> Result<(), String> {
    crate::open_uri(RELEASES_PAGE)
}

#[tauri::command]
pub async fn install_update(app: tauri::AppHandle, version: String) -> Result<(), String> {
    if cfg!(debug_assertions) || !cfg!(windows) {
        return Err("Updates install only in the Windows release build.".into());
    }
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return Err("An update is already installing.".into());
    }
    let result = install(&app, &version).await;
    match result {
        Ok(()) => app.exit(0),
        Err(_) => INSTALLING.store(false, Ordering::SeqCst),
    }
    result
}

async fn install(app: &tauri::AppHandle, version: &str) -> Result<(), String> {
    let client = client()?;
    // Re-read the release here: the webview never supplies a download address.
    let candidate = latest(&client)
        .await?
        .filter(|c| c.version == version)
        .ok_or("That release changed. Check for updates again.")?;
    let executable = std::env::current_exe().map_err(err)?;
    let target = sibling(&executable, ".update");
    if let Err(e) = download(&client, &candidate, &target).await {
        let _ = std::fs::remove_file(&target);
        return Err(e);
    }
    let backups = app.path().app_data_dir().map_err(err)?.join("backups");
    {
        let state: State<AppState> = app.state();
        let db = state.db.lock().map_err(err)?;
        backup_library(&db, &backups).map_err(|e| format!("Could not back up your library: {e}"))?;
    }
    swap(&executable, &target)?;
    // The new build must not hand itself over to this exiting copy.
    tauri_plugin_single_instance::destroy(app);
    if let Err(e) = std::process::Command::new(&executable).spawn() {
        return Err(format!(
            "The update is installed. Close and reopen SlopLauncher to use it ({e})."
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, draft: bool, digest: Option<&str>) -> Release {
        let version = tag.trim_start_matches('v');
        Release {
            tag_name: tag.into(),
            draft,
            body: Some("notes".into()),
            assets: vec![Asset {
                name: format!("SlopLauncher-{version}-windows-x64.exe"),
                size: 10,
                browser_download_url: format!("{DOWNLOAD_PREFIX}{tag}/app.exe"),
                digest: digest.map(String::from),
            }],
        }
    }

    #[test]
    fn offers_only_the_newest_verifiable_stable_numbered_release() {
        let digest = format!("sha256:{}", "a".repeat(64));
        let d = Some(digest.as_str());
        let releases = [
            release("v0.9.70", false, d),
            release("v0.10.0", false, d),
            release("v0.11.0", true, d),
            release("v0.12.0", false, None),
            release("v0.13.0-overnight.20261121", false, d),
        ];
        assert_eq!(newest(&releases, "0.9.69").unwrap().version, "0.10.0");
        assert!(newest(&releases, "0.10.0").is_none());
        let mut elsewhere = release("v1.0.0", false, d);
        elsewhere.assets[0].browser_download_url = "https://example.com/app.exe".into();
        assert!(newest(&[elsewhere], "0.9.69").is_none());
    }

    #[test]
    fn swap_replaces_the_executable_and_restores_it_on_failure() {
        let dir = std::env::temp_dir().join(format!("slop-update-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("app.exe");
        let next = sibling(&exe, ".update");
        std::fs::write(&exe, "old").unwrap();
        assert!(swap(&exe, &next).is_err());
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "old");
        std::fs::write(&next, "new").unwrap();
        swap(&exe, &next).unwrap();
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(sibling(&exe, ".old")).unwrap(), "old");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn library_backup_is_a_readable_copy_and_can_be_replaced() {
        let dir = std::env::temp_dir().join(format!("slop-backup-{}", uuid::Uuid::new_v4()));
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE games(id TEXT); INSERT INTO games VALUES('a')")
            .unwrap();
        backup_library(&db, &dir).unwrap();
        db.execute("INSERT INTO games VALUES('b')", []).unwrap();
        backup_library(&db, &dir).unwrap();
        let copy = rusqlite::Connection::open(dir.join("library-before-update.sqlite3")).unwrap();
        let count: u32 = copy
            .query_row("SELECT count(*) FROM games", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 2);
        drop(copy);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore = "Downloads the published 0.9.69 release from GitHub"]
    fn live_download_matches_the_published_release() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let client = client().unwrap();
            let releases: Vec<Release> = client.get(RELEASES_API).send().await.unwrap().json().await.unwrap();
            let candidate = newest(&releases, "0.9.68").unwrap();
            let target = std::env::temp_dir().join(format!("slop-live-{}", uuid::Uuid::new_v4()));
            download(&client, &candidate, &target).await.unwrap();
            std::fs::remove_file(target).unwrap();
        });
    }
}
