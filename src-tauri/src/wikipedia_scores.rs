//! Magazine and website scores from the review table in a game's Wikipedia article.
//! Only the score table is read; no article text is stored.
use crate::{providers::json_response, AppState, Game};
use serde_json::{json, Value};

const API: &str = "https://en.wikipedia.org/w/api.php";

/// Names a system goes by in articles and in the platform tags of score tables.
fn platform_names(platform: &str) -> &'static [&'static str] {
    match platform {
        "nes" => &["NES", "Nintendo Entertainment System", "Famicom", "FDS"],
        "snes" => &["SNES", "Super NES", "Super Nintendo", "Super Famicom", "Super Nintendo Entertainment System"],
        "n64" => &["N64", "Nintendo 64"],
        "gamecube" => &["GameCube", "GC", "GCN", "NGC"],
        "wii" => &["Wii"],
        "wiiu" => &["Wii U", "WiiU"],
        "switch" => &["Nintendo Switch", "Switch", "NS"],
        "gb" => &["Game Boy", "GB"],
        "gbc" => &["Game Boy Color", "GBC"],
        "gba" => &["Game Boy Advance", "GBA"],
        "nds" => &["Nintendo DS", "DS", "NDS"],
        "n3ds" => &["Nintendo 3DS", "3DS"],
        "ps1" => &["PlayStation", "PS1", "PSX", "PS"],
        "ps2" => &["PlayStation 2", "PS2"],
        "ps3" => &["PlayStation 3", "PS3"],
        "ps4" => &["PlayStation 4", "PS4"],
        "psp" => &["PlayStation Portable", "PSP"],
        "xbox" => &["Xbox", "XB"],
        "xbox360" => &["Xbox 360", "X360", "360"],
        "genesis" => &["Genesis", "Mega Drive", "GEN", "MD", "SMD"],
        "mastersystem" => &["Master System", "SMS"],
        "gamegear" => &["Game Gear", "GG"],
        "segacd" => &["Sega CD", "Mega-CD", "SCD"],
        "sega32x" => &["32X"],
        "saturn" => &["Saturn", "SAT"],
        "dreamcast" => &["Dreamcast", "DC", "SDC"],
        "pcengine" => &["TurboGrafx-16", "PC Engine", "TG16"],
        "neogeo" => &["Neo Geo", "Neo-Geo"],
        "arcade" => &["Arcade", "ARC"],
        "atari2600" => &["Atari 2600"],
        "atari7800" => &["Atari 7800"],
        "lynx" => &["Lynx"],
        "jaguar" => &["Jaguar"],
        "3do" => &["3DO"],
        "c64" => &["Commodore 64", "C64"],
        "amiga" => &["Amiga"],
        "msx" => &["MSX"],
        "colecovision" => &["ColecoVision"],
        "intellivision" => &["Intellivision"],
        "wonderswan" => &["WonderSwan"],
        "virtualboy" => &["Virtual Boy"],
        "ngp" => &["Neo Geo Pocket"],
        "pc" => &["PC", "Windows", "Microsoft Windows", "WIN"],
        _ => &[],
    }
}
const ALL_PLATFORMS: &[&str] = &[
    "nes", "snes", "n64", "gamecube", "wii", "wiiu", "switch", "gb", "gbc", "gba", "nds", "n3ds",
    "ps1", "ps2", "ps3", "ps4", "psp", "xbox", "xbox360", "genesis", "mastersystem", "gamegear",
    "segacd", "sega32x", "saturn", "dreamcast", "pcengine", "neogeo", "arcade", "atari2600",
    "atari7800", "lynx", "jaguar", "3do", "c64", "amiga", "msx", "colecovision", "intellivision",
    "wonderswan", "virtualboy", "ngp", "pc",
];

