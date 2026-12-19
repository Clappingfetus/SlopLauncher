//! RetroAchievements identifies a game by an MD5 of particular bytes of its
//! file, different for each kind of system. These follow rcheevos `src/hash`.
//! Game files are only read.
use crate::retroachievements::{rom_hash, HASHED, MAX_ROM};
use flate2::read::{DeflateDecoder, GzDecoder};
use md5::{Digest, Md5};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

const DISCS: &[&str] = &["ps1", "ps2", "psp", "dreamcast"];

pub fn supported(platform: &str) -> bool {
    platform == "arcade" || DISCS.contains(&platform) || HASHED.contains(&platform)
}

fn hex(hash: Md5) -> String {
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn extension(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// Arcade sets are known by their file name, not their contents.
fn arcade_hash(path: &Path) -> Option<String> {
    let mut name = path.file_stem()?.to_string_lossy().into_owned();
    let folder = path.parent().and_then(|p| p.file_name()).map(|f| f.to_string_lossy().to_ascii_lowercase());
    const SYSTEMS: &[&str] = &[
        "nes", "fds", "sms", "msx", "ngp", "pce", "chf", "sgx", "tg16", "msx1", "neocd", "coleco", "sg1000", "genesis",
        "gamegear", "megadriv", "pcengine", "channelf", "spectrum", "megadrive", "supergrafx", "zxspectrum",
        "mastersystem", "colecovision",
    ];
    if let Some(folder) = folder.filter(|f| SYSTEMS.contains(&f.as_str())) {
        name = format!("{folder}_{name}");
    }
    Some(hex(Md5::new().chain_update(name.as_bytes())))
}

fn read_capped(reader: impl Read) -> Option<Vec<u8>> {
    let mut data = vec![];
    reader.take(MAX_ROM + 1).read_to_end(&mut data).ok()?;
    (data.len() as u64 <= MAX_ROM).then_some(data)
}

/// The game inside a zip: its largest file that is not a note or picture.
fn unzip(path: &Path) -> Option<Vec<u8>> {
    let mut zip = zip::ZipArchive::new(File::open(path).ok()?).ok()?;
    let mut best: Option<(usize, u64)> = None;
    for index in 0..zip.len().min(2000) {
        let entry = zip.by_index_raw(index).ok()?;
        let ext = extension(Path::new(entry.name()));
        if entry.is_dir() || ["txt", "nfo", "diz", "md", "jpg", "png", "dat", "xml", "url"].contains(&ext.as_str()) {
            continue;
        }
        if best.is_none_or(|(_, size)| entry.size() > size) {
            best = Some((index, entry.size()));
        }
    }
    let entry = zip.by_index(best?.0).ok()?;
    let data = read_capped(entry);
    data
}

// ---- Disc images -------------------------------------------------------------

/// 2048-byte data sectors of a disc, addressed by their place on the disc.
trait Sectors {
    fn sector(&mut self, lba: u64) -> Option<Vec<u8>>;
}

/// Where the data sits inside a raw 2352-byte CD frame; 0 for a cooked one.
fn data_offset(frame: &[u8]) -> usize {
    let sync = frame.len() > 16 && frame[0] == 0 && frame[11] == 0 && frame[1..11].iter().all(|b| *b == 0xff);
    match sync {
        false => 0,
        true if frame[15] == 2 => 24,
        true => 16,
    }
}

fn read_at(file: &mut File, offset: u64, length: usize) -> Option<Vec<u8>> {
    let mut data = vec![0; length];
    file.seek(SeekFrom::Start(offset)).ok()?;
    file.read_exact(&mut data).ok()?;
    Some(data)
}

/// A plain .iso, or a .bin of raw frames.
struct Flat {
    file: File,
    frame: u64,
    skip: u64,
}

impl Flat {
    fn open(path: &Path) -> Option<Self> {
        let mut file = File::open(path).ok()?;
        let skip = data_offset(&read_at(&mut file, 0, 24)?) as u64;
        Some(Self { file, frame: if skip == 0 { 2048 } else { 2352 }, skip })
    }
}

impl Sectors for Flat {
    fn sector(&mut self, lba: u64) -> Option<Vec<u8>> {
        read_at(&mut self.file, lba.checked_mul(self.frame)? + self.skip, 2048)
    }
}

/// Compressed ISO, as PSP and PS2 libraries often use.
struct Cso {
    file: File,
    block: u64,
    align: u8,
}

impl Cso {
    fn open(path: &Path) -> Option<Self> {
        let mut file = File::open(path).ok()?;
        let header = read_at(&mut file, 0, 24)?;
        let block = u32::from_le_bytes(header[16..20].try_into().ok()?) as u64;
        (&header[..4] == b"CISO" && header[20] <= 1 && block >= 2048 && block <= 65536 && block % 2048 == 0)
            .then_some(Self { file, block, align: header[21].min(16) })
    }
}

impl Sectors for Cso {
    fn sector(&mut self, lba: u64) -> Option<Vec<u8>> {
        let at = lba.checked_mul(2048)?;
        let entries = read_at(&mut self.file, 24 + (at / self.block) * 4, 8)?;
        let first = u32::from_le_bytes(entries[..4].try_into().ok()?);
        let next = u32::from_le_bytes(entries[4..].try_into().ok()?);
        let start = u64::from(first & 0x7fff_ffff) << self.align;
        let end = u64::from(next & 0x7fff_ffff) << self.align;
        let inside = (at % self.block) as usize;
        if first & 0x8000_0000 != 0 {
            return read_at(&mut self.file, start + inside as u64, 2048);
        }
        let packed = read_at(&mut self.file, start, usize::try_from(end.checked_sub(start)?).ok()?.min(131_072))?;
        let mut block = vec![];
        DeflateDecoder::new(&packed[..]).take(self.block).read_to_end(&mut block).ok()?;
        block.get(inside..inside + 2048).map(<[u8]>::to_vec)
    }
}

/// A gzipped ISO only reads forward, so stepping back starts it again.
struct Gz {
    path: PathBuf,
    stream: GzDecoder<File>,
    at: u64,
}

impl Sectors for Gz {
    fn sector(&mut self, lba: u64) -> Option<Vec<u8>> {
        let want = lba.checked_mul(2048)?;
        if want < self.at {
            self.stream = GzDecoder::new(File::open(&self.path).ok()?);
            self.at = 0;
        }
        std::io::copy(&mut (&mut self.stream).take(want - self.at), &mut std::io::sink()).ok()?;
        let mut data = vec![0; 2048];
        self.stream.read_exact(&mut data).ok()?;
        self.at = want + 2048;
        Some(data)
    }
}

struct Track {
    lba: u64,
    frame: u64,
    frames: u64,
}

struct ChdDisc {
    chd: chd::Chd<std::io::BufReader<File>>,
    tracks: Vec<Track>,
    unit: u64,
    packed: Vec<u8>,
    hunk: Vec<u8>,
    loaded: Option<u32>,
}

impl ChdDisc {
    fn open(path: &Path) -> Option<Self> {
        let mut chd = chd::Chd::open(std::io::BufReader::new(File::open(path).ok()?), None).ok()?;
        let entries: Vec<chd::metadata::Metadata> = chd.metadata_refs().try_into().ok()?;
        let mut tracks = vec![];
        let (mut lba, mut frame) = (0u64, 0u64);
        for text in entries.iter().map(|e| String::from_utf8_lossy(&e.value)) {
            let field = |name: &str| {
                text.split_whitespace().find_map(|part| part.strip_prefix(name)?.strip_prefix(':'))
            };
            let (Some(number), Some(frames)) = (field("TRACK"), field("FRAMES").and_then(|v| v.parse::<u64>().ok())) else {
                continue;
            };
            // A GD-ROM's high-density area always starts here.
            if number == "3" && text.contains("PAD:") {
                lba = 45_000;
            }
            let pregap = field("PREGAP")
                .and_then(|v| v.parse::<u64>().ok())
                .filter(|_| field("PGTYPE").is_some_and(|t| t.starts_with('V')))
                .unwrap_or(0);
            tracks.push(Track { lba, frame: frame + pregap, frames: frames.saturating_sub(pregap) });
            lba += frames;
            frame += frames.div_ceil(4) * 4;
        }
        let unit = u64::from(chd.header().unit_bytes());
        // A DVD image has no track list: one run of plain sectors.
        if tracks.is_empty() {
            tracks.push(Track { lba: 0, frame: 0, frames: chd.header().unit_count() });
        }
        (unit >= 2048).then(|| Self { hunk: chd.get_hunksized_buffer(), chd, tracks, unit, packed: vec![], loaded: None })
    }
}

impl Sectors for ChdDisc {
    fn sector(&mut self, lba: u64) -> Option<Vec<u8>> {
        let track = self.tracks.iter().find(|t| lba >= t.lba && lba < t.lba + t.frames)?;
        let byte = (track.frame + lba - track.lba).checked_mul(self.unit)?;
        let size = u64::from(self.chd.header().hunk_size());
        let number = u32::try_from(byte / size).ok()?;
        if self.loaded != Some(number) {
            self.chd.hunk(number).ok()?.read_hunk_in(&mut self.packed, &mut self.hunk).ok()?;
            self.loaded = Some(number);
        }
        let frame = self.hunk.get((byte % size) as usize..(byte % size + self.unit) as usize)?;
        let skip = if self.unit > 2048 { data_offset(frame) } else { 0 };
        frame.get(skip..skip + 2048).map(<[u8]>::to_vec)
    }
}

/// The first data file a cue sheet names.
fn cue_data_file(path: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut file = None;
    for line in text.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("FILE ") {
            let name = match rest.strip_prefix('"') {
                Some(quoted) => quoted.split('"').next()?,
                None => rest.split_whitespace().next()?,
            };
            file = Some(path.parent()?.join(name));
        } else if line.starts_with("TRACK ") && !line.ends_with("AUDIO") {
            return file;
        }
    }
    None
}

fn open_disc(path: &Path) -> Option<Box<dyn Sectors>> {
    Some(match extension(path).as_str() {
        "iso" | "bin" | "img" => Box::new(Flat::open(path)?),
        "cue" => Box::new(Flat::open(&cue_data_file(path)?)?),
        "cso" => Box::new(Cso::open(path)?),
        "gz" => Box::new(Gz { path: path.into(), stream: GzDecoder::new(File::open(path).ok()?), at: 0 }),
        "chd" => Box::new(ChdDisc::open(path)?),
        _ => return None,
    })
}

/// Start sector and size of a file in the ISO 9660 volume beginning at `base`.
fn find(disc: &mut dyn Sectors, base: u64, path: &str) -> Option<(u64, u64)> {
    let volume = disc.sector(base + 16)?;
    if &volume[..6] != b"\x01CD001" {
        return None;
    }
    let number = |d: &[u8], at: usize| Some(u64::from(u32::from_le_bytes(d.get(at..at + 4)?.try_into().ok()?)));
    let (mut lba, mut size) = (number(&volume, 158)?, number(&volume, 166)?);
    for part in path.split('\\').filter(|p| !p.is_empty()) {
        let mut next = None;
        'folder: for index in 0..size.div_ceil(2048).min(256) {
            let data = disc.sector(lba + index)?;
            let mut at = 0;
            while at + 34 <= data.len() && data[at] != 0 {
                let length = data[at] as usize;
                let name = data.get(at + 33..at + 33 + data[at + 32] as usize)?;
                let name = name.split(|b| *b == b';').next()?;
                if name.eq_ignore_ascii_case(part.as_bytes()) {
                    next = Some((number(&data, at + 2)?, number(&data, at + 10)?));
                    break 'folder;
                }
                at += length;
            }
        }
        (lba, size) = next?;
    }
    Some((lba, size))
}

