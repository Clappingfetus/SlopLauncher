//! Finds the cores installed next to a RetroArch program. Only file names are read.
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Cores {
    pub dir: String,
    /// Core file names such as `snes9x_libretro.dll`, sorted.
    pub cores: Vec<String>,
}

/// The cores folder: `libretro_directory` from retroarch.cfg when set, else `cores` beside the program.
fn cores_dir(exe_dir: &Path) -> PathBuf {
    let cfg = std::fs::read_to_string(exe_dir.join("retroarch.cfg")).unwrap_or_default();
    for line in cfg.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        if key.trim() != "libretro_directory" {
            continue;
        }
        let value = value.trim().trim_matches('"');
        // ":" at the start means "relative to the RetroArch folder".
        let path = match value.strip_prefix(':') {
            Some(rest) => exe_dir.join(rest.trim_start_matches(['\\', '/'])),
            None => PathBuf::from(value),
        };
        if !value.is_empty() && path.is_dir() {
            return path;
        }
    }
    exe_dir.join("cores")
}
pub fn find_cores(exe: &Path) -> Cores {
    let dir = cores_dir(exe.parent().unwrap_or(Path::new("")));
    let mut cores: Vec<String> = std::fs::read_dir(&dir)
        .map(|r| {
            r.flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.to_ascii_lowercase().ends_with("_libretro.dll"))
                .collect()
        })
        .unwrap_or_default();
    cores.sort_by_key(|n| n.to_ascii_lowercase());
    Cores { dir: dir.to_string_lossy().into_owned(), cores }
}
#[tauri::command]
pub async fn scan_retroarch_cores(executable: String) -> Result<Cores, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let exe = crate::validate_exe(&executable)?;
        Ok(find_cores(&exe))
    })
    .await
    .map_err(crate::err)?
}

/// Common places RetroArch is installed, checked by name only.
fn install_spots() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let mut roots: Vec<PathBuf> = vec![];
    for k in ["APPDATA", "LOCALAPPDATA"] {
        if let Some(p) = env(k) {
            roots.push(p.join("RetroArch"));
            roots.push(p.join("Programs").join("RetroArch"));
        }
    }
    for k in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(p) = env(k) {
            roots.push(p.join("RetroArch"));
            roots.push(p.join("Steam").join("steamapps").join("common").join("RetroArch"));
        }
    }
    if let Some(home) = env("USERPROFILE") {
        for d in ["", "Downloads", "Documents", "Desktop", "Emulators", "Emulation"] {
            for n in ["RetroArch", "RetroArch-Win64", "RetroArch-Win32"] {
                roots.push(home.join(d).join(n));
            }
        }
    }
    for drive in ['C', 'D', 'E', 'F', 'G'] {
        for n in ["RetroArch", "RetroArch-Win64", "Emulators\\RetroArch", "Emulation\\RetroArch", "Games\\RetroArch"] {
            roots.push(PathBuf::from(format!("{drive}:\\{n}")));
        }
    }
    let mut out: Vec<PathBuf> = vec![];
    for r in roots {
        for exe in ["retroarch.exe"] {
            let p = r.join(exe);
            if p.is_file() && !out.iter().any(|o| o.to_string_lossy().eq_ignore_ascii_case(&p.to_string_lossy())) {
                out.push(p);
            }
        }
    }
    out
}
#[tauri::command]
pub async fn detect_retroarch() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(|| install_spots().into_iter().map(|p| p.to_string_lossy().into_owned()).collect())
        .await
        .map_err(crate::err)
}

