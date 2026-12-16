//! New and upcoming popular games for the Store page, from Steam's public store
//! search. No key or account is involved.
use crate::AppState;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};
use tauri::{AppHandle, Manager};

const FRESH_MS: u64 = 6 * 60 * 60_000;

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
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreFeed {
    fetched_at: u64,
    trending: Vec<StoreGame>,
    released: Vec<StoreGame>,
    rated: Vec<StoreGame>,
    upcoming: Vec<StoreGame>,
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

fn parse(html: &str) -> Vec<StoreGame> {
    let field = |row: &str, pattern: &str| {
        regex::Regex::new(pattern)
            .ok()?
            .captures(row)
            .map(|c| unescape(c[1].trim()))
            .filter(|v| !v.is_empty())
    };
    html.split("<a href=\"https://store.steampowered.com/app/")
        .skip(1)
        .filter_map(|row| {
            // Adult-only and frequent-nudity listings stay off the page.
            let adult = field(row, r#"data-ds-descids="\[([\d,]*)\]""#)
                .is_some_and(|ids| ids.split(',').any(|id| id == "3" || id == "4"));
            if adult {
                return None;
            }
            let image = field(row, r#"<img src="(https://[^"]+)""#)?;
            let host = reqwest::Url::parse(&image).ok()?.host_str()?.to_owned();
            if !host.ends_with(".steamstatic.com") {
                return None;
            }
            Some(StoreGame {
                app_id: field(row, r#"data-ds-appid="(\d+)""#)?.parse().ok()?,
                title: field(row, r#"<span class="title">([^<]*)</span>"#)?,
                released: field(row, r#"search_released[^>]*>([^<]*)<"#).unwrap_or_default(),
                price: field(row, r#"discount_final_price[^"]*">([^<]*)<"#),
                image,
                cover: None,
            })
        })
        .collect()
}

/// A store search parameter that picks which list comes back.
type List = (&'static str, &'static str);
const TOP_SELLERS: List = ("filter", "topsellers");

async fn search(
    state: &AppState,
    list: List,
    tag: Option<u32>,
    start: u32,
) -> Result<Vec<StoreGame>, String> {
    let tag = tag.map(|t| t.to_string());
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
    if let Some(tag) = &tag {
        query.push(("tags", tag));
    }
    state.providers.pace("store").await;
    let response = state
        .client
        .get("https://store.steampowered.com/search/results/")
        .query(&query)
        .send()
        .await
        .map_err(|_| "Steam could not be reached.")?;
    if response.status() == 429 {
        return Err("Steam is limiting requests. Try again in a few minutes.".into());
    }
    let body: Value = response
        .error_for_status()
        .map_err(|_| "Steam's store list is temporarily unavailable.")?
        .json()
        .await
        .map_err(|_| "Steam returned an unreadable store list.")?;
    let games = parse(body["results_html"].as_str().unwrap_or_default());
    if games.is_empty() {
        return Err("Steam returned no games for this list.".into());
    }
    Ok(games)
}

/// Several pages of one or more lists, most popular first, without repeats.
/// Only the first page has to succeed.
async fn gather(
    state: &AppState,
    lists: &[(List, u32)],
    tag: Option<u32>,
) -> Result<Vec<StoreGame>, String> {
    let mut games = Vec::new();
    let mut seen = HashSet::new();
    for (index, (list, pages)) in lists.iter().enumerate() {
        for page in 0..*pages {
            match search(state, *list, tag, page * 100).await {
                Ok(found) => games.extend(found.into_iter().filter(|g| seen.insert(g.app_id))),
                Err(error) if index == 0 && page == 0 => return Err(error),
                // A short genre runs out of pages, or Steam asks us to slow down.
                Err(_) => break,
            }
        }
    }
    Ok(games)
}

/// Portrait art by app ID. Newer games keep it under a hashed path that only
/// the store catalog knows.
fn covers(body: &Value) -> HashMap<u32, String> {
    body["response"]["store_items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let app_id = u32::try_from(item["appid"].as_u64()?).ok()?;
            let assets = &item["assets"];
            let url = format!(
                "https://shared.akamai.steamstatic.com/store_item_assets/{}",
                assets["asset_url_format"]
                    .as_str()?
                    .replace("${FILENAME}", assets["library_capsule"].as_str()?)
            );
            crate::artwork::allowed_url(&url).then_some((app_id, url))
        })
        .collect()
}

async fn add_covers(state: &AppState, games: &mut [StoreGame]) -> Result<(), String> {
    for batch in games.chunks_mut(100) {
        let ids: Vec<_> = batch.iter().map(|g| json!({"appid": g.app_id})).collect();
        let input = json!({"ids":ids,"context":{"language":"english","country_code":"US"},"data_request":{"include_assets":true}});
        let body = crate::providers::json_response(
            state
                .client
                .get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/")
                .query(&[("input_json", input.to_string())]),
        )
        .await?;
        let found = covers(&body);
        for game in batch {
            game.cover = found.get(&game.app_id).cloned();
        }
    }
    Ok(())
}

fn load(path: &Path) -> HashMap<String, StoreFeed> {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub async fn store_feed(genre: String, refresh: bool, app: AppHandle) -> Result<StoreFeed, String> {
    let tag = tag(&genre).ok_or("Unknown genre")?;
    let state = app.state::<AppState>();
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let path = dir.join("store-feed-v3.json");
    let cached = load(&path).remove(&genre);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    if let Some(feed) = &cached {
        if !refresh && now.saturating_sub(feed.fetched_at) < FRESH_MS {
            return Ok(feed.clone());
        }
    }
    let mut complete = true;
    let fetched = async {
        let mut trending = gather(&state, &[(TOP_SELLERS, 2)], tag).await?;
        let mut released = gather(&state, &[(("filter", "popularnew"), 2)], tag).await?;
        // Recent hits are often best sellers without being on the new list.
        let listed: HashSet<_> = released.iter().map(|g| g.app_id).collect();
        released.extend(trending.iter().filter(|g| !listed.contains(&g.app_id)).cloned());
        // A list that fails leaves the others usable, and is not saved.
        let rated = gather(&state, &[(("sort_by", "Reviews_DESC"), 1)], tag).await;
        let upcoming = gather(&state, &[(("filter", "popularwishlist"), 1)], tag).await;
        let listed_all = rated.is_ok() && upcoming.is_ok();
        let mut rated = rated.unwrap_or_default();
        let mut upcoming = upcoming.unwrap_or_default();
        // Without portrait art the lists are still worth showing, but not saving.
        complete = listed_all;
        for list in [&mut trending, &mut released, &mut rated, &mut upcoming] {
            complete &= add_covers(&state, list).await.is_ok();
        }
        Ok::<_, String>(StoreFeed {
            fetched_at: now,
            trending,
            released,
            rated,
            upcoming,
            warning: None,
        })
    }
    .await;
    match (fetched, cached) {
        (Ok(feed), _) if !complete => Ok(feed),
        (Ok(feed), _) => {
            // Re-read so another genre saved meanwhile is kept. A failed write
            // only costs a refetch next time.
            let mut all = load(&path);
            all.insert(genre, feed.clone());
            if let Ok(bytes) = serde_json::to_vec(&all) {
                let _ = std::fs::write(&path, bytes);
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
    fn builds_portrait_art_from_the_catalog() {
        let body = json!({"response":{"store_items":[
            {"appid":620,"assets":{"asset_url_format":"steam/apps/620/${FILENAME}?t=1","library_capsule":"abc/library_capsule.jpg"}},
            {"appid":621,"assets":{}}
        ]}});
        let found = covers(&body);
        assert_eq!(found.len(), 1);
        assert_eq!(found[&620], "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/620/abc/library_capsule.jpg?t=1");
    }

    #[test]
    fn only_listed_genres_are_searched() {
        assert_eq!(tag("all"), Some(None));
        assert_eq!(tag("rpg"), Some(Some(122)));
        assert_eq!(tag("../x"), None);
    }
}
