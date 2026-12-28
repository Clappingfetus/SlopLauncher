//! Structured emulator profiles and direct argv launching, without a shell.
use crate::{AppState, Copy, Game, Settings};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Command,
};
use tauri::State;

pub mod achievements;
pub mod retroarch;
pub mod arcade;
pub mod roms;
pub mod saves;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub kind: String,
    pub executable: String,
    pub core_path: Option<String>,
    pub arguments: Vec<String>,
    /// Other consoles this emulator also runs (custom emulators).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_platforms: Vec<String>,
    /// Game file types this emulator accepts; empty uses the console defaults.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<String>,
    /// Folder the emulator starts in; empty uses the emulator's own folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_dir: Option<String>,
}
impl Profile {
    pub(crate) fn serves(&self, platform: &str) -> bool {
        self.platform == platform || self.extra_platforms.iter().any(|p| p == platform)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmulatedCopy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retro_achievements_game_id: Option<u32>,
    pub platform: String,
    pub profile_id: String,
    pub game_path: String,
    /// A RetroArch core used for this game instead of the profile's, by file name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub core: Option<String>,
    /// Screen look for this game; unset follows the system's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    title: String,
    profile_id: String,
    game_path: String,
    #[serde(default)]
    platform: Option<String>,
}
/// id, IGDB platform, ScreenScraper system, RetroAchievements console (0 = none), RetroArch support, file extensions.
pub const MORE_SYSTEMS: &[(&str, u64, u64, u64, bool, &[&str])] = &[
    ("nes", 18, 3, 7, true, &["nes", "fds", "unf", "unif", "zip", "7z"]),
    ("snes", 19, 4, 3, true, &["sfc", "smc", "fig", "swc", "zip", "7z"]),
    ("n64", 4, 14, 2, true, &["z64", "n64", "v64", "zip", "7z"]),
    ("gb", 33, 9, 4, true, &["gb", "zip", "7z"]),
    ("gbc", 22, 10, 6, true, &["gbc", "zip", "7z"]),
    ("gba", 24, 12, 5, true, &["gba", "zip", "7z"]),
    ("nds", 20, 15, 18, true, &["nds", "dsi", "zip", "7z"]),
    ("n3ds", 37, 17, 62, true, &["3ds", "cci", "cxi", "cia", "3dsx"]),
    ("wii", 5, 16, 0, true, &["iso", "wbfs", "rvz", "gcz", "ciso", "wad", "dol", "elf", "m3u"]),
    ("genesis", 29, 1, 1, true, &["md", "gen", "smd", "bin", "68k", "zip", "7z"]),
    ("mastersystem", 64, 2, 11, true, &["sms", "zip", "7z"]),
    ("gamegear", 35, 21, 15, true, &["gg", "zip", "7z"]),
    ("segacd", 78, 20, 9, true, &["cue", "chd", "iso", "m3u"]),
    ("sega32x", 30, 19, 10, true, &["32x", "zip", "7z"]),
    ("saturn", 32, 22, 39, true, &["cue", "chd", "iso", "m3u"]),
    ("dreamcast", 23, 23, 40, true, &["gdi", "cdi", "chd", "cue", "m3u"]),
    ("psp", 38, 61, 41, true, &["iso", "cso", "chd", "pbp"]),
    ("xbox", 11, 32, 0, false, &["iso", "xiso"]),
    ("xbox360", 12, 33, 0, false, &["iso", "xex", "xbla", "god"]),
    ("atari2600", 59, 26, 25, true, &["a26", "bin", "zip"]),
    ("atari7800", 60, 41, 51, true, &["a78", "bin", "zip"]),
    ("lynx", 61, 28, 13, true, &["lnx", "zip"]),
    ("jaguar", 62, 27, 17, true, &["j64", "jag", "zip"]),
    ("pcengine", 86, 31, 8, true, &["pce", "sgx", "cue", "chd", "zip"]),
    ("neogeo", 80, 142, 27, true, &["zip", "7z", "chd"]),
    ("ngp", 119, 25, 14, true, &["ngp", "ngc", "zip"]),
    ("arcade", 52, 75, 27, true, &["zip", "7z", "chd"]),
    ("3do", 50, 29, 43, true, &["iso", "cue", "chd"]),
    ("wonderswan", 57, 45, 53, true, &["ws", "wsc", "zip"]),
    ("virtualboy", 87, 11, 28, true, &["vb", "zip"]),
    ("colecovision", 68, 48, 44, true, &["col", "rom", "zip"]),
    ("intellivision", 67, 115, 45, true, &["int", "bin", "rom", "zip"]),
    ("msx", 27, 113, 29, true, &["rom", "mx1", "mx2", "dsk", "cas", "zip"]),
    ("c64", 15, 66, 0, true, &["d64", "t64", "tap", "prg", "crt", "zip"]),
    ("amiga", 16, 64, 0, true, &["adf", "ipf", "lha", "hdf", "zip"]),
];
/// Dedicated emulators for the systems above.
const MORE_EMULATORS: &[(&str, &[&str])] = &[
    ("mesen", &["nes", "snes", "gb", "gbc", "gba", "pcengine", "mastersystem", "gamegear"]),
    ("snes9x", &["snes"]),
    ("project64", &["n64"]),
    ("mgba", &["gb", "gbc", "gba"]),
    ("melonds", &["nds"]),
    ("azahar", &["n3ds"]),
    ("blastem", &["genesis"]),
    ("flycast", &["dreamcast", "arcade"]),
    ("ppsspp", &["psp"]),
    ("xemu", &["xbox"]),
    ("xenia", &["xbox360"]),
    ("citron", &["switch"]),
];
fn more(platform: &str) -> Option<&'static (&'static str, u64, u64, u64, bool, &'static [&'static str])> {
    MORE_SYSTEMS.iter().find(|s| s.0 == platform)
}
pub fn screenscraper_system(platform: &str) -> Option<u64> {
    more(platform).map(|s| s.2)
}
pub fn retroachievements_console(platform: &str) -> Option<u64> {
    more(platform).map(|s| s.3).filter(|id| *id > 0)
}
pub fn platform_id(platform: &str) -> Option<u64> {
    match platform {
        "ps1" => Some(7),
        "ps2" => Some(8),
        "ps3" => Some(9),
        "ps4" => Some(48),
        "switch" => Some(130),
        "gamecube" => Some(21),
        "wiiu" => Some(41),
        other => more(other).map(|s| s.1),
    }
}
pub fn platform(game: &Game) -> Option<&str> {
    let mut all = game.copies.iter();
    let first = all.next()?;
    let p = first.emulation.as_ref()?.platform.as_str();
    (first.source == "emulated"
        && all.all(|c| {
            c.source == "emulated" && c.emulation.as_ref().is_some_and(|e| e.platform == p)
        }))
    .then_some(p)
}
fn supports(kind: &str, platform: &str) -> bool {
    let known = platform_id(platform).is_some() || platform == "other";
    known
        && match kind {
            "duckstation" => platform == "ps1",
            "pcsx2" => platform == "ps2",
            "rpcs3" => platform == "ps3",
            "shadps4" => platform == "ps4",
            "switch" | "ryujinx" => platform == "switch",
            "dolphin" => matches!(platform, "gamecube" | "wii"),
            "cemu" => platform == "wiiu",
            "retroarch" => {
                matches!(platform, "ps1" | "ps2" | "gamecube" | "other")
                    || more(platform).is_some_and(|s| s.4)
            }
            "custom" => true,
            other => MORE_EMULATORS
                .iter()
                .any(|(kind, platforms)| *kind == other && platforms.contains(&platform)),
        }
}
pub fn validate_profiles(profiles: &[Profile]) -> Result<(), String> {
    if profiles.len() > 128 {
        return Err("Keep at most 128 emulator profiles.".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for p in profiles {
        if p.id.is_empty()
            || p.id.len() > 128
            || !ids.insert(&p.id)
            || p.name.trim().is_empty()
            || p.name.len() > 200
            || !supports(&p.kind, &p.platform)
            || p.extra_platforms.len() > 64
            || p.extra_platforms.iter().any(|x| !supports(&p.kind, x))
        {
            return Err("Invalid or duplicate emulator profile.".into());
        }
        if p.extensions.len() > 32
            || p.extensions.iter().any(|e| {
                e.is_empty() || e.len() > 16 || !e.chars().all(|c| c.is_ascii_alphanumeric())
            })
        {
            return Err("File types are short names like iso, chd or nsp, separated by commas.".into());
        }
        if let Some(dir) = p.working_dir.as_deref().filter(|d| !d.is_empty()) {
            if !Path::new(dir).is_absolute() || dir.contains('\0') || !Path::new(dir).is_dir() {
                return Err("Choose an existing absolute working folder, or leave it empty.".into());
            }
        }
        if !Path::new(&p.executable).is_absolute()
            || p.executable.len() > 32767
            || p.executable.contains('\0')
        {
            return Err("Choose an absolute emulator executable path.".into());
        }
        if p.arguments.is_empty()
            || p.arguments.len() > 64
            || !p.arguments.iter().any(|a| a.contains("{game}"))
            || p.arguments.iter().map(String::len).sum::<usize>() > 24000
        {
            return Err("Launch arguments must include {game}, with at most 64 arguments.".into());
        }
        for arg in &p.arguments {
            if arg.len() > 8192
                || arg.contains('\0')
                || arg
                    .replace("{game}", "")
                    .replace("{core}", "")
                    .contains(['{', '}'])
            {
                return Err("Arguments support only {game} and {core} placeholders.".into());
            }
        }
        if p.kind == "retroarch"
            && (!p.arguments.iter().any(|a| a.contains("{core}"))
                || p.core_path.as_deref().is_none_or(str::is_empty))
        {
            return Err("RetroArch needs a core DLL and a {core} argument.".into());
        }
        if p.arguments.iter().any(|a| a.contains("{core}"))
            && p.core_path.as_deref().is_none_or(str::is_empty)
        {
            return Err("Choose the core used by the {core} argument.".into());
        }
    }
    Ok(())
}
fn check_profile(profile: &Profile) -> Result<PathBuf, String> {
    validate_profiles(std::slice::from_ref(profile))?;
    let exe = crate::validate_exe(&profile.executable)?;
    if profile.kind == "retroarch" || profile.arguments.iter().any(|a| a.contains("{core}")) {
        let p = Path::new(profile.core_path.as_deref().unwrap_or_default());
        if !p.is_absolute()
            || !p.is_file()
            || !p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll"))
        {
            return Err(
                "The selected core DLL was not found. Check the profile in Settings.".into(),
            );
        }
    }
    Ok(exe)
}
#[tauri::command]
pub fn validate_emulator_profile(profile: Profile) -> Result<(), String> {
    check_profile(&profile).map(|_| ())
}
pub(crate) fn settings(db: &Connection) -> Result<Settings, String> {
    let data: String = db
        .query_row(
            "SELECT data FROM preferences WHERE key='settings'",
            [],
            |r| r.get(0),
        )
        .map_err(|_| "Save an emulator profile in Settings first.")?;
    serde_json::from_str(&data).map_err(|_| "Your emulator profiles could not be read.".into())
}
pub(crate) fn profile<'a>(profiles: &'a [Profile], id: &str) -> Result<&'a Profile, String> {
    profiles.iter().find(|p| p.id == id).ok_or_else(|| {
        "This emulator profile is missing. Choose one in Game Details or add it in Settings.".into()
    })
}
pub fn extensions(platform: &str) -> &'static [&'static str] {
    match platform {
        "ps1" => &["cue", "chd", "pbp", "iso", "img", "bin", "m3u"],
        "ps2" => &["iso", "chd", "cso", "bin", "gz", "elf", "m3u"],
        "ps3" => &["bin", "self", "elf"],
        "ps4" => &["bin", "elf", "self"],
        "switch" => &["nsp", "xci", "nro"],
        "gamecube" => &["iso", "gcm", "rvz", "gcz", "ciso", "dol", "elf", "m3u"],
        "wiiu" => &["rpx", "wud", "wux", "wua", "elf"],
        other => more(other).map_or(&[], |s| s.5),
    }
}
fn content(raw: &str, platform: &str, custom: &[String]) -> Result<PathBuf, String> {
    let mut p = PathBuf::from(raw);
    if !p.is_absolute() {
        return Err("Choose an absolute game file or folder path.".into());
    }
    if p.is_dir() {
        p=match platform {
            "ps3"=>[p.join("PS3_GAME/USRDIR/EBOOT.BIN"),p.join("USRDIR/EBOOT.BIN"),p.join("EBOOT.BIN")].into_iter().find(|p|p.is_file()).ok_or("Choose the PS3 game folder containing PS3_GAME/USRDIR/EBOOT.BIN, or its EBOOT.BIN file.")?,
            "ps4"=>p.join("eboot.bin"),
            "wiiu"=>{let code=p.join("code");let files:Vec<_>=std::fs::read_dir(if code.is_dir(){code}else{p.clone()}).map_err(|_|"Could not read the Wii U code folder")?.flatten().map(|e|e.path()).filter(|p|p.extension().is_some_and(|e|e.eq_ignore_ascii_case("rpx"))).take(2).collect();if files.len()!=1{return Err("Choose the game's exact RPX file or a folder with one RPX in its code directory.".into());}files[0].clone()},
            _=>return Err("Choose a game file or multi-disc M3U playlist for this console.".into()),
        };
    }
    if !p.is_file() {
        return Err(
            "The game file was not found. Reconnect its drive or update Game Details.".into(),
        );
    }
    let ext = p
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(
        ext.as_str(),
        "exe" | "bat" | "cmd" | "ps1" | "lnk" | "url" | "msi"
    ) || if custom.is_empty() {
        !extensions(platform).is_empty() && !extensions(platform).contains(&ext.as_str())
    } else {
        !custom.iter().any(|c| c.eq_ignore_ascii_case(&ext))
    }
    {
        return Err("Choose a supported game image, playlist or installed game executable for this console.".into());
    }
    p.canonicalize()
        .map_err(|_| "The game file could not be opened.".into())
}
pub(crate) fn regular_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    if let Some(unc) = raw.strip_prefix("\\\\?\\UNC\\") {
        format!("\\\\{unc}")
    } else {
        raw.strip_prefix("\\\\?\\").unwrap_or(&raw).into()
    }
}
#[derive(Debug)]
pub struct Launch {
    pub executable: PathBuf,
    pub args: Vec<String>,
    pub directory: PathBuf,
}
/// The core a copy runs in: its own choice, else the profile's.
fn core_path(copy: &EmulatedCopy, p: &Profile, exe: &Path) -> Result<String, String> {
    let Some(name) = copy.core.as_deref().filter(|_| p.kind == "retroarch") else {
        return Ok(p.core_path.clone().unwrap_or_default());
    };
    let plain = name.to_ascii_lowercase().ends_with("_libretro.dll") && !name.contains(['\\', '/', ':']);
    let path = Path::new(&retroarch::find_cores(exe).dir).join(name);
    if !plain || !path.is_file() {
        return Err("The core chosen for this game was not found. Pick another with Play with….".into());
    }
    Ok(path.to_string_lossy().into_owned())
}
fn plan(copy: &Copy, profiles: &[Profile]) -> Result<Launch, String> {
    let e = copy
        .emulation
        .as_ref()
        .ok_or("This emulated copy has no launch configuration.")?;
    let p = profile(profiles, &e.profile_id)?;
    if !p.serves(&e.platform) {
        return Err(
            "The profile's console changed. Update this game's emulator in Game Details.".into(),
        );
    }
    let exe = check_profile(p)?;
    let game = content(&e.game_path, &e.platform, &p.extensions)?;
    let core = regular_path(Path::new(&core_path(e, p, &exe)?));
    let game = regular_path(&game);
    let placeholders = regex::Regex::new(r"\{(game|core)\}").unwrap();
    let args: Vec<_> = p
        .arguments
        .iter()
        .map(|a| {
            placeholders
                .replace_all(a, |caps: &regex::Captures| {
                    if &caps[1] == "game" {
                        game.clone()
                    } else {
                        core.clone()
                    }
                })
                .into_owned()
        })
        .collect();
    if args.iter().map(String::len).sum::<usize>() > 30000 {
        return Err("The launch arguments are too long.".into());
    }
    let directory = match p.working_dir.as_deref().filter(|d| !d.is_empty()) {
        Some(dir) if Path::new(dir).is_dir() => PathBuf::from(dir),
        Some(_) => return Err("The emulator's working folder was not found. Check it in Settings.".into()),
        None => exe
            .parent()
            .ok_or("The emulator has no working folder")?
            .to_path_buf(),
    };
    Ok(Launch {
        executable: exe,
        args,
        directory,
    })
}
impl Launch {
    fn command(&self) -> Command {
        let mut command = Command::new(&self.executable);
        command.args(&self.args).current_dir(&self.directory);
        command
    }
}
/// The program, arguments and folder a launch of this copy uses, without starting it.
pub fn launch_plan(copy: &Copy, db: &Connection) -> Result<Launch, String> {
    let settings = settings(db)?;
    let mut plan = plan(copy, &settings.emulators)?;
    if let Some(e) = copy.emulation.as_ref() {
        if profile(&settings.emulators, &e.profile_id)?.kind == "retroarch" {
            let look = e.look.clone().or_else(|| saves::system_look(settings.extras.as_ref(), &e.platform));
            plan.args.splice(0..0, saves::look_args(&plan.executable, look.as_deref())?);
        }
    }
    Ok(plan)
}
/// The emulator program a copy runs in, for timing its sessions.
pub fn executable(copy: &Copy, db: &Connection) -> Option<std::path::PathBuf> {
    let settings = settings(db).ok()?;
    Some(plan(copy, &settings.emulators).ok()?.command().get_program().into())
}
/// A one-off choice from Play with…, which is not saved.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct With {
    pub profile_id: String,
    pub core: Option<String>,
}
pub fn launch(
    copy: &Copy,
    save_slot: Option<i32>,
    with: Option<With>,
    db: &Connection,
) -> Result<String, String> {
    let settings = settings(db)?;
    let mut copy = copy.clone();
    if let (Some(with), Some(e)) = (with, copy.emulation.as_mut()) {
        e.profile_id = with.profile_id;
        e.core = with.core;
    }
    let copy = &copy;
    let mut plan = plan(copy, &settings.emulators)?;
    if let Some(slot) = save_slot {
        let id = copy.emulation.as_ref().map(|e| e.profile_id.as_str()).unwrap_or_default();
        if profile(&settings.emulators, id)?.kind != "retroarch" {
            return Err("Starting from a save state works with RetroArch profiles.".into());
        }
        plan.args.splice(0..0, saves::resume_args(slot)?);
    }
    if let Some(e) = copy.emulation.as_ref() {
        if profile(&settings.emulators, &e.profile_id)?.kind == "retroarch" {
            let look = e.look.clone().or_else(|| saves::system_look(settings.extras.as_ref(), &e.platform));
            plan.args.splice(0..0, saves::look_args(&plan.executable, look.as_deref())?);
        }
    }
    // Looked up before the emulator starts, so the message reflects this launch.
    let warnings = saves::status(copy, db).warnings;
    plan.command().spawn().map_err(|_| {
        "The emulator could not start. Check its executable and dependencies in Settings."
    })?;
    Ok(match warnings.first() {
        Some(warning) => format!("Launch request sent to the emulator. {warning}"),
        None => "Launch request sent to the emulator.".into(),
    })
}
pub(crate) fn copy_for(p: &Profile, path: &str, id: String, platform: Option<&str>) -> Result<Copy, String> {
    check_profile(p)?;
    let platform = platform.unwrap_or(&p.platform);
    if !p.serves(platform) {
        return Err("This emulator profile is not set up for that console.".into());
    }
    let game = content(path, platform, &p.extensions)?;
    Ok(Copy {
        install_size_bytes: Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .filter(|e| {
                [
                    "iso", "chd", "cso", "pbp", "gcm", "rvz", "wbfs", "wud", "wux", "wua", "nsp",
                    "xci", "nsz", "xcz",
                ]
                .contains(&e.to_ascii_lowercase().as_str())
            })
            .and_then(|_| std::fs::metadata(path).ok())
            .filter(|m| m.is_file())
            .map(|m| m.len()),
        id: id.clone(),
        source: "emulated".into(),
        source_id: id,
        installed: true,
        executable: None,
        install_path: if Path::new(path).is_dir() {
            Path::new(path)
                .canonicalize()
                .ok()
                .as_deref()
                .map(regular_path)
        } else {
            game.parent().map(regular_path)
        },
        launch_url: None,
        available: Some(true),
        ownership: None,
        store_page: None,
        arguments: None,
        emulation: Some(EmulatedCopy {
            retro_achievements_game_id: None,
            platform: platform.to_string(),
            profile_id: p.id.clone(),
            game_path: regular_path(&game),
            core: None,
            look: None,
        }),
    })
}
#[tauri::command]
pub fn add_emulated(input: Input, state: State<'_, AppState>) -> Result<Game, String> {
    let title = input.title.trim();
    if title.is_empty() || title.len() > 300 {
        return Err("Enter a game title (up to 300 characters).".into());
    }
    let db = state.db.lock().map_err(crate::err)?;
    let s = settings(&db)?;
    let p = profile(&s.emulators, &input.profile_id)?;
    let id = format!("emulated:{}", uuid::Uuid::new_v4());
    let copy = copy_for(p, &input.game_path, id.clone(), input.platform.as_deref())?;
    let path = &copy.emulation.as_ref().unwrap().game_path;
    let mut query = db.prepare("SELECT data FROM games").map_err(crate::err)?;
    for data in query
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(crate::err)?
    {
        if let Ok(g) = serde_json::from_str::<Game>(&data.map_err(crate::err)?) {
            if g.copies.iter().any(|c| {
                c.emulation.as_ref().is_some_and(|e| {
                    e.platform == copy.emulation.as_ref().unwrap().platform && e.game_path.eq_ignore_ascii_case(path)
                })
            }) {
                return Err("This game file is already in your library. Change its emulator in Game Details.".into());
            }
        }
    }
    Ok(crate::discovery::base(id, title.into(), copy))
}
#[tauri::command]
pub fn update_emulated(
    game_id: String,
    copy_id: String,
    profile_id: String,
    game_path: String,
    platform: Option<String>,
    state: State<'_, AppState>,
) -> Result<Copy, String> {
    let db = state.db.lock().map_err(crate::err)?;
    let s = settings(&db)?;
    let p = profile(&s.emulators, &profile_id)?;
    let data: String = db
        .query_row("SELECT data FROM games WHERE id=?1", [game_id], |r| {
            r.get(0)
        })
        .map_err(|_| "Game no longer found in your library")?;
    let game: Game = serde_json::from_str(&data).map_err(crate::err)?;
    if !game
        .copies
        .iter()
        .any(|c| c.id == copy_id && c.source == "emulated")
    {
        return Err("This emulated copy is no longer in your library.".into());
    }
    let previous=game.copies.iter().find(|c|c.id==copy_id).unwrap();
    let mut updated=copy_for(p, &game_path, copy_id, platform.as_deref())?;
    retain_achievement_link(previous,&mut updated);
    Ok(updated)
}
fn retain_achievement_link(previous:&Copy,updated:&mut Copy) {
    if let (Some(old),Some(new))=(previous.emulation.as_ref(),updated.emulation.as_mut()) {
        if old.platform==new.platform && old.game_path.eq_ignore_ascii_case(&new.game_path) {new.retro_achievements_game_id=old.retro_achievements_game_id;new.look=old.look.clone();}
        if old.profile_id==new.profile_id {new.core=old.core.clone();}
    }
}
#[tauri::command]
pub async fn choose_emulated_file(platform: String, extensions: Option<Vec<String>>) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dialog = rfd::FileDialog::new().set_title("Choose a game image or boot file");
        let custom = extensions.unwrap_or_default();
        let custom: Vec<&str> = custom.iter().map(String::as_str).collect();
        let filter = if custom.is_empty() { self::extensions(&platform) } else { &custom[..] };
        let dialog = if filter.is_empty() {
            dialog
        } else {
            dialog.add_filter("Game files", filter)
        };
        dialog.pick_file().map(|p| p.to_string_lossy().into_owned())
    })
    .await
    .map_err(crate::err)
}
#[tauri::command]
pub async fn choose_emulator_core() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Choose a RetroArch core")
            .add_filter("Libretro core", &["dll"])
            .pick_file()
            .map(|p| p.to_string_lossy().into_owned())
    })
    .await
    .map_err(crate::err)
}

