//! Turns on an emulator's own RetroAchievements switch. Only the on/off setting is
//! written; the emulator keeps its own sign-in, which this launcher never sees.
use super::{profile, settings};
use crate::AppState;
use std::path::{Path, PathBuf};
use tauri::State;

/// Sets `key = "value"` in a RetroArch style config, keeping every other line.
pub fn set_cfg(text: &str, key: &str, value: &str) -> String {
    let line = format!("{key} = \"{value}\"");
    let mut found = false;
    let mut out: Vec<String> = text
        .lines()
        .map(|l| {
            if l.split('=').next().is_some_and(|k| k.trim() == key) && l.contains('=') {
                found = true;
                line.clone()
            } else {
                l.to_string()
            }
        })
        .collect();
    if !found {
        out.push(line);
    }
    out.join("\n") + "\n"
}
/// Sets `key = value` inside `[section]` of an INI file, adding either when missing.
pub fn set_ini(text: &str, section: &str, key: &str, value: &str) -> String {
    let header = format!("[{section}]");
    let mut out: Vec<String> = vec![];
    let (mut in_section, mut done, mut seen) = (false, false, false);
    for l in text.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            if in_section && !done {
                out.push(format!("{key} = {value}"));
                done = true;
            }
            in_section = t.eq_ignore_ascii_case(&header);
            seen |= in_section;
        } else if in_section && !done && t.split('=').next().is_some_and(|k| k.trim() == key) && t.contains('=') {
            out.push(format!("{key} = {value}"));
            done = true;
            continue;
        }
        out.push(l.to_string());
    }
    if in_section && !done {
        out.push(format!("{key} = {value}"));
        done = true;
    }
    if !seen && !done {
        out.push(header);
        out.push(format!("{key} = {value}"));
    }
    out.join("\n") + "\n"
}
fn documents() -> Vec<PathBuf> {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
    vec![home.join("Documents"), home.join("OneDrive").join("Documents")]
}
fn candidates(kind: &str, exe: &Path) -> Vec<(PathBuf, &'static str)> {
    let dir = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    match kind {
        "retroarch" => vec![(dir.join("retroarch.cfg"), "cfg"), (appdata.join("RetroArch").join("retroarch.cfg"), "cfg")],
        "duckstation" => std::iter::once((dir.join("settings.ini"), "duck"))
            .chain(documents().into_iter().map(|d| (d.join("DuckStation").join("settings.ini"), "duck")))
            .collect(),
        "pcsx2" => std::iter::once((dir.join("inis").join("PCSX2.ini"), "pcsx2"))
            .chain(documents().into_iter().map(|d| (d.join("PCSX2").join("inis").join("PCSX2.ini"), "pcsx2")))
            .collect(),
        _ => vec![],
    }
}
/// Emulators this can switch on.
pub fn supported(kind: &str) -> bool {
    matches!(kind, "retroarch" | "duckstation" | "pcsx2")
}
#[tauri::command]
pub fn enable_emulator_achievements(profile_id: String, state: State<'_, AppState>) -> Result<String, String> {
    let (kind, exe) = {
        let db = state.db.lock().map_err(crate::err)?;
        let s = settings(&db)?;
        let p = profile(&s.emulators, &profile_id)?;
        (p.kind.clone(), PathBuf::from(&p.executable))
    };
    if !supported(&kind) {
        return Err("Turn on RetroAchievements in this emulator's own settings.".into());
    }
    let Some((path, style)) = candidates(&kind, &exe).into_iter().find(|(p, _)| p.is_file()) else {
        return Err("This emulator has no settings file yet. Open it once, close it, then try again.".into());
    };
    let text = std::fs::read_to_string(&path).map_err(|_| "The emulator's settings file could not be read.".to_string())?;
    let next = match style {
        "cfg" => set_cfg(&text, "cheevos_enable", "true"),
        "duck" => set_ini(&text, "Cheevos", "Enabled", "true"),
        _ => set_ini(&text, "Achievements", "Enabled", "true"),
    };
    if next != text {
        let backup = path.with_extension(format!("{}.sloplauncher.bak", path.extension().and_then(|e| e.to_str()).unwrap_or("txt")));
        if !backup.exists() {
            let _ = std::fs::copy(&path, &backup);
        }
        std::fs::write(&path, next).map_err(|_| "The emulator's settings file could not be saved. Close the emulator and try again.".to_string())?;
    }
    Ok("RetroAchievements is switched on. Sign in once inside the emulator with your RetroAchievements account; close it first if it was open, or it may undo the change.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cfg_and_ini_edits_keep_other_settings() {
        assert_eq!(set_cfg("a = \"1\"\ncheevos_enable = \"false\"\n", "cheevos_enable", "true"), "a = \"1\"\ncheevos_enable = \"true\"\n");
        assert_eq!(set_cfg("a = \"1\"", "cheevos_enable", "true"), "a = \"1\"\ncheevos_enable = \"true\"\n");
        assert_eq!(set_ini("[A]\nx = 1\n[Cheevos]\nEnabled = false\nUser = me\n[B]\ny = 2\n", "Cheevos", "Enabled", "true"), "[A]\nx = 1\n[Cheevos]\nEnabled = true\nUser = me\n[B]\ny = 2\n");
        assert_eq!(set_ini("[Cheevos]\nUser = me\n[B]\n", "Cheevos", "Enabled", "true"), "[Cheevos]\nUser = me\nEnabled = true\n[B]\n");
        assert_eq!(set_ini("[B]\ny = 2\n", "Cheevos", "Enabled", "true"), "[B]\ny = 2\n[Cheevos]\nEnabled = true\n");
    }
}
