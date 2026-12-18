//! RetroArch save states and the files a core needs before it can start a game.
//! Reads retroarch.cfg, the core's .info file and file names; the one file written
//! is a small override that lets a single launch resume the automatic save.
use crate::{AppState, Copy, Game};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use tauri::State;

/// Slot number of RetroArch's automatic save state.
pub const AUTO_SLOT: i32 = -1;
const MAX_STATES: usize = 12;

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SaveState {
    pub slot: i32,
    pub modified_ms: u64,
    /// The picture RetroArch stored with the state, as a data URL.
    pub thumbnail: Option<String>,
}
#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub saves: Vec<SaveState>,
    pub warnings: Vec<String>,
}

fn key_values(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().trim_matches('"').to_string()))
        .collect()
}

struct RetroArch {
    dir: PathBuf,
    cfg: HashMap<String, String>,
    info: HashMap<String, String>,
}
impl RetroArch {
    fn read(exe: &Path, core: &Path) -> Self {
        let dir = exe.parent().unwrap_or(Path::new("")).to_path_buf();
        let cfg = key_values(&std::fs::read_to_string(dir.join("retroarch.cfg")).unwrap_or_default());
        let mut found = Self { dir, cfg, info: HashMap::new() };
        if let Some(stem) = core.file_stem() {
            let file = found.folder("libretro_info_path", "info").join(stem).with_extension("info");
            found.info = key_values(&std::fs::read_to_string(file).unwrap_or_default());
        }
        found
    }
    /// A folder setting; a leading ":" means "inside the RetroArch folder".
    fn folder(&self, key: &str, fallback: &str) -> PathBuf {
        match self.cfg.get(key).map(String::as_str) {
            None | Some("") | Some("default") => self.dir.join(fallback),
            Some(value) => match value.strip_prefix(':') {
                Some(rest) => self.dir.join(rest.trim_start_matches(['\\', '/'])),
                None => PathBuf::from(value),
            },
        }
    }
    fn on(&self, key: &str) -> bool {
        self.cfg.get(key).is_some_and(|v| v == "true")
    }
    fn save_dir(&self, game: &Path) -> PathBuf {
        if self.on("savestates_in_content_dir") {
            return game.parent().unwrap_or(Path::new("")).to_path_buf();
        }
        let mut dir = self.folder("savestate_directory", "states");
        if self.on("sort_savestates_by_content_enable") {
            if let Some(folder) = game.parent().and_then(Path::file_name) {
                dir.push(folder);
            }
        }
        if self.on("sort_savestates_enable") {
            if let Some(name) = self.info.get("corename") {
                dir.push(name);
            }
        }
        dir
    }
    fn save_states(&self, game: &Path) -> Vec<SaveState> {
        let Some(stem) = game.file_stem().and_then(|s| s.to_str()) else {
            return vec![];
        };
        let dir = self.save_dir(game);
        let prefix = format!("{}.state", stem.to_lowercase());
        let mut found: Vec<(u64, i32, PathBuf)> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                let slot = match name.strip_prefix(&prefix)? {
                    "" => 0,
                    ".auto" => AUTO_SLOT,
                    n if n.bytes().all(|b| b.is_ascii_digit()) => n.parse().ok()?,
                    _ => return None,
                };
                let modified = entry.metadata().ok()?.modified().ok()?;
                let ms = modified.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64;
                Some((ms, slot, entry.path()))
            })
            .collect();
        found.sort_by(|a, b| b.0.cmp(&a.0));
        found.truncate(MAX_STATES);
        found
            .into_iter()
            .map(|(modified_ms, slot, path)| {
                let mut picture = path.into_os_string();
                picture.push(".png");
                let thumbnail = std::fs::metadata(&picture)
                    .ok()
                    .filter(|m| m.len() <= 2_000_000)
                    .and_then(|_| std::fs::read(&picture).ok())
                    .map(|bytes| format!("data:image/png;base64,{}", STANDARD.encode(bytes)));
                SaveState { slot, modified_ms, thumbnail }
            })
            .collect()
    }
    /// Required system files the core lists that are not there. Files marked for a
    /// region are alternatives: one of them is enough.
    fn missing_files(&self, game: &Path) -> Vec<String> {
        let system = if self.on("systemfiles_in_content_dir") {
            game.parent().unwrap_or(Path::new("")).to_path_buf()
        } else {
            self.folder("system_directory", "system")
        };
        let region = regex::Regex::new(r"\b(JP|US|EU|USA|Japan|Europe|NTSC|PAL)\b").unwrap();
        let count = self.info.get("firmware_count").and_then(|n| n.parse().ok()).unwrap_or(0u32);
        let (mut missing, mut regional, mut has_region) = (vec![], vec![], false);
        for i in 0..count.min(64) {
            let get = |key: &str| self.info.get(&format!("firmware{i}_{key}"));
            let Some(path) = get("path").filter(|_| get("opt").is_some_and(|o| o == "false")) else {
                continue;
            };
            let present = system.join(path).exists();
            if get("desc").is_some_and(|d| region.is_match(d)) {
                if present {
                    has_region = true;
                } else {
                    regional.push(path.clone());
                }
            } else if !present {
                missing.push(path.clone());
            }
        }
        if !has_region && !regional.is_empty() {
            missing.push(regional.join(" or "));
        }
        let fds = game.extension().is_some_and(|e| e.eq_ignore_ascii_case("fds"));
        if fds && !system.join("disksys.rom").exists() {
            missing.push("disksys.rom".into());
        }
        missing
    }
    fn warnings(&self, game: &Path) -> Vec<String> {
        let missing = self.missing_files(game);
        if missing.is_empty() {
            return vec![];
        }
        let system = self.folder("system_directory", "system");
        vec![format!(
            "This core needs system (BIOS) files that were not found: {}. Put them in {}.",
            missing.join(", "),
            system.display()
        )]
    }
}

