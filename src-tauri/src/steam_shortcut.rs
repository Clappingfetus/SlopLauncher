//! "Send to Steam": adds a game to Steam's own library as a non-Steam shortcut.
//!
//! Steam keeps these in `userdata/<account>/config/shortcuts.vdf` (binary VDF)
//! and their artwork in `userdata/<account>/config/grid/<appid>*.png`. Steam
//! rewrites the file from memory when it exits, so nothing is written while it
//! runs. Every other entry in the file is preserved exactly, and the file is
//! backed up before each change.
use std::path::{Path, PathBuf};

const TAG: &str = "SlopLauncher";

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Map(Vec<(Vec<u8>, Node)>),
    Str(Vec<u8>),
    Int(u32),
    /// Other fixed-size values, kept byte for byte.
    Raw(u8, Vec<u8>),
}

fn cstring(bytes: &[u8], at: &mut usize) -> Result<Vec<u8>, String> {
    let end = bytes[*at..]
        .iter()
        .position(|b| *b == 0)
        .ok_or("Steam's shortcut file ends unexpectedly")?;
    let value = bytes[*at..*at + end].to_vec();
    *at += end + 1;
    Ok(value)
}
fn fixed(bytes: &[u8], at: &mut usize, n: usize) -> Result<Vec<u8>, String> {
    let value = bytes
        .get(*at..*at + n)
        .ok_or("Steam's shortcut file ends unexpectedly")?
        .to_vec();
    *at += n;
    Ok(value)
}
fn map(bytes: &[u8], at: &mut usize, depth: usize) -> Result<Vec<(Vec<u8>, Node)>, String> {
    if depth > 16 {
        return Err("Steam's shortcut file is nested too deeply".into());
    }
    let mut entries = Vec::new();
    loop {
        let kind = *bytes.get(*at).ok_or("Steam's shortcut file ends unexpectedly")?;
        *at += 1;
        if kind == 8 {
            return Ok(entries);
        }
        let key = cstring(bytes, at)?;
        let node = match kind {
            0 => Node::Map(map(bytes, at, depth + 1)?),
            1 => Node::Str(cstring(bytes, at)?),
            2 => Node::Int(u32::from_le_bytes(fixed(bytes, at, 4)?.try_into().unwrap())),
            3 | 4 | 6 => Node::Raw(kind, fixed(bytes, at, 4)?),
            7 | 10 => Node::Raw(kind, fixed(bytes, at, 8)?),
            other => return Err(format!("Steam's shortcut file uses an unknown value type ({other})")),
        };
        entries.push((key, node));
    }
}
pub fn parse(bytes: &[u8]) -> Result<Vec<(Vec<u8>, Node)>, String> {
    let mut at = 0;
    let root = map(bytes, &mut at, 0)?;
    if at != bytes.len() {
        return Err("Steam's shortcut file has unexpected data after its end".into());
    }
    Ok(root)
}
fn write_map(entries: &[(Vec<u8>, Node)], out: &mut Vec<u8>) {
    for (key, node) in entries {
        out.push(match node {
            Node::Map(_) => 0,
            Node::Str(_) => 1,
            Node::Int(_) => 2,
            Node::Raw(kind, _) => *kind,
        });
        out.extend_from_slice(key);
        out.push(0);
        match node {
            Node::Map(inner) => write_map(inner, out),
            Node::Str(value) => {
                out.extend_from_slice(value);
                out.push(0);
            }
            Node::Int(value) => out.extend_from_slice(&value.to_le_bytes()),
            Node::Raw(_, value) => out.extend_from_slice(value),
        }
    }
    out.push(8);
}
pub fn serialize(root: &[(Vec<u8>, Node)]) -> Vec<u8> {
    let mut out = Vec::new();
    write_map(root, &mut out);
    out
}

fn lookup<'a>(entries: &'a [(Vec<u8>, Node)], key: &str) -> Option<&'a Node> {
    entries
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key.as_bytes()))
        .map(|(_, n)| n)
}
fn text(entries: &[(Vec<u8>, Node)], key: &str) -> String {
    match lookup(entries, key) {
        Some(Node::Str(v)) => String::from_utf8_lossy(v).into_owned(),
        _ => String::new(),
    }
}
fn s(value: &str) -> Node {
    Node::Str(value.as_bytes().to_vec())
}