fn file_bytes(disc: &mut dyn Sectors, lba: u64, size: u64) -> Option<Vec<u8>> {
    let size = size.min(MAX_ROM) as usize;
    let mut data = Vec::with_capacity(size + 2048);
    let mut at = lba;
    while data.len() < size {
        data.extend(disc.sector(at)?);
        at += 1;
    }
    data.truncate(size);
    Some(data)
}

/// The program named by `BOOT = cdrom:\NAME;1` (PS1) or `BOOT2 = cdrom0:\...` (PS2).
fn boot_name(config: &str, key: &str, device: &str) -> Option<String> {
    config.match_indices(key).find_map(|(at, _)| {
        let rest = config[at + key.len()..].trim_start().strip_prefix('=')?.trim_start();
        let rest = rest.strip_prefix(device).unwrap_or(rest).trim_start_matches('\\');
        let name: String = rest.chars().take_while(|c| !c.is_whitespace() && *c != ';').take(63).collect();
        (!name.is_empty()).then_some(name)
    })
}

fn playstation(disc: &mut dyn Sectors, two: bool) -> Option<String> {
    let (key, device) = if two { ("BOOT2", "cdrom0:") } else { ("BOOT", "cdrom:") };
    let named = find(disc, 0, "SYSTEM.CNF").and_then(|(lba, size)| {
        let config = file_bytes(disc, lba, size.min(2047))?;
        boot_name(&String::from_utf8_lossy(&config), key, device)
    });
    let name = match named {
        Some(name) => name,
        None if !two => "PSX.EXE".into(),
        None => return None,
    };
    let (lba, mut size) = find(disc, 0, &name)?;
    if !two {
        let head = disc.sector(lba)?;
        if &head[..7] == b"PS-X EX" {
            size = u64::from(u32::from_le_bytes(head[28..32].try_into().ok()?)) + 2048;
        }
    }
    let program = file_bytes(disc, lba, size)?;
    Some(hex(Md5::new().chain_update(name.as_bytes()).chain_update(&program)))
}

