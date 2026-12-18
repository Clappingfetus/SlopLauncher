# Arcade titles

Arcade ROM sets use short names (`sf2.zip`). SlopLauncher ships a table of those
names in `src-tauri/data/arcade-titles.tsv.gz` (about 0.5 MB) and uses it for
`.zip`/`.7z` files on the Arcade and Neo Geo systems: ROM folder scans, dropped
files and the add-game form. BIOS and device sets are left out of scans, and so
are CHD discs that belong to a zip beside their folder. Unknown names keep their
file name. It works offline; nothing is sent anywhere.

## Sources (current table)

- MAME 0.289 `-listxml`: `mame0289lx.zip` from
  <https://github.com/mamedev/mame/releases> (check it against `SHA256SUMS`).
  MAME is GPL-2.0-or-later.
- FinalBurn Neo `dats/FinalBurn Neo (ClrMame Pro XML, Arcade only).dat` from
  <https://github.com/libretro/FBNeo> at commit `88957b22`. Used only for names
  MAME lacks. FB Neo's licence forbids commercial use.

Only set names, titles and the BIOS/device flag are kept. SlopLauncher is not
affiliated with either project.

## Updating

Download and extract the two files, then run:

    node scripts/update-arcade-titles.mjs path/to/mame.xml "path/to/FinalBurn Neo (ClrMame Pro XML, Arcade only).dat"