/// What Steam should run for one game.
#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    pub name: String,
    pub exe: String,
    pub start_dir: String,
    pub options: String,
}

fn quote(path: &str) -> String {
    format!("\"{path}\"")
}
fn unquote(path: &str) -> &str {
    path.trim().trim_matches('"')
}
/// One argument as the Windows command line parser reads it back.
pub fn quote_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
        return arg.into();
    }
    let mut out = String::from("\"");
    let mut slashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(slashes * 2 + 1));
                out.push('"');
                slashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(slashes));
                out.push(c);
                slashes = 0;
            }
        }
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}
pub fn join_args(args: &[String]) -> String {
    args.iter().map(|a| quote_arg(a)).collect::<Vec<_>>().join(" ")
}
/// Steam's own identifier for a shortcut that has no app id of its own yet.
pub fn shortcut_id(quoted_exe: &str, name: &str) -> u32 {
    crc32fast::hash(format!("{quoted_exe}{name}").as_bytes()) | 0x8000_0000
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Added(u32),
    Renamed(u32),
    Unchanged(u32),
}
impl Outcome {
    pub fn id(&self) -> u32 {
        match self {
            Outcome::Added(i) | Outcome::Renamed(i) | Outcome::Unchanged(i) => *i,
        }
    }
}

fn has_tag(entry: &[(Vec<u8>, Node)]) -> bool {
    matches!(lookup(entry, "tags"), Some(Node::Map(tags))
        if tags.iter().any(|(_, t)| matches!(t, Node::Str(v) if v == TAG.as_bytes())))
}
fn entry_for(spec: &Spec, id: u32) -> Vec<(Vec<u8>, Node)> {
    let k = |name: &str| name.as_bytes().to_vec();
    vec![
        (k("appid"), Node::Int(id)),
        (k("AppName"), s(&spec.name)),
        (k("Exe"), s(&quote(&spec.exe))),
        (k("StartDir"), s(&quote(&spec.start_dir))),
        (k("icon"), s("")),
        (k("ShortcutPath"), s("")),
        (k("LaunchOptions"), s(&spec.options)),
        (k("IsHidden"), Node::Int(0)),
        (k("AllowDesktopConfig"), Node::Int(1)),
        (k("AllowOverlay"), Node::Int(1)),
        (k("OpenVR"), Node::Int(0)),
        (k("Devkit"), Node::Int(0)),
        (k("DevkitGameID"), s("")),
        (k("DevkitOverrideAppID"), Node::Int(0)),
        (k("LastPlayTime"), Node::Int(0)),
        (k("FlatpakAppID"), s("")),
        (k("tags"), Node::Map(vec![(k("0"), s(TAG))])),
    ]
}

/// Adds the shortcut, or finds the one SlopLauncher already made for the same
/// program and options, keeping its id (and so its artwork and collections).
/// Everything else in the file is left as it was.
pub fn upsert(root: &mut Vec<(Vec<u8>, Node)>, spec: &Spec) -> Result<Outcome, String> {
    let position = root
        .iter()
        .position(|(k, _)| k.eq_ignore_ascii_case(b"shortcuts"));
    let position = match position {
        Some(p) => p,
        None => {
            root.push((b"shortcuts".to_vec(), Node::Map(vec![])));
            root.len() - 1
        }
    };
    let Node::Map(list) = &mut root[position].1 else {
        return Err("Steam's shortcut list has an unexpected shape".into());
    };
    let quoted = quote(&spec.exe);
    let mut taken = Vec::new();
    for (_, node) in list.iter_mut() {
        let Node::Map(entry) = node else { continue };
        let id = match lookup(entry, "appid") {
            Some(Node::Int(i)) => Some(*i),
            _ => None,
        };
        taken.extend(id);
        let same = unquote(&text(entry, "Exe")).eq_ignore_ascii_case(unquote(&quoted))
            && text(entry, "LaunchOptions") == spec.options;
        if !same || !(has_tag(entry) || id == Some(shortcut_id(&quoted, &spec.name))) {
            continue;
        }
        let id = id.unwrap_or_else(|| shortcut_id(&quoted, &spec.name));
        if text(entry, "AppName") == spec.name {
            return Ok(Outcome::Unchanged(id));
        }
        for (key, value) in entry.iter_mut() {
            if key.eq_ignore_ascii_case(b"appname") {
                *value = s(&spec.name);
            }
        }
        return Ok(Outcome::Renamed(id));
    }
    let mut id = shortcut_id(&quoted, &spec.name);
    while taken.contains(&id) {
        id = (id.wrapping_add(1)) | 0x8000_0000;
    }
    let next = list
        .iter()
        .filter_map(|(k, _)| std::str::from_utf8(k).ok()?.parse::<usize>().ok())
        .max()
        .map_or(0, |n| n + 1);
    list.push((next.to_string().into_bytes(), Node::Map(entry_for(spec, id))));
    Ok(Outcome::Added(id))
}