/// Score table keys and the publication each one stands for.
const PUBLICATIONS: &[(&str, &str)] = &[
    ("MC", "Metacritic"), ("GR", "GameRankings"), ("OC", "OpenCritic"),
    ("Fam", "Famitsu"), ("EGM", "Electronic Gaming Monthly"), ("Edge", "Edge"),
    ("GI", "Game Informer"), ("GSpot", "GameSpot"), ("IGN", "IGN"),
    ("NP", "Nintendo Power"), ("NLife", "Nintendo Life"), ("EuroG", "Eurogamer"),
    ("GameFan", "GameFan"), ("GamePro", "GamePro"), ("GPro", "GamePro"),
    ("CVG", "Computer and Video Games"), ("GRadar", "GamesRadar+"), ("GSpy", "GameSpy"),
    ("GameRev", "GameRevolution"), ("Allgame", "AllGame"), ("PSM", "PSM"), ("OPM", "Official PlayStation Magazine"),
    ("OXM", "Official Xbox Magazine"), ("NWR", "Nintendo World Report"), ("GMaster", "GameMaster"),
    ("MMG", "Mean Machines"), ("RPGFan", "RPGFan"), ("Destruct", "Destructoid"), ("PA", "Play"),
];

fn key(title: &str) -> String {
    let title = title.to_lowercase().replace('&', " and ");
    let words: String = title
        .chars()
        .filter(|c| *c != '\'' && *c != '\u{2019}')
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let mut words: Vec<&str> = words.split_whitespace().collect();
    // "Legend of Zelda, The" and "The Legend of Zelda" are one title.
    words.retain(|w| *w != "the");
    words.join("")
}
/// An article title without its "(video game)" style ending.
fn plain_title(title: &str) -> &str {
    match title.rfind(" (") {
        Some(at) if title.ends_with(')') => &title[..at],
        _ => title,
    }
}
/// Search results that could be this game, the plain title first. A year or
/// "video game" ending is told apart later by the systems each article lists.
fn candidates(results: &[String], wanted: &[String]) -> Vec<String> {
    let mut matching: Vec<String> = results
        .iter()
        .filter(|r| wanted.iter().any(|w| key(plain_title(r)) == *w))
        .filter(|r| !r.ends_with(')') || r.ends_with("video game)") || r.ends_with("(game)"))
        .cloned()
        .collect();
    matching.sort_by_key(|r| r.ends_with(')'));
    matching.truncate(3);
    matching
}
/// Removes references and comments, and writes rating templates as plain scores.
fn clean(text: &str) -> String {
    let re = |p: &str| regex::Regex::new(p).unwrap();
    let text = re(r"(?s)<!--.*?-->").replace_all(text, "");
    let text = re(r"(?si)<ref[^>/]*/>").replace_all(&text, "");
    let text = re(r"(?si)<ref[^>]*>.*?</ref>").replace_all(&text, "");
    let text = re(r"(?i)\{\{(?:efn|sfn|refn)[^{}]*\}\}").replace_all(&text, "");
    re(r"(?i)\{\{rating\s*\|\s*([\d.]+)\s*\|\s*(\d+)[^{}]*\}\}")
        .replace_all(&text, "$1/$2")
        .into_owned()
}
/// The `name = value` fields of every review table. Later tables cover re-releases,
/// so only their system columns are kept.
fn review_fields(wikitext: &str) -> Vec<(String, String)> {
    let start = regex::Regex::new(r"(?i)\{\{\s*(?:video game reviews|vg reviews)\b").unwrap();
    start
        .find_iter(wikitext)
        .enumerate()
        .flat_map(|(n, found)| {
            table_fields(&wikitext[found.start()..])
                .into_iter()
                .filter(move |(k, _)| n == 0 || k.contains('_') || k.starts_with("rev"))
        })
        .collect()
}
fn table_fields(table: &str) -> Vec<(String, String)> {
    let (mut depth, mut links, mut field, mut fields) = (0i32, 0i32, String::new(), vec![]);
    let mut chars = table.chars().peekable();
    while let Some(c) = chars.next() {
        let next = chars.peek().copied();
        match (c, next) {
            ('{', Some('{')) => {
                depth += 1;
                chars.next();
                if depth > 1 {
                    field.push_str("{{");
                }
            }
            ('}', Some('}')) => {
                depth -= 1;
                chars.next();
                if depth == 0 {
                    fields.push(std::mem::take(&mut field));
                    break;
                }
                field.push_str("}}");
            }
            ('[', Some('[')) => {
                links += 1;
                chars.next();
                field.push_str("[[");
            }
            (']', Some(']')) => {
                links -= 1;
                chars.next();
                field.push_str("]]");
            }
            ('|', _) if depth == 1 && links == 0 => fields.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    fields
        .into_iter()
        .filter_map(|f| f.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().to_string())))
        .filter(|(_, v)| !v.is_empty())
        .collect()
}
/// Every system a passage names. Longer names are taken first, so that
/// "PlayStation 2" does not also count as "PlayStation".
fn systems_in(text: &str) -> Vec<&'static str> {
    let mut names: Vec<(&str, &str)> = ALL_PLATFORMS
        .iter()
        .flat_map(|p| platform_names(p).iter().map(move |n| (*n, *p)))
        .collect();
    names.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    // Later machines whose names contain an earlier one's.
    let later = regex::Regex::new(r"(?i)Xbox (?:One|Series)|PlayStation (?:5|Vita)|Switch 2").unwrap();
    let mut left = later.replace_all(text, " ").into_owned();
    let mut found = vec![];
    for (name, platform) in names {
        let pattern = format!(r"(?i)(^|[^A-Za-z0-9]){}($|[^A-Za-z0-9])", regex::escape(name));
        let Ok(re) = regex::Regex::new(&pattern) else { continue };
        if re.is_match(&left) {
            found.push(platform);
            left = re.replace_all(&left, "$1 $2").into_owned();
        }
    }
    found
}
/// The body of a video game's infobox; series and character boxes do not count.
fn infobox(text: &str) -> Option<&str> {
    let start = regex::Regex::new(r"(?i)\{\{\s*infobox video game\s*[|<\n]").unwrap().find(text)?.start();
    let mut depth = 0;
    for found in regex::Regex::new(r"\{\{|\}\}").unwrap().find_iter(&text[start..]) {
        depth += if found.as_str() == "{{" { 1 } else { -1 };
        if depth == 0 {
            return Some(&text[start..start + found.end()]);
        }
    }
    None
}
/// Which systems a "(SNES)" or "SNES:" style tag names, longest names first so
/// that "PlayStation 2" is not read as "PlayStation".
fn tagged(tag: &str) -> Vec<&'static str> {
    let tag = tag.trim();
    ALL_PLATFORMS
        .iter()
        .copied()
        .filter(|p| platform_names(p).iter().any(|n| n.eq_ignore_ascii_case(tag)))
        .collect()
}
/// The first score in a field that belongs to this system.
fn score_for(value: &str, platform: &str) -> Option<String> {
    let score = regex::Regex::new(r"\d+(?:\.\d+)?\s*(?:/\s*\d+|%)|\b[ABCDF][+\u{2212}-]?(?:$|[\s<|}])").unwrap();
    let tags = regex::Regex::new(r"\(([^()]{1,30})\)|\b([A-Z][A-Za-z0-9 -]{0,20}):|'''([^']{1,30})'''").unwrap();
    let marks: Vec<(usize, usize, Vec<&str>)> = tags
        .captures_iter(value)
        .filter_map(|c| {
            let inner = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3))?.as_str();
            let systems: Vec<&str> = inner.split(['/', ',']).flat_map(tagged).collect();
            let all = c.get(0)?;
            (!systems.is_empty()).then_some((all.start(), all.end(), systems))
        })
        .collect();
    let tidy = |m: regex::Match| {
        m.as_str()
            .trim_end_matches(['<', '|', '}'])
            .split_whitespace()
            .collect::<String>()
    };
    if marks.is_empty() {
        return score.find(value).map(tidy);
    }
    let found = marks.iter().position(|m| m.2.contains(&platform))?;
    let (start, end, _) = &marks[found];
    // Tags usually lead their score; otherwise the score leads its tag.
    if marks[0].0 > 0 && score.is_match(&value[..marks[0].0]) {
        let from = found.checked_sub(1).map_or(0, |i| marks[i].1);
        return score.find_iter(&value[from..*start]).last().map(tidy);
    }
    let to = marks.get(found + 1).map_or(value.len(), |m| m.0);
    score.find(&value[*end..to]).map(tidy)
}
/// A publication name written as a link or in italics.
fn publication(text: &str) -> String {
    let other = regex::Regex::new(r"\{\{\s*(?:ill|interlanguage link)\s*\|([^|}]+)[^{}]*\}\}").unwrap();
    let text = other.replace_all(text, "$1");
    let link = regex::Regex::new(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]").unwrap();
    link.replace_all(&text, "$1").replace("''", "").trim().chars().take(60).collect()
}
pub(crate) fn scores(wikitext: &str, platform: &str) -> Vec<Value> {
    let fields = review_fields(&clean(wikitext));
    let get = |name: &str| fields.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str());
    let mut found: Vec<(String, String)> = vec![];
    let mut add = |source: String, score: Option<String>| {
        if let Some(score) = score {
            if !source.is_empty() && !found.iter().any(|(s, _)| *s == source) {
                found.push((source, score));
            }
        }
    };
    for (name, value) in &fields {
        // Multi-system tables name a column per system, such as "IGN_SNES".
        let (base, column) = match name.split_once('_') {
            Some((base, column)) => (base, Some(column)),
            None => (name.as_str(), None),
        };
        if column.is_some_and(|c| !tagged(c).contains(&platform)) {
            continue;
        }
        if let Some((_, source)) = PUBLICATIONS.iter().find(|(k, _)| *k == base) {
            add(source.to_string(), score_for(value, platform));
        }
    }
    for i in 1..=12 {
        let source = get(&format!("rev{i}")).map(publication).unwrap_or_default();
        // Multi-system tables give these columns too, such as "rev1_PS2".
        let column = fields.iter().find(|(k, _)| {
            [format!("rev{i}_"), format!("rev{i}Score_")].iter().any(|p| k.strip_prefix(p.as_str()).is_some_and(|c| tagged(c).contains(&platform)))
        });
        let value = column.map(|(_, v)| v.as_str()).or_else(|| get(&format!("rev{i}Score")));
        add(source, value.and_then(|v| score_for(v, platform)));
    }
    found
        .into_iter()
        .take(12)
        .map(|(source, score)| json!({ "source": source, "score": score }))
        .collect()
}

