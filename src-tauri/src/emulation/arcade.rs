//! Arcade ROM sets are named with short codes ("sf2.zip"). The titles behind
//! them ship with the app, built from the MAME and FinalBurn Neo game lists.
//! See docs/ARCADE-TITLES.md.
use super::roms::clean_title;
use std::{collections::HashMap, io::Read, path::Path, sync::OnceLock};

const DATA: &[u8] = include_bytes!("../../data/arcade-titles.tsv.gz");

#[derive(Debug, PartialEq, Eq)]
pub enum Set {
    /// BIOS and device files sit beside games in a ROM set but are not games.
    Support,
    /// `variant` is the region or revision, such as "World 910522".
    Game { title: String, variant: Option<String> },
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static TEXT: OnceLock<String> = OnceLock::new();
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let text = TEXT.get_or_init(|| {
            let mut text = String::new();
            // A test reads every line, so a damaged table cannot ship unnoticed.
            let _ = flate2::read::GzDecoder::new(DATA).read_to_string(&mut text);
            text
        });
        text.lines().filter_map(|l| l.split_once('\t')).collect()
    })
}

pub fn uses_set_names(platform: &str) -> bool {
    matches!(platform, "arcade" | "neogeo")
}

/// The set a zipped ROM (or a set's folder name) stands for, if it is a known one.
pub fn lookup(name: &str) -> Option<Set> {
    let full = *table().get(name.to_ascii_lowercase().as_str())?;
    if full.is_empty() {
        return Some(Set::Support);
    }
    // "Title / Other title (World)": the first name is the one stores and IGDB know.
    let title = clean_title(full.split(" / ").next().unwrap_or(full));
    let variant = full
        .ends_with(')')
        .then(|| full.rfind('(').map(|i| full[i + 1..full.len() - 1].trim().to_string()))
        .flatten()
        .filter(|v| !v.is_empty());
    Some(Set::Game { title, variant })
}

/// The set behind a file on an arcade system. Only archives are named by set code.
pub fn for_file(platform: &str, file: &Path) -> Option<Set> {
    let zipped = file
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("zip") || x.eq_ignore_ascii_case("7z"));
    if !uses_set_names(platform) || !zipped {
        return None;
    }
    lookup(file.file_stem()?.to_str()?)
}

/// A CHD disc in a set's own folder ("kinst/kinst.chd") belongs to "kinst.zip" beside that folder.
pub fn is_part_of_set(platform: &str, file: &Path) -> bool {
    if !uses_set_names(platform) || !file.extension().is_some_and(|x| x.eq_ignore_ascii_case("chd")) {
        return false;
    }
    let Some(folder) = file.parent() else { return false };
    let (Some(name), Some(beside)) = (folder.file_name().and_then(|n| n.to_str()), folder.parent()) else {
        return false;
    };
    ["zip", "7z"].iter().any(|x| beside.join(format!("{name}.{x}")).is_file())
}

/// The proper title for a chosen file, for the add-game form.
#[tauri::command]
pub fn arcade_title(path: String, platform: String) -> Option<String> {
    match for_file(&platform, Path::new(&path))? {
        Set::Game { title, .. } => Some(title),
        Set::Support => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn title(name: &str) -> Option<String> {
        match lookup(name)? {
            Set::Game { title, .. } => Some(title),
            Set::Support => None,
        }
    }
    #[test]
    fn short_names_resolve_and_support_files_are_marked() {
        assert_eq!(
            lookup("SF2"),
            Some(Set::Game {
                title: "Street Fighter II: The World Warrior".into(),
                variant: Some("World 910522".into())
            })
        );
        assert_eq!(title("mslug").as_deref(), Some("Metal Slug - Super Vehicle-001"));
        assert!(!title("kof98").unwrap().contains(" / "));
        assert_eq!(lookup("neogeo"), Some(Set::Support));
        assert_eq!(lookup("qsound"), Some(Set::Support));
        assert_eq!(lookup("not a real set"), None);
        assert!(table().len() > 50_000);
    }
    #[test]
    fn only_archives_on_arcade_systems_are_renamed() {
        assert!(for_file("arcade", Path::new("sf2.ZIP")).is_some());
        assert!(for_file("neogeo", Path::new("mslug.7z")).is_some());
        assert!(for_file("snes", Path::new("sf2.zip")).is_none());
        assert!(for_file("arcade", Path::new("sf2.chd")).is_none());
    }
}