pub fn steam_root() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam") {
            if let Ok(p) = k.get_value::<String, _>("SteamPath") {
                candidates.push(PathBuf::from(p));
            }
        }
    }
    if let Ok(p) = std::env::var("PROGRAMFILES(X86)") {
        candidates.push(PathBuf::from(p).join("Steam"));
    }
    candidates.into_iter().find(|p| p.join("userdata").is_dir())
}
/// The signed-in account's folder, else the one used most recently.
pub fn user_dir(root: &Path) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        let active = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey("Software\\Valve\\Steam\\ActiveProcess")
            .and_then(|k| k.get_value::<u32, _>("ActiveUser"))
            .unwrap_or(0);
        let dir = root.join("userdata").join(active.to_string());
        if active != 0 && dir.is_dir() {
            return Some(dir);
        }
    }
    std::fs::read_dir(root.join("userdata"))
        .ok()?
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_str()
                .is_some_and(|n| n != "0" && n.bytes().all(|b| b.is_ascii_digit()))
                && e.path().is_dir()
        })
        .max_by_key(|e| {
            std::fs::metadata(e.path().join("config"))
                .and_then(|m| m.modified())
                .ok()
        })
        .map(|e| e.path())
}

#[cfg(windows)]
pub fn steam_running() -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::Diagnostics::ToolHelp::*,
    };
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = false;
        let mut more = Process32FirstW(snapshot, &mut entry);
        while more != 0 && !found {
            let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            found = String::from_utf16_lossy(&entry.szExeFile[..len]).eq_ignore_ascii_case("steam.exe");
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
        found
    }
}
#[cfg(not(windows))]
pub fn steam_running() -> bool {
    false
}

fn stamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
/// Reads, changes and rewrites the shortcut file. The old file is copied
/// aside first, and the new one replaces it in a single rename.
pub fn write_shortcut(config: &Path, spec: &Spec) -> Result<Outcome, String> {
    let file = config.join("shortcuts.vdf");
    let mut root = match std::fs::read(&file) {
        Ok(bytes) => parse(&bytes)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
        Err(_) => return Err("Steam's shortcut file could not be read.".into()),
    };
    let outcome = upsert(&mut root, spec)?;
    if matches!(outcome, Outcome::Unchanged(_)) {
        return Ok(outcome);
    }
    if file.is_file() {
        let backup = config.join(format!("shortcuts.vdf.sloplauncher-backup-{}", stamp()));
        std::fs::copy(&file, &backup)
            .map_err(|_| "Could not back up Steam's shortcut file, so nothing was changed.")?;
        prune_backups(config);
    }
    std::fs::create_dir_all(config).map_err(|_| "Steam's config folder is not writable.")?;
    let temp = config.join("shortcuts.vdf.sloplauncher-new");
    std::fs::write(&temp, serialize(&root))
        .and_then(|_| std::fs::rename(&temp, &file))
        .map_err(|_| "Steam's shortcut file could not be written.")?;
    Ok(outcome)
}
fn prune_backups(config: &Path) {
    let Ok(read) = std::fs::read_dir(config) else { return };
    let mut backups: Vec<_> = read
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("shortcuts.vdf.sloplauncher-backup-"))
        .collect();
    backups.sort_by_key(|e| e.file_name());
    let excess = backups.len().saturating_sub(10);
    for old in backups.into_iter().take(excess) {
        let _ = std::fs::remove_file(old.path());
    }
}

