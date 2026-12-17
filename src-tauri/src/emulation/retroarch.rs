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

#[cfg(test)]
mod tests {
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