fn psp(disc: &mut dyn Sectors) -> Option<String> {
    let mut hash = Md5::new();
    for name in ["PSP_GAME\\PARAM.SFO", "PSP_GAME\\SYSDIR\\EBOOT.BIN"] {
        let (lba, size) = find(disc, 0, name)?;
        hash.update(file_bytes(disc, lba, size)?);
    }
    Some(hex(hash))
}

fn dreamcast(disc: &mut dyn Sectors) -> Option<String> {
    const HIGH: u64 = 45_000;
    let start = disc.sector(HIGH)?;
    if &start[..16] != b"SEGA SEGAKATANA " {
        return None;
    }
    let name: String = start[96..112].iter().take_while(|b| !b.is_ascii_whitespace() && **b != 0).map(|b| *b as char).collect();
    if name.is_empty() {
        return None;
    }
    let (lba, size) = find(disc, HIGH, &name)?;
    let program = file_bytes(disc, lba, size)?;
    Some(hex(Md5::new().chain_update(&start[..256]).chain_update(&program)))
}

fn disc_hash(platform: &str, path: &Path) -> Option<String> {
    if extension(path) == "pbp" {
        // Only PSP hashes the package itself; a PS1 one would need unpacking.
        return (platform == "psp").then(|| read_capped(File::open(path).ok()?)).flatten().map(|d| hex(Md5::new().chain_update(d)));
    }
    let mut disc = open_disc(path)?;
    match platform {
        "ps1" => playstation(disc.as_mut(), false),
        "ps2" => playstation(disc.as_mut(), true),
        "psp" => psp(disc.as_mut()),
        "dreamcast" => dreamcast(disc.as_mut()),
        _ => None,
    }
}

