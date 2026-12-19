//! New and upcoming popular games for the Store page, from Steam's public store
//! search, with GOG and Epic games mixed in. No key or account is involved.
//! What it returns is cached on disk so later visits open at once.
use crate::AppState;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
};
use tauri::{ipc::Channel, AppHandle, Emitter, Manager};

#[path = "storefront_others.rs"]
mod others;

const FRESH_MS: u64 = 6 * 60 * 60_000;
/// Portrait art rarely changes, so it is asked for again only weekly.
const ART_FRESH_MS: u64 = 7 * 24 * 60 * 60_000;
const SAVED_SEARCHES: usize = 200;
/// The most games one merged section of several genres sends to the page.
const MERGED_MOST: usize = 300;
/// Unused portrait-art entries are forgotten after this long.
const ART_KEPT_MS: u64 = 30 * 24 * 60 * 60_000;
/// The feed and the search the page is waiting for now.
static WANTED_FEED: LazyLock<tokio::sync::watch::Sender<String>> =
    LazyLock::new(Default::default);
static WANTED_SEARCH: LazyLock<tokio::sync::watch::Sender<String>> =
    LazyLock::new(Default::default);
static WANTED_RECOMMENDED: LazyLock<tokio::sync::watch::Sender<String>> =
    LazyLock::new(Default::default);
const REPLACED: &str = "Replaced by a newer request.";

/// Runs `work` until the page asks for something else, then drops it, so an
/// abandoned filter or half-typed search does not queue ahead of the new one.
/// Every write is made without pausing, so none is left half done.
async fn while_wanted<T>(
    wanted: &tokio::sync::watch::Sender<String>,
    key: String,
    work: impl std::future::Future<Output = Result<T, String>>,
) -> Result<T, String> {
    let mut changed = wanted.subscribe();
    wanted.send_replace(key.clone());
    let replaced = std::pin::pin!(changed.wait_for(|latest| *latest != key));
    let done = match futures_util::future::select(std::pin::pin!(work), replaced).await {
        futures_util::future::Either::Left((result, _)) => result,
        futures_util::future::Either::Right(_) => Err(REPLACED.into()),
    };
    done
}

static ART: Mutex<()> = Mutex::new(());
/// One list is built at a time, so the stores are never asked for several at once.
static BUILD: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
/// What the page's "Building your storefront" bar shows: (done, total).
static PROGRESS: Mutex<Option<Bar>> = Mutex::new(None);

struct Bar {
    app: AppHandle,
    done: u32,
    total: u32,
    id: u64,
}

fn progress_emit(app: &AppHandle, done: u32, total: u32, active: bool) {
    let _ = app.emit(
        "store-progress",
        json!({"done": done, "total": total, "active": active}),
    );
}

/// One bar for everything a request has to build. It ends when the returned
/// guard goes, unless a newer request has taken the bar over by then.
fn progress_begin(app: &AppHandle, total: u32) -> Building {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut progress) = PROGRESS.lock() {
        *progress = Some(Bar {
            app: app.clone(),
            done: 0,
            total,
            id,
        });
    }
    progress_emit(app, 0, total, true);
    Building(id)
}

/// One request made. Ignored when no bar is up.
fn progress_tick() {
    if let Ok(mut progress) = PROGRESS.lock() {
        if let Some(bar) = progress.as_mut() {
            bar.done = (bar.done + 1).min(bar.total);
            progress_emit(&bar.app, bar.done, bar.total, true);
        }
    }
}

struct Building(u64);
impl Drop for Building {
    fn drop(&mut self) {
        if let Ok(mut progress) = PROGRESS.lock() {
            if progress.as_ref().is_some_and(|bar| bar.id == self.0) {
                if let Some(bar) = progress.take() {
                    progress_emit(&bar.app, bar.total, bar.total, false);
                }
            }
        }
    }
}