/// Program file names of the emulators SlopLauncher can run, by emulator id.
const KNOWN_PROGRAMS: &[(&str, &[&str])] = &[
    ("retroarch", &["retroarch.exe"]),
    ("duckstation", &["duckstation-qt-x64-releaseltcg.exe", "duckstation-qt.exe"]),
    ("pcsx2", &["pcsx2-qt.exe", "pcsx2.exe"]),
    ("rpcs3", &["rpcs3.exe"]),
    ("shadps4", &["shadps4.exe"]),
    ("dolphin", &["dolphin.exe"]),
    ("cemu", &["cemu.exe"]),
    ("mesen", &["mesen.exe"]),
    ("snes9x", &["snes9x-x64.exe", "snes9x.exe"]),
    ("project64", &["project64.exe"]),
    ("mgba", &["mgba-qt.exe", "mgba.exe"]),
    ("melonds", &["melonds.exe"]),
    ("azahar", &["azahar.exe"]),
    ("flycast", &["flycast.exe"]),
    ("ppsspp", &["ppssppwindows64.exe", "ppssppwindows.exe"]),
    ("xemu", &["xemu.exe"]),
    ("xenia", &["xenia.exe", "xenia_canary.exe"]),
    ("ryujinx", &["ryujinx.exe"]),
    ("switch", &["eden.exe"]),
];
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct FoundEmulator {
    pub kind: String,
    pub executable: String,
}
fn search_roots() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let mut roots = vec![];
    for k in ["APPDATA", "LOCALAPPDATA", "ProgramFiles", "ProgramFiles(x86)"] {
        roots.extend(env(k));
    }
    if let Some(l) = env("LOCALAPPDATA") {
        roots.push(l.join("Programs"));
    }
    if let Some(home) = env("USERPROFILE") {
        for d in ["", "Downloads", "Documents", "Desktop", "Emulators", "Emulation", "Games"] {
            roots.push(home.join(d));
        }
    }
    for drive in ['C', 'D', 'E', 'F', 'G'] {
        for d in ["", "Emulators", "Emulation", "Games", "Program Files"] {
            roots.push(PathBuf::from(format!("{drive}:\\{d}")));
        }
    }
    roots
}
/// Looks two folder levels deep in the usual places for known emulator programs. Names only.
pub fn find_emulators(roots: &[PathBuf]) -> Vec<FoundEmulator> {
    let mut out: Vec<FoundEmulator> = vec![];
    let mut visit = |dir: &Path| {
        let Ok(read) = std::fs::read_dir(dir) else { return };
        for e in read.flatten().take(400) {
            if !e.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            for (kind, names) in KNOWN_PROGRAMS {
                if names.contains(&name.as_str()) {
                    let exe = e.path().to_string_lossy().into_owned();
                    if !out.iter().any(|f| f.kind == *kind) && !out.iter().any(|f| f.executable.eq_ignore_ascii_case(&exe)) {
                        out.push(FoundEmulator { kind: kind.to_string(), executable: exe });
                    }
                }
            }
        }
    };
    for root in roots {
        visit(root);
        let Ok(read) = std::fs::read_dir(root) else { continue };
        for sub in read.flatten().take(300).filter(|e| e.file_type().is_ok_and(|t| t.is_dir())) {
            visit(&sub.path());
            let Ok(inner) = std::fs::read_dir(sub.path()) else { continue };
            for deeper in inner.flatten().take(100).filter(|e| e.file_type().is_ok_and(|t| t.is_dir())) {
                visit(&deeper.path());
            }
        }
    }
    out
}
#[tauri::command]
pub async fn detect_emulators() -> Result<Vec<FoundEmulator>, String> {
    tauri::async_runtime::spawn_blocking(|| find_emulators(&search_roots())).await.map_err(crate::err)
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_known_emulators_two_levels_down() {
        let root = std::env::temp_dir().join(format!("slop-find-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("Emus").join("Duck")).unwrap();
        std::fs::write(root.join("Emus").join("Duck").join("DuckStation-Qt-x64-ReleaseLTCG.exe"), "x").unwrap();
        std::fs::write(root.join("Emus").join("notes.exe"), "x").unwrap();
        let found = super::find_emulators(&[root.clone()]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, "duckstation");
        let _ = std::fs::remove_dir_all(root);
    }
    use super::*;
    #[test]
    fn lists_only_core_dlls_from_the_default_or_configured_folder() {
        let root = std::env::temp_dir().join(format!("slop-ra-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("cores")).unwrap();
        for f in ["snes9x_libretro.dll", "Mgba_libretro.dll", "readme.txt", "other.dll"] {
            std::fs::write(root.join("cores").join(f), "x").unwrap();
        }
        let found = find_cores(&root.join("retroarch.exe"));
        assert_eq!(found.cores, vec!["Mgba_libretro.dll", "snes9x_libretro.dll"]);
        std::fs::create_dir_all(root.join("mycores")).unwrap();
        std::fs::write(root.join("mycores").join("nestopia_libretro.dll"), "x").unwrap();
        std::fs::write(root.join("retroarch.cfg"), "libretro_directory = \":\\mycores\"\n").unwrap();
        assert_eq!(find_cores(&root.join("retroarch.exe")).cores, vec!["nestopia_libretro.dll"]);
        let _ = std::fs::remove_dir_all(root);
    }
}