/// Official download pages, opened by emulator id so the app never opens an arbitrary address.
const EMULATOR_SITES: &[(&str, &str)] = &[
    ("duckstation", "https://www.duckstation.org/"),
    ("pcsx2", "https://pcsx2.net/downloads/"),
    ("rpcs3", "https://rpcs3.net/download"),
    ("shadps4", "https://shadps4.net/"),
    ("switch", "https://eden-emu.dev/"),
    ("ryujinx", "https://git.ryujinx.app/ryubing/ryujinx"),
    ("dolphin", "https://dolphin-emu.org/download/"),
    ("cemu", "https://cemu.info/"),
    ("retroarch", "https://www.retroarch.com/?page=platforms"),
    ("mesen", "https://github.com/SourMesen/Mesen2/releases"),
    ("snes9x", "https://www.snes9x.com/"),
    ("project64", "https://www.pj64-emu.com/"),
    ("mgba", "https://mgba.io/downloads.html"),
    ("melonds", "https://melonds.kuribo64.net/"),
    ("azahar", "https://azahar-emu.org/"),
    ("blastem", "https://www.retrodev.com/blastem/"),
    ("flycast", "https://github.com/flyinghead/flycast/releases"),
    ("ppsspp", "https://www.ppsspp.org/download/"),
    ("xemu", "https://xemu.app/"),
    ("xenia", "https://xenia.jp/"),
];
#[tauri::command]
pub fn open_emulator_site(kind: String) -> Result<(), String> {
    let url = EMULATOR_SITES
        .iter()
        .find(|(id, _)| *id == kind)
        .map(|(_, url)| *url)
        .ok_or("No official website is listed for this emulator.")?;
    crate::open_uri(url)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn emulator_changes_keep_matching_achievement_links_but_new_roms_do_not() {
        let previous:Copy=serde_json::from_value(serde_json::json!({"id":"rom","source":"emulated","sourceId":"rom","installed":true,"emulation":{"platform":"ps2","profileId":"old","gamePath":"D:/game.chd","retroAchievementsGameId":42}})).unwrap();
        let mut next=previous.clone();next.emulation.as_mut().unwrap().retro_achievements_game_id=None;next.emulation.as_mut().unwrap().profile_id="new".into();
        retain_achievement_link(&previous,&mut next);assert_eq!(next.emulation.as_ref().unwrap().retro_achievements_game_id,Some(42));
        next.emulation.as_mut().unwrap().retro_achievements_game_id=None;next.emulation.as_mut().unwrap().game_path="D:/other.chd".into();
        retain_achievement_link(&previous,&mut next);assert_eq!(next.emulation.as_ref().unwrap().retro_achievements_game_id,None);
    }
    struct Fixture {
        root: PathBuf,
        exe: PathBuf,
    }
    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "slop-emulation-{}-{}",
                std::process::id(),
                uuid::Uuid::new_v4()
            ));
            std::fs::create_dir_all(&root).unwrap();
            let exe = root.join("Emulator with spaces.exe");
            std::fs::write(&exe, b"dummy file; never execute").unwrap();
            Self { root, exe }
        }
        fn profile(&self, platform: &str, kind: &str, args: &[&str]) -> Profile {
            Profile {
                id: format!("{platform}-{kind}"),
                name: kind.into(),
                platform: platform.into(),
                kind: kind.into(),
                executable: self.exe.to_string_lossy().into(),
                core_path: None,
                arguments: args.iter().map(|a| a.to_string()).collect(),
                extra_platforms: vec![],
                extensions: vec![],
                working_dir: None,
            }
        }
        fn file(&self, name: &str) -> PathBuf {
            let path = self.root.join(name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(&path, b"homebrew test fixture").unwrap();
            path
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let target = self.root.canonicalize().unwrap();
            assert!(target.starts_with(std::env::temp_dir().canonicalize().unwrap()));
            std::fs::remove_dir_all(target).unwrap();
        }
    }
    #[test]
    fn every_console_builds_a_literal_direct_argv_with_spaces_and_unicode() {
        let f = Fixture::new();
        for (console, kind, ext, args) in [
            ("ps1", "duckstation", "chd", vec!["-batch", "--", "{game}"]),
            ("ps2", "pcsx2", "iso", vec!["-batch", "--", "{game}"]),
            ("ps3", "rpcs3", "bin", vec!["--no-gui", "{game}"]),
            ("ps4", "shadps4", "bin", vec!["-g", "{game}"]),
            ("switch", "switch", "nsp", vec!["-g", "{game}"]),
            ("switch", "ryujinx", "xci", vec!["{game}"]),
            ("gamecube", "dolphin", "rvz", vec!["-b", "-e", "{game}"]),
            ("wiiu", "cemu", "wua", vec!["-g", "{game}"]),
        ] {
            let p = f.profile(console, kind, &args);
            let file = f.file(&format!("{console}/Game & friend's 日本語.{ext}"));
            let c = copy_for(&p, file.to_str().unwrap(), "future".into(), None).unwrap();
            let launch = plan(&c, &[p.clone()]).unwrap();
            assert_eq!(
                launch.args.last().unwrap(),
                &regular_path(&file.canonicalize().unwrap())
            );
            assert_eq!(launch.args.len(), args.len());
            assert_eq!(launch.directory, f.root.canonicalize().unwrap());
            assert_eq!(launch.executable, f.exe.canonicalize().unwrap());
            assert!(plan(&c, &[]).unwrap_err().contains("missing"));
            let mut changed = p;
            changed.platform = "other".into();
            assert!(plan(&c, &[changed]).is_err());
        }
    }
    #[test]
    fn retroarch_core_changes_and_literal_placeholder_names_are_supported() {
        let f = Fixture::new();
        let core = f.file("core.dll");
        let game = f.file("Game {core} & spaces.chd");
        let mut p = f.profile("ps1", "retroarch", &["-L", "{core}", "{game}"]);
        p.core_path = Some(core.to_string_lossy().into());
        let c = copy_for(&p, game.to_str().unwrap(), "new".into(), None).unwrap();
        let first = plan(&c, &[p.clone()]).unwrap();
        assert_eq!(first.args[2], regular_path(&game.canonicalize().unwrap()));
        assert!(first.args[2].contains("{core}"));
        let other = f.file("new core.dll");
        p.core_path = Some(other.to_string_lossy().into());
        assert!(plan(&c, &[p.clone()]).unwrap().args[1].contains("new core.dll"));
        std::fs::remove_file(other).unwrap();
        assert!(plan(&c, &[p]).is_err());
    }
    #[test]
    fn installed_folders_resolve_boot_files_and_bad_paths_fail_without_fallback_launch() {
        let f = Fixture::new();
        let eboot = f.file("PS3/PS3_GAME/USRDIR/EBOOT.BIN");
        assert_eq!(
            content(f.root.join("PS3").to_str().unwrap(), "ps3", &[]).unwrap(),
            eboot.canonicalize().unwrap()
        );
        let ps4 = f.file("PS4/eboot.bin");
        assert_eq!(
            content(f.root.join("PS4").to_str().unwrap(), "ps4", &[]).unwrap(),
            ps4.canonicalize().unwrap()
        );
        let rpx = f.file("WiiU/code/game.rpx");
        assert_eq!(
            content(f.root.join("WiiU").to_str().unwrap(), "wiiu", &[]).unwrap(),
            rpx.canonicalize().unwrap()
        );
        f.file("WiiU/code/ambiguous.rpx");
        assert!(content(f.root.join("WiiU").to_str().unwrap(), "wiiu", &[]).is_err());
        assert!(content("relative.iso", "ps2", &[]).is_err());
        assert!(content(f.exe.to_str().unwrap(), "other", &[]).is_err());
        assert!(content(f.root.join("missing.chd").to_str().unwrap(), "ps1", &[]).is_err());
    }
    #[test]
    fn invalid_profiles_and_unsupported_platform_combinations_are_rejected() {
        let f = Fixture::new();
        let mut p = f.profile("ps4", "retroarch", &["{game}"]);
        assert!(validate_profiles(&[p.clone()]).is_err());
        p = f.profile("ps1", "duckstation", &["{unknown}"]);
        assert!(validate_profiles(&[p.clone()]).is_err());
        p.arguments = vec!["--".into(), "{game}".into()];
        assert!(validate_profiles(&[p.clone(), p.clone()]).is_err());
        p.executable = "relative.exe".into();
        assert!(check_profile(&p).is_err());
    }
    #[test]
    #[ignore = "Requires the harmless compiled emulator-recorder fixture"]
    fn real_process_receives_literal_game_arguments() {
        let f = Fixture::new();
        let recorder = PathBuf::from(
            std::env::var_os("SLOP_EMU_RECORDER")
                .expect("Compile scripts/fixtures/emulator-recorder.rs and set SLOP_EMU_RECORDER"),
        );
        let core = f.file("core.dll");
        for (platform, kind, ext, args) in [
            ("ps1", "duckstation", "chd", vec!["-batch", "--", "{game}"]),
            ("ps2", "pcsx2", "iso", vec!["-batch", "--", "{game}"]),
            ("ps3", "rpcs3", "bin", vec!["--no-gui", "{game}"]),
            ("ps4", "shadps4", "bin", vec!["-g", "{game}"]),
            ("switch", "switch", "nsp", vec!["-g", "{game}"]),
            ("switch", "ryujinx", "xci", vec!["{game}"]),
            ("gamecube", "dolphin", "rvz", vec!["-b", "-e", "{game}"]),
            ("wiiu", "cemu", "wua", vec!["-g", "{game}"]),
            ("ps1", "retroarch", "chd", vec!["-L", "{core}", "{game}"]),
        ] {
            let output = f.root.join(format!("{kind}.txt"));
            let game = f.file(&format!("{kind}/Friend's game & 日本語.{ext}"));
            let mut p = f.profile(platform, kind, &args);
            p.executable = recorder.to_string_lossy().into();
            if kind == "retroarch" {
                p.core_path = Some(core.to_string_lossy().into());
            }
            p.arguments
                .splice(0..0, ["--record".into(), output.to_string_lossy().into()]);
            let copy = copy_for(&p, game.to_str().unwrap(), "recorded".into(), None).unwrap();
            let launch = plan(&copy, &[p]).unwrap();
            assert!(launch.command().status().unwrap().success());
            let text = std::fs::read_to_string(output).unwrap();
            let lines: Vec<_> = text.lines().collect();
            assert_eq!(lines[0], regular_path(&launch.directory));
            assert_eq!(&lines[1..], &launch.args[2..]);
        }
    }
    #[test]
    fn legacy_settings_and_saved_emulated_copies_roundtrip() {
        let f = Fixture::new();
        let p = f.profile("ps1", "duckstation", &["{game}"]);
        let game = f.file("Future.chd");
        let c = copy_for(&p, game.to_str().unwrap(), "future".into(), None).unwrap();
        let restored: Copy = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(restored.emulation.unwrap().profile_id, p.id);
        let settings: Settings = serde_json::from_value(
            serde_json::json!({"coverSize":176,"theme":"dark","startInstalled":false,"steamId":""}),
        )
        .unwrap();
        assert!(settings.emulators.is_empty());
    }
    #[test]
    fn custom_emulators_serve_several_consoles_with_their_own_file_types_and_folder() {
        let f = Fixture::new();
        let mut p = f.profile("nes", "custom", &["--fast", "{game}"]);
        p.extra_platforms = vec!["snes".into(), "gb".into()];
        p.extensions = vec!["abc".into()];
        p.working_dir = Some(f.root.to_string_lossy().into());
        validate_profiles(&[p.clone()]).unwrap();
        let rom = f.file("Mine.ABC");
        let copy = copy_for(&p, rom.to_str().unwrap(), "x".into(), Some("snes")).unwrap();
        assert_eq!(copy.emulation.as_ref().unwrap().platform, "snes");
        let launch = plan(&copy, &[p.clone()]).unwrap();
        assert_eq!(launch.directory, f.root);
        assert!(copy_for(&p, rom.to_str().unwrap(), "x".into(), Some("ps1")).is_err());
        let other = f.file("Mine.nes");
        assert!(copy_for(&p, other.to_str().unwrap(), "x".into(), None).is_err());
        p.extensions = vec!["bad ext".into()];
        assert!(validate_profiles(&[p.clone()]).is_err());
        p.extensions.clear();
        p.extra_platforms = vec!["nonsense".into()];
        assert!(validate_profiles(&[p]).is_err());
    }
}