/// The hash of one game file, or None when this system or file type cannot be read.
pub fn hash_file(platform: &str, path: &Path) -> Option<String> {
    // A playlist stands for its first disc.
    if extension(path) == "m3u" {
        let text = std::fs::read_to_string(path).ok()?;
        let first = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'))?;
        let disc = path.parent()?.join(first);
        return (extension(&disc) != "m3u").then(|| hash_file(platform, &disc)).flatten();
    }
    if platform == "arcade" {
        return arcade_hash(path);
    }
    if DISCS.contains(&platform) {
        return disc_hash(platform, path);
    }
    let data = match extension(path).as_str() {
        "zip" => unzip(path)?,
        _ => read_capped(File::open(path).ok()?)?,
    };
    rom_hash(platform, &data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("slop-hash-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn entry(name: &str, lba: u32, size: u32) -> Vec<u8> {
        let mut record = vec![0u8; 33 + name.len() + (name.len() + 1) % 2];
        record[0] = record.len() as u8;
        record[2..6].copy_from_slice(&lba.to_le_bytes());
        record[10..14].copy_from_slice(&size.to_le_bytes());
        record[32] = name.len() as u8;
        record[33..33 + name.len()].copy_from_slice(name.as_bytes());
        record
    }

    /// A tiny disc: volume at 16, root folder at 18, files from 19.
    fn iso(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut image = vec![0u8; 2048 * (19 + files.len())];
        image[16 * 2048..16 * 2048 + 6].copy_from_slice(b"\x01CD001");
        image[16 * 2048 + 158..16 * 2048 + 162].copy_from_slice(&18u32.to_le_bytes());
        image[16 * 2048 + 166..16 * 2048 + 170].copy_from_slice(&2048u32.to_le_bytes());
        let mut at = 18 * 2048;
        for (i, (name, data)) in files.iter().enumerate() {
            let record = entry(name, 19 + i as u32, data.len() as u32);
            image[at..at + record.len()].copy_from_slice(&record);
            at += record.len();
            let start = (19 + i) * 2048;
            image[start..start + data.len()].copy_from_slice(data);
        }
        image
    }

    fn md5_of(parts: &[&[u8]]) -> String {
        let mut hash = Md5::new();
        parts.iter().for_each(|p| hash.update(p));
        hex(hash)
    }

    #[test]
    fn playstation_discs_hash_the_program_name_and_contents() {
        let dir = folder("psx");
        let config = b"BOOT = cdrom:\\SLUS_000.01;1\r\n".to_vec();
        let program = b"not really a program".to_vec();
        let image = iso(&[("SYSTEM.CNF;1", config), ("SLUS_000.01;1", program.clone())]);
        std::fs::write(dir.join("game.iso"), &image).unwrap();
        let expected = md5_of(&[b"SLUS_000.01", &program]);
        assert_eq!(hash_file("ps1", &dir.join("game.iso")), Some(expected.clone()));
        // The same disc as raw frames behind a cue sheet and a playlist.
        let raw: Vec<u8> = image
            .chunks(2048)
            .flat_map(|data| {
                let mut frame = vec![0u8; 2352];
                frame[1..11].fill(0xff);
                frame[15] = 2;
                frame[24..24 + 2048].copy_from_slice(data);
                frame
            })
            .collect();
        std::fs::write(dir.join("game.bin"), raw).unwrap();
        std::fs::write(dir.join("game.cue"), "FILE \"game.bin\" BINARY\n  TRACK 01 MODE2/2352\n").unwrap();
        std::fs::write(dir.join("game.m3u"), "game.cue\n").unwrap();
        assert_eq!(hash_file("ps1", &dir.join("game.m3u")), Some(expected));
        let mut gz = flate2::write::GzEncoder::new(File::create(dir.join("game.gz")).unwrap(), Default::default());
        gz.write_all(&image).unwrap();
        gz.finish().unwrap();
        // PS2 reads a different key, so this PS1 disc is not mistaken for one.
        assert_eq!(hash_file("ps2", &dir.join("game.gz")), None);
        assert_eq!(boot_name("BOOT2 = cdrom0:\\SLUS_2;1", "BOOT", "cdrom:"), None);
        assert_eq!(boot_name("BOOT2 = cdrom0:\\SLUS_2;1", "BOOT2", "cdrom0:").as_deref(), Some("SLUS_2"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn zipped_cartridges_and_arcade_names_are_hashed() {
        let dir = folder("zip");
        let mut zip = zip::ZipWriter::new(File::create(dir.join("game.zip")).unwrap());
        zip.start_file("readme.txt", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(&[1; 4096]).unwrap();
        zip.start_file("game.nes", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(b"NES\x1a\0\0\0\0\0\0\0\0\0\0\0\0abc").unwrap();
        zip.finish().unwrap();
        assert_eq!(hash_file("nes", &dir.join("game.zip")).as_deref(), Some("900150983cd24fb0d6963f7d28e17f72"));
        assert_eq!(hash_file("arcade", Path::new(r"D:\arcade\abc.zip")).as_deref(), Some("900150983cd24fb0d6963f7d28e17f72"));
        assert_eq!(arcade_hash(Path::new(r"D:\NES\mario.zip")), Some(md5_of(&[b"nes_mario"])));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore = "reads the game files in this PC's library"]
    fn live_hashes_read_only() {
        let library = PathBuf::from(std::env::var_os("APPDATA").unwrap()).join(r"com.sloplauncher.desktop\library.sqlite3");
        let db = rusqlite::Connection::open_with_flags(library, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let mut query = db.prepare("SELECT data FROM games").unwrap();
        let mut seen = std::collections::BTreeMap::<(String, String), Vec<PathBuf>>::new();
        for raw in query.query_map([], |r| r.get::<_, String>(0)).unwrap().flatten() {
            let Ok(game) = serde_json::from_str::<crate::Game>(&raw) else { continue };
            for e in game.copies.into_iter().filter_map(|c| c.emulation) {
                let path = PathBuf::from(&e.game_path);
                let list = seen.entry((e.platform, extension(&path))).or_default();
                if list.len() < 3 {
                    list.push(path);
                }
            }
        }
        for ((platform, ext), paths) in seen {
            let start = std::time::Instant::now();
            let ok = paths.iter().filter(|p| hash_file(&platform, p).is_some()).count();
            println!("{platform} {ext}: {ok}/{} in {:?}", paths.len(), start.elapsed());
        }
    }
}