/// Steam's store tag for each genre offered on the page.
fn tag(genre: &str) -> Option<Option<u32>> {
    Some(match genre {
        "all" => None,
        "action" => Some(19),
        "adventure" => Some(21),
        "rpg" => Some(122),
        "strategy" => Some(9),
        "simulation" => Some(599),
        "horror" => Some(1667),
        "indie" => Some(492),
        "puzzle" => Some(1664),
        "racing" => Some(699),
        "sports" => Some(701),
        "shooter" => Some(1774),
        "fps" => Some(1663),
        "fighting" => Some(1743),
        "platformer" => Some(1625),
        "roguelike" => Some(1716),
        "soulslike" => Some(29482),
        "metroidvania" => Some(1628),
        "jrpg" => Some(4434),
        "survival" => Some(1662),
        "openworld" => Some(1695),
        "stealth" => Some(1687),
        "citybuilder" => Some(4328),
        "management" => Some(12472),
        "cards" => Some(1666),
        "visualnovel" => Some(3799),
        "cozy" => Some(97376),
        "casual" => Some(597),
        "coop" => Some(1685),
        "vr" => Some(21978),
        "hackslash" => Some(1646),
        "bulletheaven" => Some(723991),
        "idler" => Some(615955),
        "actionrpg" => Some(4231),
        "datingsim" => Some(9551),
        "towerdefense" => Some(1645),
        "characteraction" => Some(3955),
        "pointclick" => Some(1698),
        "survivalhorror" => Some(3978),
        "arcade" => Some(1773),
        "sandbox" => Some(3810),
        "storyrich" => Some(1742),
        "anime" => Some(4085),
        "pixel" => Some(3964),
        "turnbased" => Some(1677),
        "rts" => Some(1676),
        "rhythm" => Some(1752),
        "scifi" => Some(3942),
        "fantasy" => Some(1684),
        "space" => Some(1755),
        "walkingsim" => Some(5900),
        "crafting" => Some(1702),
        "psychhorror" => Some(1721),
        "mystery" => Some(5716),
        "detective" => Some(5613),
        "farming" => Some(87918),
        "zombies" => Some(1659),
        "cyberpunk" => Some(4115),
        "darkfantasy" => Some(4604),
        "partygame" => Some(7178),
        "dungeoncrawler" => Some(1720),
        "lootershooter" => Some(353880),
        "battleroyale" => Some(176981),
        "fourx" => Some(1670),
        "tacticalrpg" => Some(21725),
        "crpg" => Some(4474),
        "deckbuilding" => Some(32322),
        "shmup" => Some(4255),
        "beatemup" => Some(4158),
        "colonysim" => Some(220585),
        "lifesim" => Some(10235),
        "fishing" => Some(15564),
        "cooking" => Some(3920),
        _ => return None,
    })
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreGame {
    app_id: u32,
    title: String,
    released: String,
    price: Option<String>,
    /// The wide listing image, always present.
    image: String,
    /// Portrait library art, when Steam publishes it.
    #[serde(default)]
    cover: Option<String>,
    /// The store the game is from: "steam", "gog" or "epic".
    #[serde(default = "steam")]
    source: String,
    /// The game's page when it is not Steam's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    /// Steam's top tags for the listing, used to rank recommendations.
    #[serde(skip)]
    tags: Vec<u32>,
}

fn steam() -> String {
    "steam".into()
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreFeed {
    fetched_at: u64,
    trending: Vec<StoreGame>,
    released: Vec<StoreGame>,
    rated: Vec<StoreGame>,
    upcoming: Vec<StoreGame>,
    /// Some list or the art failed, so the saved copy is due at once.
    #[serde(default)]
    partial: bool,
    /// A saved copy old enough that the page should ask for a new one.
    #[serde(default, skip_deserializing)]
    stale: bool,
    /// Set on the early copies sent while the lists are still being read.
    #[serde(default, skip_deserializing)]
    loading: bool,
    /// Set when a refresh failed and an older copy is being shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    warning: Option<String>,
}

fn unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// Compiled once: a feed reads some thousand rows.
macro_rules! pattern {
    ($name:ident, $pattern:literal) => {
        static $name: LazyLock<regex::Regex> =
            LazyLock::new(|| regex::Regex::new($pattern).expect("fixed pattern"));
    };
}
pattern!(DESCRIPTORS, r#"data-ds-descids="\[([\d,]*)\]""#);
pattern!(IMAGE, r#"<img src="(https://[^"]+)""#);
pattern!(APP_ID, r#"data-ds-appid="(\d+)""#);
pattern!(TITLE, r#"<span class="title">([^<]*)</span>"#);
pattern!(RELEASED, r#"search_released[^>]*>([^<]*)<"#);
pattern!(PRICE, r#"discount_final_price[^"]*">([^<]*)<"#);
pattern!(TAGS, r#"data-ds-tagids="\[([\d,]*)\]""#);

fn parse(html: &str) -> Vec<StoreGame> {
    let field = |row: &str, pattern: &regex::Regex| {
        pattern
            .captures(row)
            .map(|c| unescape(c[1].trim()))
            .filter(|v| !v.is_empty())
    };
    html.split("<a href=\"https://store.steampowered.com/app/")
        .skip(1)
        .filter_map(|row| {
            // Adult-only and frequent-nudity listings stay off the page.
            let adult = field(row, &DESCRIPTORS)
                .is_some_and(|ids| ids.split(',').any(|id| id == "3" || id == "4"));
            if adult {
                return None;
            }
            let image = field(row, &IMAGE)?;
            let host = reqwest::Url::parse(&image).ok()?.host_str()?.to_owned();
            if !host.ends_with(".steamstatic.com") {
                return None;
            }
            Some(StoreGame {
                app_id: field(row, &APP_ID)?.parse().ok()?,
                title: field(row, &TITLE)?,
                released: field(row, &RELEASED).unwrap_or_default(),
                price: field(row, &PRICE),
                image,
                cover: None,
                source: steam(),
                url: None,
                tags: field(row, &TAGS)
                    .map(|ids| ids.split(',').filter_map(|id| id.parse().ok()).collect())
                    .unwrap_or_default(),
            })
        })
        .collect()
}

/// A store search parameter that picks which list comes back.
type List<'a> = (&'a str, &'a str);
const TOP_SELLERS: List<'static> = ("filter", "topsellers");
const POPULAR_NEW: List<'static> = ("filter", "popularnew");
const WISHLISTED: List<'static> = ("filter", "popularwishlist");
const BEST_REVIEWED: List<'static> = ("sort_by", "Reviews_DESC");
const NEWEST: List<'static> = ("sort_by", "Released_DESC");

/// The player mode and price filters, applied by Steam so each list is filled
/// with matches instead of being cut down afterwards.
fn filters(mode: &str, price: &str) -> Option<Vec<List<'static>>> {
    let mut query = Vec::new();
    match mode {
        "all" => {}
        "single" => query.push(("category2", "2")),
        "multi" => query.push(("category2", "1")),
        "mmo" => query.push(("category2", "20")),
        _ => return None,
    }
    match price {
        "all" => {}
        "free" => query.push(("maxprice", "free")),
        "paid" => query.push(("hidef2p", "1")),
        // Steam's limit is in whole dollars, and leaves out the free games.
        "under5" => query.push(("maxprice", "5")),
        "under10" => query.push(("maxprice", "10")),
        "under20" => query.push(("maxprice", "20")),
        _ => return None,
    }
    Some(query)
}

async fn search(
    state: &AppState,
    list: List<'_>,
    tag: Option<&str>,
    filters: &[List<'static>],
    start: u32,
) -> Result<Vec<StoreGame>, String> {
    let start = start.to_string();
    let mut query = vec![
        list,
        ("category1", "998"),
        ("count", "100"),
        ("start", &start),
        ("infinite", "1"),
        ("cc", "us"),
        ("l", "english"),
    ];
    if let Some(tag) = tag {
        query.push(("tags", tag));
    }
    query.extend_from_slice(filters);
    // Steam limits how fast it can be asked; on a limit, wait and ask again.
    let mut waits = [8, 20].into_iter();
    let response = loop {
        state.providers.pace("store").await;
        let response = state
            .client
            .get("https://store.steampowered.com/search/results/")
            .query(&query)
            .send()
            .await
            .map_err(|_| "Steam could not be reached.")?;
        if response.status() != 429 {
            break response;
        }
        match waits.next() {
            // The next pace() waits, and so does every other list.
            Some(seconds) => {
                let wait = std::time::Duration::from_secs(seconds);
                state.providers.hold("store", wait).await
            }
            None => return Err("Steam is limiting requests. Try again in a few minutes.".into()),
        }
    };
    progress_tick();
    let body: Value = response
        .error_for_status()
        .map_err(|_| "Steam's store list is temporarily unavailable.")?
        .json()
        .await
        .map_err(|_| "Steam returned an unreadable store list.")?;
    let games = parse(body["results_html"].as_str().unwrap_or_default());
    // Nothing matching a search or a filter is an ordinary answer; an empty
    // unfiltered chart is not.
    // Games with every one of several tags may well be none.
    let narrow = tag.is_some_and(|t| t.contains(','));
    if games.is_empty() && list.0 != "term" && filters.is_empty() && !narrow {
        return Err("Steam returned no games for this list.".into());
    }
    Ok(games)
}

/// Epic's free games, as (now, soon).
type Free = (Vec<StoreGame>, Vec<StoreGame>);

#[derive(Clone, Copy)]
enum Section {
    Trending,
    Released,
    Rated,
    Upcoming,
}

impl Section {
    fn of(self, feed: &mut StoreFeed) -> &mut Vec<StoreGame> {
        match self {
            Self::Trending => &mut feed.trending,
            Self::Released => &mut feed.released,
            Self::Rated => &mut feed.rated,
            Self::Upcoming => &mut feed.upcoming,
        }
    }

    /// The other stores' games, spread through Steam's popularity order.
    fn mix(self, steam: Vec<StoreGame>, gog: &others::Lists, epic: &Free) -> Vec<StoreGame> {
        let extra = match self {
            Self::Trending => epic.0.iter().chain(&gog.trending).cloned().collect(),
            Self::Released => gog.released.clone(),
            Self::Rated => gog.rated.clone(),
            Self::Upcoming => gog.upcoming.iter().chain(&epic.1).cloned().collect(),
        };
        others::interleave(steam, extra, 3)
    }
}

/// The page's copy of a list being built: each section is sent as soon as its
/// first page, and the other stores' games for it, are in.
struct Early<'a> {
    out: &'a Channel<StoreFeed>,
    feed: Mutex<StoreFeed>,
}

impl Early<'_> {
    fn new(out: &Channel<StoreFeed>, fetched_at: u64) -> Early<'_> {
        let feed = StoreFeed {
            fetched_at,
            loading: true,
            ..Default::default()
        };
        Early {
            out,
            feed: Mutex::new(feed),
        }
    }

    fn show(&self, section: Section, games: Vec<StoreGame>) {
        // Sent under the lock, so a later copy never arrives first.
        if let Ok(mut feed) = self.feed.lock() {
            *section.of(&mut feed) = games;
            let _ = self.out.send(feed.clone());
        }
    }
}

/// The other stores' lists, read once however many sections wait for them.
struct Others<'a> {
    read: tokio::sync::OnceCell<(others::Lists, Free)>,
    genre: &'a str,
    mode: &'a str,
    price: &'a str,
    gog: bool,
    epic: bool,
}

impl Others<'_> {
    async fn get(&self, state: &AppState) -> &(others::Lists, Free) {
        self.read
            .get_or_init(|| async {
                futures_util::join!(
                    async {
                        if self.gog {
                            others::gog_lists(state, self.genre, self.mode, self.price).await
                        } else {
                            Default::default()
                        }
                    },
                    async {
                        if self.epic {
                            others::epic_free(state).await
                        } else {
                            Default::default()
                        }
                    },
                )
            })
            .await
    }
}

/// What to do with a list's first page, before the rest of it is read.
struct First<'a> {
    early: &'a Early<'a>,
    others: &'a Others<'a>,
    section: Section,
    dir: &'a Path,
}

impl First<'_> {
    async fn show(&self, state: &AppState, mut games: Vec<StoreGame>) {
        // Missing art is asked for again with the whole list.
        let _ = add_art(state, self.dir, &mut [&mut games]).await;
        let (gog, epic) = Box::pin(self.others.get(state)).await;
        self.early
            .show(self.section, self.section.mix(games, gog, epic));
    }
}

/// Several pages of one or more lists, most popular first, without repeats.
/// Only the first page has to succeed.
async fn gather(
    state: &AppState,
    lists: &[(List<'_>, u32)],
    tag: Option<&str>,
    filters: &[List<'static>],
    first: Option<First<'_>>,
) -> Result<Vec<StoreGame>, String> {
    let mut games = Vec::new();
    let mut seen = HashSet::new();
    for (index, (list, pages)) in lists.iter().enumerate() {
        for page in 0..*pages {
            match search(state, *list, tag, filters, page * 100).await {
                Ok(found) => games.extend(found.into_iter().filter(|g| seen.insert(g.app_id))),
                Err(error) if index == 0 && page == 0 => return Err(error),
                // A short genre runs out of pages, or Steam asks us to slow down.
                Err(_) => break,
            }
            if let (0, 0, Some(first)) = (index, page, &first) {
                first.show(state, games.clone()).await;
            }
        }
    }
    Ok(games)
}

/// Portrait art by app ID. Newer games keep it under a hashed path only the
/// catalog knows.
fn art(body: &Value) -> HashMap<u32, Option<String>> {
    body["response"]["store_items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let app_id = u32::try_from(item["appid"].as_u64()?).ok()?;
            let assets = &item["assets"];
            let cover = assets["asset_url_format"]
                .as_str()
                .zip(assets["library_capsule"].as_str())
                .map(|(format, file)| {
                    format!(
                        "https://shared.akamai.steamstatic.com/store_item_assets/{}",
                        format.replace("${FILENAME}", file)
                    )
                })
                .filter(|url| crate::artwork::allowed_url(url));
            Some((app_id, cover))
        })
        .collect()
}

fn now() -> u64 {
    crate::now()
}

fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Written beside and renamed, so a reader never sees half a file. A failed
/// write only costs a refetch next time.
fn write<T: Serialize>(path: &Path, value: &T) {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let partial = path.with_extension(format!("{next}.part"));
    if let Ok(bytes) = serde_json::to_vec(value) {
        if std::fs::write(&partial, bytes).is_ok() && std::fs::rename(&partial, path).is_err() {
            let _ = std::fs::remove_file(&partial);
        }
    }
}

fn cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("store-cache");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// Keeps the newest saved searches; every other file has a fixed set of names.
fn prune_searches(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut found: Vec<_> = entries
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("search-"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in found.into_iter().skip(SAVED_SEARCHES) {
        let _ = std::fs::remove_file(path);
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Art {
    cover: Option<String>,
    at: u64,
}

/// An answered batch, including the games Steam left out (no longer listed), so
/// they are not asked about again on every build.
fn answered(batch: &[u32], body: &Value, at: u64) -> HashMap<u32, Art> {
    let mut found = art(body);
    // An empty or odd answer says nothing about any of them.
    if !found.is_empty() {
        for id in batch {
            found.entry(*id).or_insert(None);
        }
    }
    found
        .into_iter()
        .map(|(id, cover)| (id, Art { cover, at }))
        .collect()
}

/// Adds portrait art, asking Steam only about games not already on disk.
async fn add_art(
    state: &AppState,
    dir: &Path,
    lists: &mut [&mut Vec<StoreGame>],
) -> Result<(), String> {
    let path = dir.join("art.json");
    let now = now();
    let mut known: HashMap<u32, Art> = read(&path).unwrap_or_default();
    let mut missing: Vec<u32> = lists
        .iter()
        .flat_map(|list| list.iter().filter(|g| g.source == "steam").map(|g| g.app_id))
        .filter(|id| {
            known
                .get(id)
                .is_none_or(|art| now.saturating_sub(art.at) > ART_FRESH_MS)
        })
        .collect();
    missing.sort_unstable();
    missing.dedup();
    let mut failure = None;
    let mut fetched = HashMap::new();
    let batches = missing.chunks(100).map(|batch| async move {
        let ids: Vec<_> = batch.iter().map(|id| json!({"appid": id})).collect();
        let input = json!({"ids":ids,"context":{"language":"english","country_code":"US"},"data_request":{"include_assets":true}});
        state.providers.pace("steamapi").await;
        let result = crate::providers::json_response(
            state
                .client
                .get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/")
                .query(&[("input_json", input.to_string())]),
        )
        .await;
        progress_tick();
        (batch, result)
    });
    for (batch, result) in futures_util::future::join_all(batches).await {
        match result {
            Ok(body) => fetched.extend(answered(batch, &body, now)),
            Err(error) => failure = Some(error),
        }
    }
    if !fetched.is_empty() {
        // Read again under the lock so another list saved meanwhile is kept.
        if let Ok(_guard) = ART.lock() {
            let mut all: HashMap<u32, Art> = read(&path).unwrap_or_default();
            all.extend(fetched.clone());
            all.retain(|_, art| now.saturating_sub(art.at) <= ART_KEPT_MS);
            write(&path, &all);
        }
        known.extend(fetched);
    }
    for game in lists
        .iter_mut()
        .flat_map(|list| list.iter_mut())
        .filter(|game| game.source == "steam")
    {
        game.cover = known.get(&game.app_id).and_then(|art| art.cover.clone());
    }
    failure.map_or(Ok(()), Err)
}

/// The lists for one genre, or for one set of tags a game must all have, and
/// one filter. `with_others` leaves GOG and Epic in.
async fn build_feed(
    app: &AppHandle,
    genre: &str,
    tags: Option<String>,
    with_others: bool,
    mode: &str,
    price: &str,
    refresh: bool,
    force: bool,
    out: Option<&Channel<StoreFeed>>,
) -> Result<StoreFeed, String> {
    let tag = tags.as_deref();
    let filters = filters(mode, price).ok_or("Unknown filter")?;
    let state = app.state::<AppState>();
    let dir = cache_dir(app)?;
    let path = dir.join(format!("feed-{genre}-{mode}-{price}.json"));
    let now = now();
    if let Some(feed) = saved(&path, refresh, force, now) {
        return Ok(feed);
    }
    // One build at a time, so a burst of filter clicks cannot flood the stores.
    let _turn = BUILD.lock().await;
    if let Some(feed) = saved(&path, refresh, force, now) {
        return Ok(feed);
    }
    let cached: Option<StoreFeed> = read(&path);
    // Epic only lists free games, and for no genre in particular.
    let epic = with_others && genre == "all" && mode == "all" && matches!(price, "all" | "free");
    let gog = with_others && others::gog_filters(genre, mode, price).is_some();
    // The art for each early section counts as a request too.
    let early = out
        .filter(|_| cached.is_none())
        .map(|out| Early::new(out, now));
    let others = Others {
        read: Default::default(),
        genre,
        mode,
        price,
        gog,
        epic,
    };
    let first = |section| {
        early.as_ref().map(|early| First {
            early,
            others: &others,
            section,
            dir: &dir,
        })
    };
    // Two pages of each, so that every view has plenty once owned games and
    // older releases are left out. New releases also reads the newest ones.
    let new_lists = [(POPULAR_NEW, 2), (NEWEST, 1)];
    let best = [(TOP_SELLERS, 2)];
    let reviewed = [(BEST_REVIEWED, 2)];
    let wished = [(WISHLISTED, 2)];
    let (trending, released, rated, upcoming, (more, free)) = futures_util::join!(
        Box::pin(gather(&state, &best, tag, &filters, first(Section::Trending))),
        Box::pin(gather(&state, &new_lists, tag, &filters, first(Section::Released))),
        Box::pin(gather(&state, &reviewed, tag, &filters, first(Section::Rated))),
        Box::pin(gather(&state, &wished, tag, &filters, first(Section::Upcoming))),
        Box::pin(others.get(&state)),
    );
    let fetched = async {
        let mut trending = trending?;
        let mut released = released?;
        // Recent hits are often best sellers without being on the new list.
        let listed: HashSet<_> = released.iter().map(|g| g.app_id).collect();
        released.extend(trending.iter().filter(|g| !listed.contains(&g.app_id)).cloned());
        // A list that fails leaves the others usable, and is not saved.
        let mut complete = rated.is_ok() && upcoming.is_ok();
        let mut rated = rated.unwrap_or_default();
        let mut upcoming = upcoming.unwrap_or_default();
        let mut lists = [&mut trending, &mut released, &mut rated, &mut upcoming];
        complete &= add_art(&state, &dir, &mut lists).await.is_ok();
        let feed = StoreFeed {
            fetched_at: now,
            trending: Section::Trending.mix(trending, more, free),
            released: Section::Released.mix(released, more, free),
            rated: Section::Rated.mix(rated, more, free),
            upcoming: Section::Upcoming.mix(upcoming, more, free),
            partial: !complete,
            stale: false,
            loading: false,
            warning: None,
        };
        Ok::<_, String>(feed)
    }
    .await;
    match (fetched, cached) {
        (Ok(feed), old) => {
            // Better than nothing next time, but never over a complete copy.
            if !feed.partial || old.is_none_or(|old| old.partial) {
                write(&path, &feed);
            }
            Ok(feed)
        }
        (Err(error), Some(mut old)) => {
            old.warning = Some(error);
            Ok(old)
        }
        (Err(error), None) => Err(error),
    }
}

/// The saved copy, when it will do: any copy to begin with, and a current one
/// once the page asks for lists that are due.
fn saved(path: &Path, refresh: bool, force: bool, now: u64) -> Option<StoreFeed> {
    let mut feed: StoreFeed = read(path)?;
    feed.stale = due(&feed, now);
    (!force && (!refresh || !feed.stale)).then_some(feed)
}

/// About how many requests one list takes, for the progress bar.
fn requests(genre: &str, mode: &str, price: &str, with_others: bool) -> u32 {
    let epic = with_others && genre == "all" && mode == "all" && matches!(price, "all" | "free");
    let gog = with_others && others::gog_filters(genre, mode, price).is_some();
    // Nine pages, and the art for them and for the early sections.
    14 + if gog { 5 } else { 0 } + u32::from(epic)
}

fn due(feed: &StoreFeed, now: u64) -> bool {
    feed.partial || now.saturating_sub(feed.fetched_at) >= FRESH_MS
}

const MOST_GENRES: usize = 5;

/// The chosen genres, checked, in a fixed order, and never empty.
fn pick(genres: &[String]) -> Result<Vec<String>, String> {
    let mut picked: Vec<String> = Vec::new();
    for genre in genres {
        tag(genre).ok_or("Unknown genre")?;
        if genre != "all" && !picked.contains(genre) {
            picked.push(genre.clone());
        }
    }
    if picked.len() > MOST_GENRES {
        return Err(format!("Pick up to {MOST_GENRES} genres."));
    }
    picked.sort_unstable();
    if picked.is_empty() {
        picked.push("all".into());
    }
    Ok(picked)
}

/// Games from any of the lists, those found by the most of them first, then by
/// how high they ranked. A game on a list has that list's tag; one on `all`
/// has every chosen tag.
fn merge_lists(lists: Vec<Vec<StoreGame>>, all: Vec<StoreGame>, chosen: usize) -> Vec<StoreGame> {
    let mut places: HashMap<(String, u32), usize> = HashMap::new();
    let mut found: Vec<(StoreGame, usize, usize)> = Vec::new();
    let mut add = |game: StoreGame, rank: usize, every: bool| {
        let key = (game.source.clone(), game.app_id);
        match places.get(&key) {
            Some(&at) => {
                let entry = &mut found[at];
                entry.1 = if every { chosen } else { entry.1 + 1 };
                entry.2 = entry.2.min(rank);
            }
            None => {
                places.insert(key, found.len());
                found.push((game, if every { chosen } else { 1 }, rank));
            }
        }
    };
    for list in lists {
        for (rank, game) in list.into_iter().enumerate() {
            add(game, rank, false);
        }
    }
    for (rank, game) in all.into_iter().enumerate() {
        add(game, rank, true);
    }
    // Stable, so equal scores and ranks keep the order they were found in.
    found.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    found.into_iter().map(|(game, _, _)| game).collect()
}

/// The lists for the chosen genres and filter. A saved copy is returned at once,
/// marked stale when due; the page then asks again with `refresh`. With several
/// genres, each one's lists are merged, best matches first.
#[tauri::command]
pub async fn store_feed(
    genres: Vec<String>,
    mode: String,
    price: String,
    refresh: bool,
    force: bool,
    on_partial: Channel<StoreFeed>,
    app: AppHandle,
) -> Result<StoreFeed, String> {
    let genres = pick(&genres)?;
    let key = format!("{}|{mode}|{price}", genres.join("+"));
    // Boxed: see store_commands_stay_small_enough_for_the_main_thread.
    let work = Box::pin(feed_for(
        &app,
        genres,
        &mode,
        &price,
        refresh,
        force,
        Some(&on_partial),
    ));
    Box::pin(while_wanted(&WANTED_FEED, key, work)).await
}

/// `out` is the page waiting, which is shown early copies and a progress bar;
/// without it the lists are brought up to date quietly.
async fn feed_for(
    app: &AppHandle,
    genres: Vec<String>,
    mode: &str,
    price: &str,
    refresh: bool,
    force: bool,
    out: Option<&Channel<StoreFeed>>,
) -> Result<StoreFeed, String> {
    let tag_of = |genre: &str| tag(genre).flatten().map(|t| t.to_string());
    let dir = cache_dir(app)?;
    let now = now();
    // Games with every chosen tag, however far down their own genre they are.
    let several = genres.len() > 1;
    let every = genres.iter().filter_map(|g| tag_of(g)).collect::<Vec<_>>().join(",");
    let label = format!("x-{}", genres.join("+"));
    // The bar is only for lists the page has nothing to show for, or was asked
    // to read again: bringing a saved copy up to date is not waited on.
    let names = genres.iter().chain(several.then_some(&label));
    let (mut total, mut waited_on) = (0, force);
    for name in names {
        let path = dir.join(format!("feed-{name}-{mode}-{price}.json"));
        if saved(&path, refresh, force, now).is_none() {
            total += requests(name, mode, price, *name != label);
            waited_on |= !path.exists();
        }
    }
    let _bar = (out.is_some() && waited_on && total > 0).then(|| progress_begin(app, total));
    if let [genre] = genres.as_slice() {
        let tags = tag_of(genre);
        return Box::pin(build_feed(
            app, genre, tags, true, mode, price, refresh, force, out,
        ))
        .await;
    }
    // Saved genres are on the page at once, while the others are read.
    let mut feeds: Vec<Option<StoreFeed>> = genres
        .iter()
        .map(|genre| {
            let path = dir.join(format!("feed-{genre}-{mode}-{price}.json"));
            saved(&path, refresh, force, now)
        })
        .collect();
    let show = |feeds: &[Option<StoreFeed>]| {
        let found: Vec<_> = feeds.iter().flatten().cloned().collect();
        if let Some(out) = out.filter(|_| !refresh && !found.is_empty()) {
            let mut early = merged(&found, None);
            early.loading = true;
            let _ = out.send(early);
        }
    };
    let missing = feeds.iter().filter(|feed| feed.is_none()).count();
    if missing > 0 {
        show(&feeds);
    }
    // One genre that cannot be read leaves the others on the page.
    let mut failure = None;
    let mut left = missing;
    for (index, genre) in genres.iter().enumerate() {
        if feeds[index].is_some() {
            continue;
        }
        let tags = tag_of(genre);
        match Box::pin(build_feed(
            app, genre, tags, true, mode, price, refresh, force, None,
        ))
        .await
        {
            Ok(feed) => feeds[index] = Some(feed),
            Err(error) => failure = Some(error),
        }
        left -= 1;
        if left > 0 {
            show(&feeds);
        }
    }
    let feeds: Vec<_> = feeds.into_iter().flatten().collect();
    if feeds.is_empty() {
        return Err(failure.unwrap_or_default());
    }
    let both = Box::pin(build_feed(
        app,
        &label,
        Some(every),
        false,
        mode,
        price,
        refresh,
        force,
        None,
    ))
    .await
    .ok();
    let mut feed = merged(&feeds, both.as_ref());
    feed.partial |= failure.is_some();
    feed.warning = failure.or(feed.warning);
    Ok(feed)
}

/// Brings the list the Store opens on up to date in the background, so that it
/// is there at once. Dropped as soon as the page asks for anything.
pub fn warm(app: AppHandle) {
    tauri::async_runtime::spawn(warm_loop(app));
}

async fn warm_loop(app: AppHandle) {
    tokio::time::sleep(std::time::Duration::from_secs(20)).await;
    loop {
        let mut asked = WANTED_FEED.subscribe();
        let work = Box::pin(feed_for(
            &app,
            vec!["all".into()],
            "all",
            "all",
            true,
            false,
            None,
        ));
        let _ = futures_util::future::select(work, Box::pin(asked.changed())).await;
        tokio::time::sleep(std::time::Duration::from_secs(60 * 60)).await;
    }
}

/// Several genres' lists as one, best matches first. `both` holds the games
/// with every chosen tag.
fn merged(feeds: &[StoreFeed], both: Option<&StoreFeed>) -> StoreFeed {
    let total = feeds.len();
    let section = |pick: fn(&StoreFeed) -> &Vec<StoreGame>| {
        let mut games = merge_lists(
            feeds.iter().map(|feed| pick(feed).clone()).collect(),
            both.map(|feed| pick(feed).clone()).unwrap_or_default(),
            total,
        );
        games.truncate(MERGED_MOST);
        games
    };
    StoreFeed {
        fetched_at: feeds.iter().map(|f| f.fetched_at).min().unwrap_or_default(),
        trending: section(|f| &f.trending),
        released: section(|f| &f.released),
        rated: section(|f| &f.rated),
        upcoming: section(|f| &f.upcoming),
        partial: feeds.iter().any(|f| f.partial),
        stale: feeds.iter().any(|f| f.stale),
        loading: false,
        warning: feeds.iter().find_map(|f| f.warning.clone()),
    }
}

/// Tags so common that sharing them says nothing about two games being alike:
/// single-player, multi-player, free to play, soundtrack, early access,
/// atmospheric, indie, action, adventure, casual.
const BROAD_TAGS: [u32; 10] = [4182, 3859, 113, 1756, 493, 4166, 492, 19, 21, 597];

/// The distinctive tags of each recently played game.
fn played_tags(body: &Value) -> Vec<HashSet<u32>> {
    body["response"]["store_items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|item| {
            item["tags"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|tag| u32::try_from(tag["tagid"].as_u64()?).ok())
                .filter(|tag| !BROAD_TAGS.contains(tag))
                .collect::<HashSet<_>>()
        })
        .filter(|tags| !tags.is_empty())
        .collect()
}

/// The tags most of the played games share, commonest first.
fn favourite_tags(played: &[HashSet<u32>], count: usize) -> Vec<u32> {
    let mut totals = HashMap::<u32, usize>::new();
    for tag in played.iter().flatten() {
        *totals.entry(*tag).or_default() += 1;
    }
    let mut totals: Vec<_> = totals.into_iter().collect();
    totals.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    totals.into_iter().take(count).map(|(tag, _)| tag).collect()
}

/// Candidates alike to what was played: each scores on the three played games
/// it shares the most tags with, so one niche favourite still counts.
fn rank(candidates: Vec<StoreGame>, played: &[HashSet<u32>]) -> Vec<StoreGame> {
    let mut scored: Vec<_> = candidates
        .into_iter()
        .filter_map(|game| {
            let mut shared: Vec<_> = played
                .iter()
                .map(|tags| game.tags.iter().filter(|t| tags.contains(t)).count())
                .collect();
            shared.sort_unstable_by(|a, b| b.cmp(a));
            // One tag in common is coincidence.
            if shared.first().is_none_or(|best| *best < 2) {
                return None;
            }
            Some((shared.iter().take(3).sum::<usize>(), game))
        })
        .collect();
    // Stable, so equal scores keep Steam's popularity order.
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    scored.into_iter().take(100).map(|(_, game)| game).collect()
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Saved {
    /// What the games were found for: the played IDs, or the search words.
    key: String,
    fetched_at: u64,
    games: Vec<StoreGame>,
}

impl Saved {
    fn fresh(&self) -> bool {
        now().saturating_sub(self.fetched_at) < FRESH_MS
    }
}

#[derive(Serialize)]
pub struct Recommendations {
    games: Vec<StoreGame>,
    /// Saved for other games or too long ago: the page should ask again.
    stale: bool,
}

fn current(games: Vec<StoreGame>) -> Recommendations {
    Recommendations {
        games,
        stale: false,
    }
}

/// Store games similar to the given recently played Steam games.
#[tauri::command]
pub async fn store_recommendations(
    mut app_ids: Vec<u32>,
    mode: String,
    price: String,
    refresh: bool,
    force: bool,
    app: AppHandle,
) -> Result<Recommendations, String> {
    app_ids.sort_unstable();
    app_ids.dedup();
    if app_ids.is_empty() || app_ids.len() > 15 {
        return Err("Recommendations need between 1 and 15 recently played games.".into());
    }
    let filters = filters(&mode, &price).ok_or("Unknown filter")?;
    let key = app_ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let wanted = format!("{key}|{mode}|{price}");
    let work = Box::pin(recommend_for(
        &app,
        app_ids,
        key,
        &mode,
        &price,
        filters,
        (refresh, force),
    ));
    Box::pin(while_wanted(&WANTED_RECOMMENDED, wanted, work)).await
}

async fn recommend_for(
    app: &AppHandle,
    app_ids: Vec<u32>,
    key: String,
    mode: &str,
    price: &str,
    filters: Vec<List<'static>>,
    (refresh, force): (bool, bool),
) -> Result<Recommendations, String> {
    let state = app.state::<AppState>();
    let dir = cache_dir(app)?;
    let path = dir.join(format!("recommended-{mode}-{price}.json"));
    // Picks for the games played last time still beat an empty row.
    let cached = read::<Saved>(&path);
    if let Some(cached) = cached.as_ref().filter(|_| !force) {
        let matching = cached.key == key && cached.fresh();
        if !refresh || matching {
            return Ok(Recommendations {
                games: cached.games.clone(),
                stale: !matching,
            });
        }
    }
    let ids: Vec<_> = app_ids.iter().map(|id| json!({"appid": id})).collect();
    let input = json!({"ids":ids,"context":{"language":"english","country_code":"US"},"data_request":{"include_tag_count":20}});
    state.providers.pace("steamapi").await;
    let body = crate::providers::json_response(
        state
            .client
            .get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/")
            .query(&[("input_json", input.to_string())]),
    )
    .await;
    let played = match body {
        Ok(body) => played_tags(&body),
        Err(error) => return cached.map(|c| current(c.games)).ok_or(error),
    };
    let mut candidates = Vec::new();
    let mut seen: HashSet<u32> = app_ids.iter().copied().collect();
    let mut failure = None;
    for (index, tag) in favourite_tags(&played, 6).into_iter().enumerate() {
        let mut lists = vec![(TOP_SELLERS, 1)];
        if index < 2 {
            lists.push((BEST_REVIEWED, 1));
        }
        for list in lists {
            let tag = tag.to_string();
            // A list the page is waiting for goes first: it holds this lock.
            let _turn = BUILD.lock().await;
            match gather(&state, &[list], Some(&tag), &filters, None).await {
                Ok(found) => candidates.extend(found.into_iter().filter(|g| seen.insert(g.app_id))),
                Err(error) => failure = Some(error),
            }
        }
    }
    let mut games = rank(candidates, &played);
    if games.is_empty() {
        return match (cached, failure) {
            (Some(cached), _) => Ok(current(cached.games)),
            (None, Some(error)) => Err(error),
            (None, None) => Ok(current(games)),
        };
    }
    if add_art(&state, &dir, &mut [&mut games]).await.is_ok() && failure.is_none() {
        write(&path, &Saved { key, fetched_at: now(), games: games.clone() });
    }
    Ok(current(games))
}

/// Games matching a typed name, within the chosen genre and filters.
#[tauri::command]
pub async fn store_search(
    term: String,
    genres: Vec<String>,
    mode: String,
    price: String,
    app: AppHandle,
) -> Result<Vec<StoreGame>, String> {
    let genres = pick(&genres)?;
    let filters = filters(&mode, &price).ok_or("Unknown filter")?;
    let term = term.trim().to_lowercase();
    if term.is_empty() || term.chars().count() > 80 {
        return Err("Search with 1 to 80 characters.".into());
    }
    let key = format!("{}|{mode}|{price}|{term}", genres.join("+"));
    let work = Box::pin(search_for(&app, &key, &term, genres, &mode, &price, filters));
    Box::pin(while_wanted(&WANTED_SEARCH, key.clone(), work)).await
}

async fn search_for(
    app: &AppHandle,
    key: &str,
    term: &str,
    genres: Vec<String>,
    mode: &str,
    price: &str,
    filters: Vec<List<'static>>,
) -> Result<Vec<StoreGame>, String> {
    let state = app.state::<AppState>();
    let dir = cache_dir(app)?;
    let hash = Sha256::digest(key.as_bytes());
    let name: String = hash.iter().take(12).map(|b| format!("{b:02x}")).collect();
    let path = dir.join(format!("search-{name}.json"));
    let cached = read::<Saved>(&path).filter(|c| c.key == key);
    if let Some(cached) = &cached {
        if cached.fresh() {
            return Ok(cached.games.clone());
        }
    }
    let mut found = Vec::new();
    let mut failure = None;
    for genre in &genres {
        let tag = tag(genre).flatten().map(|t| t.to_string());
        let (steam_games, gog_games) = futures_util::join!(
            search(&state, ("term", term), tag.as_deref(), &filters, 0),
            others::gog_search(&state, term, genre, mode, price),
        );
        match steam_games {
            Ok(games) => found.push(others::interleave(games, gog_games, 3)),
            Err(error) => {
                failure = Some(error);
                if !gog_games.is_empty() {
                    found.push(gog_games);
                }
            }
        }
    }
    if found.is_empty() {
        return cached.map(|c| c.games).ok_or(failure.unwrap_or_default());
    }
    let count = found.len();
    let mut games = if count == 1 {
        found.remove(0)
    } else {
        merge_lists(found, Vec::new(), count)
    };
    // Results are still useful without portrait art, but are not saved.
    if add_art(&state, &dir, &mut [&mut games]).await.is_ok() && failure.is_none() {
        let key = key.to_owned();
        write(&path, &Saved { key, fetched_at: now(), games: games.clone() });
        prune_searches(&dir);
    }
    Ok(games)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_store_rows_and_skips_adult_listings() {
        let html = r#"
            <a href="https://store.steampowered.com/app/620/Portal_2/" data-ds-appid="620">
              <img src="https://shared.fastly.steamstatic.com/a/620/capsule_231x87.jpg?t=1">
              <span class="title">Tom &amp; Portal&#39;s 2</span>
              <div class="search_released responsive_secondrow">
                  Apr 18, 2011   </div>
              <div class="discount_final_price">$9.99</div>
            </a>
            <a href="https://store.steampowered.com/app/1/x/" data-ds-appid="1" data-ds-descids="[1,3]">
              <img src="https://shared.fastly.steamstatic.com/x.jpg"><span class="title">No</span></a>
            <a href="https://store.steampowered.com/app/2/y/" data-ds-appid="2">
              <img src="https://elsewhere.example/x.jpg"><span class="title">No</span></a>"#;
        let games = parse(html);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].app_id, 620);
        assert_eq!(games[0].title, "Tom & Portal's 2");
        assert_eq!(games[0].released, "Apr 18, 2011");
        assert_eq!(games[0].price.as_deref(), Some("$9.99"));
    }

    #[test]
    fn reads_portrait_art_from_the_catalog() {
        let body = json!({"response":{"store_items":[
            {"appid":620,"assets":{"asset_url_format":"steam/apps/620/${FILENAME}?t=1","library_capsule":"abc/library_capsule.jpg"}},
            {"appid":621,"assets":{}}
        ]}});
        let found = art(&body);
        assert_eq!(found[&620].as_deref(), Some("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/620/abc/library_capsule.jpg?t=1"));
        assert!(found[&621].is_none());
    }

    #[test]
    fn recommends_games_that_share_tags_with_what_was_played() {
        let body = json!({"response":{"store_items":[
            {"tags":[{"tagid":1},{"tagid":2},{"tagid":4182}]},
            {"tags":[{"tagid":2},{"tagid":3}]}
        ]}});
        let played = played_tags(&body);
        assert_eq!(favourite_tags(&played, 2), [2, 1]);
        let game = |id: u32, tags: &str| parse(&format!(
            r#"<a href="https://store.steampowered.com/app/{id}/x/" data-ds-appid="{id}" data-ds-tagids="[{tags}]"><img src="https://shared.fastly.steamstatic.com/{id}.jpg"><span class="title">G</span></a>"#
        )).remove(0);
        let ranked = rank(vec![game(10, "2,4182"), game(11, "2,3"), game(12, "1,2,3")], &played);
        assert_eq!(ranked.iter().map(|g| g.app_id).collect::<Vec<_>>(), [12, 11]);
    }

    #[test]
    fn filters_are_sent_to_steam() {
        assert_eq!(filters("all", "all"), Some(vec![]));
        assert_eq!(filters("single", "free"), Some(vec![("category2", "2"), ("maxprice", "free")]));
        assert_eq!(filters("mmo", "paid"), Some(vec![("category2", "20"), ("hidef2p", "1")]));
        assert_eq!(filters("all", "under10"), Some(vec![("maxprice", "10")]));
        assert_eq!(filters("../x", "all"), None);
    }

    #[test]
    fn every_genre_the_page_offers_has_a_steam_tag() {
        let page = include_str!("../../src/lib/store-feed.ts");
        let list = page.split("export const genres = [").nth(1).unwrap();
        let list = list.split("] as const;").next().unwrap();
        let ids: Vec<_> = list
            .lines()
            .filter_map(|line| line.trim().strip_prefix("[\"")?.split('"').next())
            .collect();
        assert!(ids.len() > 60, "found {} genres", ids.len());
        for id in ids {
            assert!(tag(id).is_some(), "{id} has no Steam tag");
        }
    }

    #[test]
    fn games_matching_more_of_the_chosen_genres_come_first() {
        let game = |id: u32| StoreGame {
            app_id: id,
            title: format!("G{id}"),
            released: String::new(),
            price: None,
            image: String::new(),
            cover: None,
            source: "steam".into(),
            url: None,
            tags: Vec::new(),
        };
        let ids = |games: Vec<StoreGame>| games.iter().map(|g| g.app_id).collect::<Vec<_>>();
        // 3 tops both lists; 5 is found in both, 9 has every tag but ranks low.
        let first = vec![game(1), game(2), game(5)];
        let second = vec![game(3), game(4), game(5)];
        assert_eq!(ids(merge_lists(vec![first.clone(), second.clone()], vec![], 2)), [5, 1, 3, 2, 4]);
        assert_eq!(
            ids(merge_lists(vec![first, second], vec![game(9), game(5)], 2)),
            [9, 5, 1, 3, 2, 4]
        );
    }

    #[test]
    fn chosen_genres_are_checked_ordered_and_limited() {
        let list = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(pick(&list(&[])).unwrap(), ["all"]);
        assert_eq!(pick(&list(&["rpg", "all", "action", "rpg"])).unwrap(), ["action", "rpg"]);
        assert!(pick(&list(&["rpg", "../x"])).is_err());
        assert!(pick(&list(&["rpg", "action", "indie", "puzzle", "racing", "sports"])).is_err());
    }

    #[test]
    fn games_steam_leaves_out_are_remembered_as_having_no_art() {
        let body = json!({"response":{"store_items":[{"appid":620,"assets":{}}]}});
        let found = answered(&[620, 999], &body, 5);
        assert_eq!(found.len(), 2);
        assert!(found[&999].cover.is_none() && found[&999].at == 5);
        assert!(answered(&[620], &json!({}), 5).is_empty());
    }

    #[test]
    fn a_partial_or_old_saved_list_is_due() {
        let mut feed: StoreFeed = serde_json::from_value(
            json!({"fetchedAt":1000,"trending":[],"released":[],"rated":[],"upcoming":[]}),
        )
        .unwrap();
        assert!(!due(&feed, 1000));
        assert!(due(&feed, 1000 + FRESH_MS));
        feed.partial = true;
        assert!(due(&feed, 1000));
    }

    #[test]
    fn work_the_page_stopped_waiting_for_is_dropped() {
        use std::{future::Future, pin::Pin, task::Context};
        let wanted = tokio::sync::watch::Sender::new(String::new());
        let mut cx = Context::from_waker(futures_util::task::noop_waker_ref());
        let mut old = Box::pin(while_wanted(&wanted, "a".into(), std::future::pending::<Result<(), String>>()));
        assert!(Pin::new(&mut old).poll(&mut cx).is_pending());
        let mut same = Box::pin(while_wanted(&wanted, "a".into(), async { Ok(1) }));
        assert!(Pin::new(&mut same).poll(&mut cx).is_ready());
        assert!(Pin::new(&mut old).poll(&mut cx).is_pending());
        let mut new = Box::pin(while_wanted(&wanted, "b".into(), async { Ok(2) }));
        assert!(Pin::new(&mut new).poll(&mut cx).is_ready());
        assert!(matches!(
            Pin::new(&mut old).poll(&mut cx),
            std::task::Poll::Ready(Err(_))
        ));
    }

    #[test]
    fn each_section_is_sent_as_it_arrives() {
        let sent = std::sync::Arc::new(Mutex::new(Vec::<Value>::new()));
        let seen = sent.clone();
        let out = Channel::new(move |body| {
            if let tauri::ipc::InvokeResponseBody::Json(text) = body {
                seen.lock().unwrap().push(serde_json::from_str(&text).unwrap());
            }
            Ok(())
        });
        let early = Early::new(&out, 7);
        let listing = |source: &str, id: u32| {
            serde_json::from_value::<StoreGame>(json!({"appId":id,"title":"G","released":"","price":null,"image":"","source":source})).unwrap()
        };
        let gog = others::Lists { trending: vec![listing("gog", 9)], ..Default::default() };
        let epic = (vec![listing("epic", 8)], Vec::new());
        let steam = (1..=6).map(|id| listing("steam", id)).collect();
        early.show(Section::Trending, Section::Trending.mix(steam, &gog, &epic));
        early.show(Section::Rated, vec![listing("steam", 3)]);
        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 2);
        let ids = |feed: &Value, section: &str| {
            feed[section].as_array().unwrap().iter().map(|g| g["appId"].as_u64().unwrap()).collect::<Vec<_>>()
        };
        assert_eq!(ids(&sent[0], "trending"), [1, 2, 3, 8, 4, 5, 6, 9]);
        assert!(ids(&sent[0], "rated").is_empty());
        assert_eq!(ids(&sent[1], "trending"), ids(&sent[0], "trending"));
        assert_eq!(ids(&sent[1], "rated"), [3]);
        assert_eq!(sent[1]["loading"], true);
    }

    /// A command's future is built on the main thread, which on Windows has one
    /// megabyte of stack. One that holds the whole build inline overflows it.
    #[test]
    #[allow(unreachable_code, clippy::diverging_sub_expression)]
    fn store_commands_stay_small_enough_for_the_main_thread() {
        fn bytes<F>(_: impl FnOnce() -> F) -> usize {
            std::mem::size_of::<F>()
        }
        let feed =
            bytes(|| store_feed(todo!(), todo!(), todo!(), todo!(), todo!(), todo!(), todo!()));
        let warming = bytes(|| warm_loop(todo!()));
        let search = bytes(|| store_search(todo!(), todo!(), todo!(), todo!(), todo!()));
        let recommended =
            bytes(|| store_recommendations(todo!(), todo!(), todo!(), todo!(), todo!(), todo!()));
        println!("SIZES feed={feed} search={search} recommended={recommended}");
        for size in [feed, search, recommended, warming] {
            assert!(size < 4 * 1024, "{size} bytes");
        }
    }

    #[test]
    fn a_saved_list_is_used_until_the_page_asks_for_due_ones() {
        let path = std::env::temp_dir().join(format!("store-saved-{}.json", std::process::id()));
        assert!(saved(&path, false, false, 0).is_none());
        let feed = |at: u64| StoreFeed {
            fetched_at: at,
            ..Default::default()
        };
        write(&path, &feed(1000));
        let later = 1000 + FRESH_MS;
        assert!(!saved(&path, true, false, 1000).unwrap().stale);
        assert!(saved(&path, false, false, later).unwrap().stale);
        assert!(saved(&path, true, false, later).is_none());
        assert!(saved(&path, true, true, 1000).is_none());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn only_listed_genres_are_searched() {
        assert_eq!(tag("all"), Some(None));
        assert_eq!(tag("rpg"), Some(Some(122)));
        assert_eq!(tag("../x"), None);
    }
}