/// Problems that would stop a copy from starting, and its save states.
pub fn status(copy: &Copy, db: &rusqlite::Connection) -> Status {
    let plan = super::settings(db).and_then(|s| {
        let launch = super::plan(copy, &s.emulators)?;
        let e = copy.emulation.as_ref().ok_or("No emulator is set up.")?;
        Ok((launch, super::profile(&s.emulators, &e.profile_id)?.clone(), e.game_path.clone()))
    });
    match plan {
        Err(problem) => Status { saves: vec![], warnings: vec![problem] },
        Ok((launch, profile, game)) if profile.kind == "retroarch" => {
            let core = profile.core_path.unwrap_or_default();
            let ra = RetroArch::read(&launch.executable, Path::new(&core));
            let game = PathBuf::from(game);
            Status { saves: ra.save_states(&game), warnings: ra.warnings(&game) }
        }
        Ok(_) => Status::default(),
    }
}

/// The extra RetroArch arguments that start a game from a save state.
pub(super) fn resume_args(slot: i32) -> Result<Vec<String>, String> {
    match slot {
        AUTO_SLOT => {
            // Saving the configuration on exit would make the override permanent.
            let file = std::env::temp_dir().join("sloplauncher-resume.cfg");
            std::fs::write(&file, "savestate_auto_load = \"true\"\nconfig_save_on_exit = \"false\"\n")
                .map_err(|_| "Could not prepare the automatic save for loading.")?;
            Ok(vec![format!("--appendconfig={}", file.display())])
        }
        0..=999 => Ok(vec![format!("--entryslot={slot}")]),
        _ => Err("That save slot does not exist.".into()),
    }
}

#[tauri::command]
pub async fn emulation_status(
    game_id: String,
    copy_id: String,
    state: State<'_, AppState>,
) -> Result<Status, String> {
    let db = state.db.lock().map_err(crate::err)?;
    let data: String = db
        .query_row("SELECT data FROM games WHERE id=?1", [&game_id], |r| r.get(0))
        .map_err(|_| "Game not found in your library")?;
    let game: Game = serde_json::from_str(&data).map_err(crate::err)?;
    let copy = game
        .copies
        .iter()
        .find(|c| c.id == copy_id)
        .ok_or("The selected copy is no longer in your library")?;
    Ok(status(copy, &db))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("slop-saves-{}", uuid::Uuid::new_v4()));
        for dir in ["info", "states/Core", "system"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(
            root.join("retroarch.cfg"),
            "sort_savestates_enable = \"true\"\nsavestate_directory = \":\\states\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("info/x_libretro.info"),
            "corename = \"Core\"\nfirmware_count = 3\n\
             firmware0_path = \"jp.bin\"\nfirmware0_desc = \"BIOS (JP)\"\nfirmware0_opt = \"false\"\n\
             firmware1_path = \"us.bin\"\nfirmware1_desc = \"BIOS (US)\"\nfirmware1_opt = \"false\"\n\
             firmware2_path = \"extra.bin\"\nfirmware2_desc = \"Extra\"\nfirmware2_opt = \"true\"\n",
        )
        .unwrap();
        (root.clone(), root.join("retroarch.exe"))
    }

    #[test]
    fn lists_this_games_states_with_slots_and_pictures() {
        let (root, exe) = setup();
        let states = root.join("states/Core");
        for name in ["Game.state", "Game.state3", "Game.state.auto", "Game.state.png", "Other.state", "Game.srm"] {
            std::fs::write(states.join(name), b"x").unwrap();
        }
        let ra = RetroArch::read(&exe, Path::new("x_libretro.dll"));
        let mut found = ra.save_states(Path::new("C:/roms/Game.zip"));
        found.sort_by_key(|s| s.slot);
        assert_eq!(found.iter().map(|s| s.slot).collect::<Vec<_>>(), [-1, 0, 3]);
        assert!(found[1].thumbnail.as_deref().unwrap().starts_with("data:image/png;base64,"));
        assert_eq!(found[2].thumbnail, None);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn warns_until_one_regional_bios_is_present() {
        let (root, exe) = setup();
        let ra = RetroArch::read(&exe, Path::new("x_libretro.dll"));
        let game = Path::new("C:/roms/Game.cue");
        assert_eq!(ra.missing_files(game), ["jp.bin or us.bin"]);
        std::fs::write(root.join("system/us.bin"), b"x").unwrap();
        assert!(ra.warnings(game).is_empty());
        assert_eq!(ra.missing_files(Path::new("C:/roms/Game.fds")), ["disksys.rom"]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resumes_by_slot_without_saving_the_override() {
        assert_eq!(resume_args(2).unwrap(), ["--entryslot=2"]);
        assert!(resume_args(AUTO_SLOT).unwrap()[0].starts_with("--appendconfig="));
        assert!(resume_args(-5).is_err());
    }
}