async fn query(state: &AppState, params: &[(&str, &str)]) -> Result<Value, String> {
    state.providers.pace("wikipedia").await;
    let request = state
        .client
        .get(API)
        .query(params)
        .query(&[("format", "json"), ("formatversion", "2")])
        .header(reqwest::header::USER_AGENT, concat!("SlopLauncher/", env!("CARGO_PKG_VERSION")));
    json_response(request).await
}

/// `None` when no article with a score table for this system is clearly this game.
pub(crate) async fn lookup(game: &Game, state: &AppState) -> Result<Option<Value>, String> {
    let platform = game
        .copies
        .iter()
        .find_map(|c| c.emulation.as_ref().map(|e| e.platform.clone()))
        .unwrap_or_else(|| "pc".into());
    if platform_names(&platform).is_empty() {
        return Ok(None);
    }
    let catalog = game
        .enrichment
        .as_ref()
        .and_then(|e| e.get("igdb"))
        .and_then(|r| r["data"]["title"].as_str());
    let wanted: Vec<String> = [Some(game.title.as_str()), catalog]
        .into_iter()
        .flatten()
        .map(key)
        .filter(|k| !k.is_empty())
        .collect();
    // One request for the search and the articles together keeps within Wikipedia's limits.
    let search = format!("{} video game", game.title);
    let found = query(state, &[("action", "query"), ("generator", "search"), ("gsrsearch", &search), ("gsrlimit", "6"), ("prop", "revisions"), ("rvprop", "content"), ("rvslots", "main")]).await?;
    let pages = found["query"]["pages"].as_array().ok_or("Wikipedia did not return search results")?;
    let titles: Vec<String> = pages.iter().filter_map(|p| p["title"].as_str().map(str::to_owned)).collect();
    let content = |title: &str| {
        pages
            .iter()
            .find(|p| p["title"].as_str() == Some(title))
            .and_then(|p| p["revisions"][0]["slots"]["main"]["content"].as_str())
    };
    // A known release year settles which of two same-named games this is.
    let year = game
        .enrichment
        .as_ref()
        .and_then(|e| e.get("igdb"))
        .and_then(|r| r["data"]["year"].as_u64())
        .map(|y| y.to_string());
    let mut ordered = candidates(&titles, &wanted);
    if let Some(year) = &year {
        ordered.sort_by_key(|t| !content(t).map(clean).is_some_and(|c| infobox(&c).is_some_and(|b| b.contains(year.as_str()))));
    }
    for title in ordered {
        let Some(text) = content(&title) else {
            continue;
        };
        let cleaned = clean(text);
        if !infobox(&cleaned).is_some_and(|b| systems_in(b).contains(&platform.as_str())) {
            continue;
        }
        let scores = scores(text, &platform);
        if scores.is_empty() {
            continue;
        }
        let url = reqwest::Url::parse_with_params("https://en.wikipedia.org/w/index.php", &[("title", title.as_str())])
            .map_err(|_| "Wikipedia article address is invalid")?;
        return Ok(Some(json!({ "title": title, "url": url.as_str(), "reviews": scores })));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pairs(rows: Vec<Value>) -> Vec<String> {
        rows.iter()
            .map(|r| format!("{} {}", r["source"].as_str().unwrap(), r["score"].as_str().unwrap()))
            .collect()
    }
    #[test]
    fn reads_scores_and_leaves_out_other_systems() {
        let text = "{{Video game reviews\n|Fam = 34/40<ref>{{cite web|title=x}}</ref>\n|EGM = (SNES) 9/10<br>(PS1) 7/10\n|GR = (PS) 92%\n|IGN = PS2: 4/10\n|NLife = {{rating|9|10}}\n|rev1 = ''[[Crash (magazine)|Crash]]''\n|rev1Score = 94%\n|GSpot_PS1 = 5/10\n|GSpot_SNES = 8.5/10\n|award1 = Best\n|rev2 = [[Maxim]]\n|rev2_SNES = 6/10\n}}";
        assert_eq!(
            pairs(scores(text, "snes")),
            ["Famitsu 34/40", "Electronic Gaming Monthly 9/10", "Nintendo Life 9/10", "GameSpot 8.5/10", "Crash 94%", "Maxim 6/10"]
        );
        assert!(scores("no table here", "snes").is_empty());
    }
    #[test]
    fn chooses_articles_by_title_and_listed_system() {
        let want = [key("Legend of Zelda, The")];
        let results = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(candidates(&results(&["The Legend of Zelda (TV series)", "The Legend of Zelda", "Zelda II"]), &want), ["The Legend of Zelda"]);
        assert_eq!(candidates(&results(&["Doom (2016 video game)", "Doom (franchise)", "Doom"]), &[key("Doom")]), ["Doom", "Doom (2016 video game)"]);
        let mut systems = systems_in("[[PlayStation 4]], [[Xbox 360]], Xbox One, Game Boy Advance, Super Nintendo Entertainment System");
        systems.sort_unstable();
        assert_eq!(systems, ["gba", "ps4", "snes", "xbox360"]);
        assert!(infobox("{{Infobox video game series\n|x}}").is_none());
        assert_eq!(infobox("a {{Infobox video game\n|platforms={{x|NES}}}} b"), Some("{{Infobox video game\n|platforms={{x|NES}}}}"));
    }
    #[test]
    #[ignore = "Uses the public Wikipedia API"]
    fn live_wikipedia_scores() {
        tauri::async_runtime::block_on(async {
            let state = AppState { db: std::sync::Mutex::new(rusqlite::Connection::open_in_memory().unwrap()), providers: Default::default(), accounts: Default::default(), artwork_dir: std::env::temp_dir(), client: reqwest::Client::new() };
            for (title, platform) in [("Super Metroid", "snes"), ("Metroid", "nes"), ("Castlevania: Symphony of the Night", "ps1"), ("Shadow of the Colossus", "ps2"), ("Sweet Home", "nes"), ("Ninja Gaiden", "nes"), ("Street Fighter II", "arcade"), ("Crazy Taxi", "dreamcast"), ("Lumines", "psp"), ("Portal 2", "pc")] {
                let game: Game = serde_json::from_value(json!({"id":"w","title":title,"copies":[{"id":"w","source":"emulated","sourceId":"w","installed":true,"emulation":{"platform":platform,"profileId":"p","gamePath":"C:/g.rom"}}],"genres":[],"screenshots":[],"favorite":false,"status":"unplayed","notes":"","addedAt":1})).unwrap();
                tokio::time::sleep(std::time::Duration::from_secs(8)).await;
                let found = lookup(&game, &state).await.unwrap();
                println!("{title}: {}", found.map(|v| format!("{} {:?}", v["title"], pairs(v["reviews"].as_array().unwrap().clone()))).unwrap_or_else(|| "none".into()));
            }
        });
    }
}