/// Artwork for the grid folder. Existing files are left alone, so art chosen
/// inside Steam is never replaced.
pub fn write_grid(config: &Path, id: u32, cover: Option<&Path>, hero: Option<&Path>) -> Vec<String> {
    use image::{imageops::FilterType, DynamicImage};
    let grid = config.join("grid");
    let mut written = Vec::new();
    if std::fs::create_dir_all(&grid).is_err() {
        return written;
    }
    let open = |p: &Path| image::ImageReader::open(p).ok()?.with_guessed_format().ok()?.decode().ok();
    let save = |name: String, image: &DynamicImage, written: &mut Vec<String>| {
        let target = grid.join(&name);
        if !target.exists() && image.save_with_format(&target, image::ImageFormat::Png).is_ok() {
            written.push(name);
        }
    };
    let cover = cover.and_then(open);
    let hero = hero.and_then(open);
    if let Some(cover) = &cover {
        let fitted = if cover.height() > 900 { cover.resize(600, 900, FilterType::Lanczos3) } else { cover.clone() };
        save(format!("{id}p.png"), &fitted, &mut written);
    }
    if let Some(hero) = &hero {
        let fitted = if hero.width() > 1920 { hero.resize(1920, 620, FilterType::Lanczos3) } else { hero.clone() };
        save(format!("{id}_hero.png"), &fitted, &mut written);
    }
    // The wide capsule is cropped from the hero (or cover) to Steam's 920x430.
    if let Some(wide) = hero.as_ref().or(cover.as_ref()) {
        let scale = f64::max(920.0 / f64::from(wide.width()), 430.0 / f64::from(wide.height()));
        let (w, h) = (
            (f64::from(wide.width()) * scale).ceil() as u32,
            (f64::from(wide.height()) * scale).ceil() as u32,
        );
        let big = wide.resize_exact(w.max(920), h.max(430), FilterType::Lanczos3);
        let crop = big.crop_imm((big.width() - 920) / 2, (big.height() - 430) / 2, 920, 430);
        save(format!("{id}.png"), &crop, &mut written);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(name: &str) -> Spec {
        Spec {
            name: name.into(),
            exe: r"C:\Games\Cool Game\cool.exe".into(),
            start_dir: r"C:\Games\Cool Game".into(),
            options: "--windowed".into(),
        }
    }
    fn existing() -> Vec<u8> {
        let mut root = vec![(b"shortcuts".to_vec(), Node::Map(vec![]))];
        let a = Spec { name: "Silent Hill 4".into(), exe: r"C:\sh4.exe".into(), start_dir: r"C:\".into(), options: String::new() };
        upsert(&mut root, &a).unwrap();
        // Entries from other tools may use other key casing, extra keys and raw values.
        if let Node::Map(list) = &mut root[0].1 {
            if let Node::Map(entry) = &mut list[0].1 {
                entry[1].0 = b"appname".to_vec();
                entry.push((b"sortas".to_vec(), s("")));
                entry.push((b"odd".to_vec(), Node::Raw(7, vec![1, 2, 3, 4, 5, 6, 7, 8])));
            }
        }
        serialize(&root)
    }

    #[test]
    fn files_round_trip_byte_for_byte() {
        let bytes = existing();
        assert_eq!(serialize(&parse(&bytes).unwrap()), bytes);
    }
    #[test]
    fn truncated_or_unknown_files_are_refused_not_rewritten() {
        let bytes = existing();
        assert!(parse(&bytes[..bytes.len() - 3]).is_err());
        let mut odd = bytes.clone();
        odd[bytes.iter().position(|b| *b == 2).unwrap()] = 5;
        assert!(parse(&odd).is_err());
        let mut tail = bytes;
        tail.push(0);
        assert!(parse(&tail).is_err());
    }
    #[test]
    fn adding_keeps_every_existing_entry_and_is_repeatable() {
        let bytes = existing();
        let mut root = parse(&bytes).unwrap();
        let first = upsert(&mut root, &spec("Cool Game")).unwrap();
        assert!(matches!(first, Outcome::Added(id) if id & 0x8000_0000 != 0));
        let Node::Map(list) = &root[0].1 else { panic!() };
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].0, b"1");
        // The old entry is untouched, odd keys and all.
        let before = parse(&bytes).unwrap();
        let Node::Map(old) = &before[0].1 else { panic!() };
        assert_eq!(old[0], list[0]);
        let again = upsert(&mut root, &spec("Cool Game")).unwrap();
        assert_eq!(again, Outcome::Unchanged(first.id()));
        let Node::Map(list) = &root[0].1 else { panic!() };
        assert_eq!(list.len(), 2);
    }
    #[test]
    fn a_renamed_game_keeps_its_steam_id_and_artwork() {
        let mut root = vec![];
        let first = upsert(&mut root, &spec("Cool Game")).unwrap();
        let renamed = upsert(&mut root, &spec("Cool Game: Remastered")).unwrap();
        assert_eq!(renamed, Outcome::Renamed(first.id()));
        let Node::Map(list) = &root[0].1 else { panic!() };
        assert_eq!(list.len(), 1);
        let Node::Map(entry) = &list[0].1 else { panic!() };
        assert_eq!(text(entry, "AppName"), "Cool Game: Remastered");
    }
    #[test]
    fn other_tools_entries_are_not_adopted_or_changed() {
        let mut root = vec![];
        let theirs = Spec { options: "--other".into(), ..spec("Cool Game") };
        upsert(&mut root, &theirs).unwrap();
        // Same program, different options: a separate shortcut.
        assert!(matches!(upsert(&mut root, &spec("Cool Game")).unwrap(), Outcome::Added(_)));
    }
    #[test]
    fn arguments_are_quoted_for_windows() {
        assert_eq!(quote_arg("plain"), "plain");
        assert_eq!(quote_arg(r"C:\My Games\a.iso"), r#""C:\My Games\a.iso""#);
        assert_eq!(quote_arg(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(quote_arg(r"C:\dir with space\"), r#""C:\dir with space\\""#);
        assert_eq!(quote_arg(""), "\"\"");
    }
    #[test]
    fn writing_backs_up_and_only_adds() {
        let dir = std::env::temp_dir().join(format!("slop-steam-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let original = existing();
        std::fs::write(dir.join("shortcuts.vdf"), &original).unwrap();
        let outcome = write_shortcut(&dir, &spec("Cool Game")).unwrap();
        assert!(matches!(outcome, Outcome::Added(_)));
        let backup = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .find(|e| e.file_name().to_string_lossy().contains("backup"))
            .unwrap();
        assert_eq!(std::fs::read(backup.path()).unwrap(), original);
        let after = parse(&std::fs::read(dir.join("shortcuts.vdf")).unwrap()).unwrap();
        let Node::Map(list) = &after[0].1 else { panic!() };
        assert_eq!(list.len(), 2);
        // A repeat changes and backs up nothing.
        let files = std::fs::read_dir(&dir).unwrap().count();
        assert!(matches!(write_shortcut(&dir, &spec("Cool Game")).unwrap(), Outcome::Unchanged(_)));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), files);
        // A damaged file is never overwritten.
        std::fs::write(dir.join("shortcuts.vdf"), b"\0shortcuts\0\0").unwrap();
        assert!(write_shortcut(&dir, &spec("Another")).is_err());
        assert_eq!(std::fs::read(dir.join("shortcuts.vdf")).unwrap(), b"\0shortcuts\0\0");
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn grid_art_uses_steam_names_and_keeps_existing_files() {
        let dir = std::env::temp_dir().join(format!("slop-grid-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let cover = dir.join("cover.png");
        image::RgbImage::new(300, 450).save(&cover).unwrap();
        let hero = dir.join("hero.png");
        image::RgbImage::new(1920, 620).save(&hero).unwrap();
        let first = write_grid(&dir, 123, Some(&cover), Some(&hero));
        assert_eq!(first.len(), 3);
        for name in ["123p.png", "123_hero.png", "123.png"] {
            assert!(dir.join("grid").join(name).is_file());
        }
        let wide = image::open(dir.join("grid/123.png")).unwrap();
        assert_eq!((wide.width(), wide.height()), (920, 430));
        assert!(write_grid(&dir, 123, Some(&cover), Some(&hero)).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
